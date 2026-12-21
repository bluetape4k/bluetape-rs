//! Strict parser and invariant validator for the #120 fixture contract.

use crate::cross_repo::fixtures::{
    FIXTURE_IDS, MAPPING_IDS, ORDINARY_SCENARIOS, SCHEMA_DIRECTIONS,
};
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fmt;
use std::fmt::Write as _;
use unicode_normalization::UnicodeNormalization;

const FIXTURE_SOURCE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/benchmark/serde-cross-repo-fixtures-v1.jsonl"
));
const MANIFEST_SOURCE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/benchmark/serde-cross-repo-fixtures-manifest.csv"
));
const MATRIX_SOURCE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/benchmark/serde-cross-repo-scenario-matrix.csv"
));
const FIXTURE_SET_VERSION: &str = "serialization-cross-repo-0.5.5-v1";
const MANIFEST_SCHEMA_VERSION: &str = "1.0";
const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;

const MANIFEST_HEADER: [&str; 12] = [
    "manifest_schema_version",
    "fixture_set_version",
    "fixture_id",
    "variant",
    "family",
    "size_class",
    "canonical_source",
    "record_sha256",
    "logical_utf8_bytes",
    "equality",
    "expected_decode_policy",
    "notes",
];
const MATRIX_HEADER: [&str; 18] = [
    "mapping_id",
    "ecosystem",
    "repository",
    "format",
    "adapter",
    "fixture_scope",
    "scenario",
    "direction",
    "decode_policy",
    "correctness_expectation",
    "comparison_class",
    "verification_state",
    "trust_profile",
    "input_boundary",
    "status",
    "gap_reason",
    "command_reference",
    "evidence_reference",
];

/// A stable error returned by contract parsing and invariant validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractError(pub String);

impl fmt::Display for ContractError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ContractError {}

/// One canonical JSONL fixture record.
#[derive(Debug, Clone)]
pub struct FixtureRecord {
    pub fixture_id: String,
    pub variant: String,
    pub family: String,
    pub size_class: String,
    pub fixture_set_version: String,
    pub manifest_schema_version: String,
    pub canonical_fields: Value,
    pub equality: String,
    pub generation: Value,
    pub notes: String,
    pub record_sha256: String,
    pub logical_utf8_bytes: usize,
}

/// A validated manifest row.
#[derive(Debug, Clone)]
pub struct ManifestRow {
    pub fixture_id: String,
    pub record_sha256: String,
    pub logical_utf8_bytes: usize,
    pub expected_decode_policy: String,
}

/// A validated scenario matrix row.
#[derive(Debug, Clone)]
pub struct MatrixRow {
    pub mapping_id: String,
    pub ecosystem: String,
    pub repository: String,
    pub format: String,
    pub adapter: String,
    pub fixture_scope: String,
    pub scenario: String,
    pub direction: String,
    pub decode_policy: String,
    pub correctness_expectation: String,
    pub comparison_class: String,
    pub verification_state: String,
    pub trust_profile: String,
    pub input_boundary: String,
    pub status: String,
    pub gap_reason: String,
    pub command_reference: String,
    pub evidence_reference: String,
}

/// The complete validated contract consumed by every later runner stage.
#[derive(Debug, Clone)]
pub struct Contract {
    pub fixtures: Vec<FixtureRecord>,
    pub manifest: Vec<ManifestRow>,
    pub matrix: Vec<MatrixRow>,
    pub fixture_source_sha256: String,
    pub manifest_sha256: String,
    pub matrix_sha256: String,
}

/// Small public read-back summary used by integration tests and smoke output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractSummary {
    pub fixture_count: usize,
    pub manifest_count: usize,
    pub matrix_rows: usize,
    pub fixture_source_sha256: String,
    pub manifest_sha256: String,
    pub matrix_sha256: String,
}

impl Contract {
    /// Return the deterministic counts and full-file hashes.
    pub fn summary(&self) -> ContractSummary {
        ContractSummary {
            fixture_count: self.fixtures.len(),
            manifest_count: self.manifest.len(),
            matrix_rows: self.matrix.len(),
            fixture_source_sha256: self.fixture_source_sha256.clone(),
            manifest_sha256: self.manifest_sha256.clone(),
            matrix_sha256: self.matrix_sha256.clone(),
        }
    }
}

/// Parse and validate all checked-in #120 contract artifacts.
pub fn load_contract() -> Result<Contract, ContractError> {
    let fixtures = parse_fixture_source(FIXTURE_SOURCE)?;
    let manifest = parse_manifest(MANIFEST_SOURCE, &fixtures)?;
    let matrix = parse_matrix(MATRIX_SOURCE)?;
    Ok(Contract {
        fixtures,
        manifest,
        matrix,
        fixture_source_sha256: sha256_hex(FIXTURE_SOURCE),
        manifest_sha256: sha256_hex(MANIFEST_SOURCE),
        matrix_sha256: sha256_hex(MATRIX_SOURCE),
    })
}

/// Validate arbitrary JSONL bytes for negative contract tests.
pub fn validate_fixture_jsonl(source: &[u8]) -> Result<usize, ContractError> {
    Ok(parse_fixture_source(source)?.len())
}

/// Public wrapper for the complete checked-in contract.
pub fn validate_contract() -> Result<ContractSummary, ContractError> {
    Ok(load_contract()?.summary())
}

/// Compute the stable policy-independent matrix cell ID from its canonical parts.
pub fn matrix_cell_id(
    ecosystem: &str,
    format: &str,
    adapter: &str,
    fixture_id: &str,
    variant: &str,
    scenario: &str,
) -> String {
    let input = format!(
        "{FIXTURE_SET_VERSION}|{ecosystem}|{format}|{adapter}|{fixture_id}|{variant}|{scenario}"
    );
    sha256_hex(input.as_bytes())
}

fn parse_fixture_source(source: &[u8]) -> Result<Vec<FixtureRecord>, ContractError> {
    if source.len() > MAX_INPUT_BYTES {
        return Err(ContractError("fixture source exceeds 16 MiB".to_owned()));
    }
    if !source.ends_with(b"\n") {
        return Err(ContractError("fixture source must end with LF".to_owned()));
    }
    let text = std::str::from_utf8(source)
        .map_err(|error| ContractError(format!("fixture source is not UTF-8: {error}")))?;
    let mut records = Vec::new();
    let mut seen_ids = HashSet::new();
    for (line_index, line) in text.split_terminator('\n').enumerate() {
        if line.is_empty()
            || line.ends_with('\r')
            || line.chars().last().is_some_and(char::is_whitespace)
        {
            return Err(ContractError(format!(
                "fixture line {} has invalid whitespace",
                line_index + 1
            )));
        }
        reject_printable_unicode_escapes(line)?;
        let value = parse_strict_json(line)?;
        validate_nfc(&value)?;
        let object = value.as_object().ok_or_else(|| {
            ContractError(format!("fixture line {} is not an object", line_index + 1))
        })?;
        let expected_keys: HashSet<&str> = [
            "canonical_fields",
            "equality",
            "family",
            "fixture_id",
            "fixture_set_version",
            "generation",
            "manifest_schema_version",
            "notes",
            "size_class",
            "variant",
        ]
        .into_iter()
        .collect();
        let actual_keys: HashSet<&str> = object.keys().map(String::as_str).collect();
        if actual_keys != expected_keys {
            return Err(ContractError(format!(
                "fixture line {} has wrong field set",
                line_index + 1
            )));
        }
        let fixture_id = string_field(object, "fixture_id")?;
        if FIXTURE_IDS.get(line_index).copied() != Some(fixture_id.as_str()) {
            return Err(ContractError(format!(
                "unexpected fixture id: {fixture_id}"
            )));
        }
        if !seen_ids.insert(fixture_id.clone()) {
            return Err(ContractError(format!("duplicate fixture id: {fixture_id}")));
        }
        let fixture_set_version = string_field(object, "fixture_set_version")?;
        let manifest_schema_version = string_field(object, "manifest_schema_version")?;
        if fixture_set_version != FIXTURE_SET_VERSION
            || manifest_schema_version != MANIFEST_SCHEMA_VERSION
        {
            return Err(ContractError(format!(
                "fixture {fixture_id} has an unsupported version"
            )));
        }
        let canonical_fields = object
            .get("canonical_fields")
            .ok_or_else(|| ContractError("canonical_fields is missing".to_owned()))?;
        if !canonical_fields.is_object() {
            return Err(ContractError(format!(
                "fixture {fixture_id} canonical_fields is not an object"
            )));
        }
        let canonical_bytes = canonical_json(canonical_fields)?;
        let size_class = string_field(object, "size_class")?;
        let size = canonical_bytes.len();
        match size_class.as_str() {
            "small" if size > 2048 => {
                return Err(ContractError(format!(
                    "fixture {fixture_id} exceeds small size"
                )));
            }
            "medium" if !(2049..=131_072).contains(&size) => {
                return Err(ContractError(format!(
                    "fixture {fixture_id} is outside medium size"
                )));
            }
            "small" | "medium" => {}
            _ => {
                return Err(ContractError(format!(
                    "fixture {fixture_id} has invalid size class"
                )));
            }
        }
        let canonical_record = canonical_json(&value)?;
        records.push(FixtureRecord {
            fixture_id,
            variant: string_field(object, "variant")?,
            family: string_field(object, "family")?,
            size_class,
            fixture_set_version,
            manifest_schema_version,
            canonical_fields: canonical_fields.clone(),
            equality: string_field(object, "equality")?,
            generation: object
                .get("generation")
                .ok_or_else(|| ContractError("generation is missing".to_owned()))?
                .clone(),
            notes: string_field(object, "notes")?,
            record_sha256: sha256_hex(canonical_record.as_bytes()),
            logical_utf8_bytes: size,
        });
    }
    if records.len() != FIXTURE_IDS.len() {
        return Err(ContractError(format!(
            "expected {} fixtures, found {}",
            FIXTURE_IDS.len(),
            records.len()
        )));
    }
    Ok(records)
}

fn parse_manifest(
    source: &[u8],
    fixtures: &[FixtureRecord],
) -> Result<Vec<ManifestRow>, ContractError> {
    let rows = parse_csv(source)?;
    ensure_header(&rows, &MANIFEST_HEADER, "manifest")?;
    if rows.len() != fixtures.len() + 1 {
        return Err(ContractError(format!(
            "expected {} manifest rows",
            fixtures.len()
        )));
    }
    let mut output = Vec::new();
    for (index, row) in rows.iter().skip(1).enumerate() {
        if row.len() != MANIFEST_HEADER.len() {
            return Err(ContractError(format!(
                "manifest row {} has wrong column count",
                index + 2
            )));
        }
        let fixture = &fixtures[index];
        if row[0] != MANIFEST_SCHEMA_VERSION
            || row[1] != FIXTURE_SET_VERSION
            || row[2] != fixture.fixture_id
            || row[6] != "docs/benchmark/serde-cross-repo-fixtures-v1.jsonl"
            || row[3] != fixture.variant
            || row[4] != fixture.family
            || row[5] != fixture.size_class
        {
            return Err(ContractError(format!(
                "manifest row {} disagrees with fixture",
                index + 2
            )));
        }
        if !is_lower_hex(&row[7], 64) || row[7] != fixture.record_sha256 {
            return Err(ContractError(format!(
                "manifest checksum mismatch for {}",
                fixture.fixture_id
            )));
        }
        if row[8].parse::<usize>().ok() != Some(fixture.logical_utf8_bytes) {
            return Err(ContractError(format!(
                "manifest logical size mismatch for {}",
                fixture.fixture_id
            )));
        }
        if row[9].is_empty() || row[10].is_empty() || row[11].is_empty() {
            return Err(ContractError(format!(
                "manifest row {} has empty policy/note",
                index + 2
            )));
        }
        output.push(ManifestRow {
            fixture_id: row[2].clone(),
            record_sha256: row[7].clone(),
            logical_utf8_bytes: fixture.logical_utf8_bytes,
            expected_decode_policy: row[10].clone(),
        });
    }
    Ok(output)
}

fn parse_matrix(source: &[u8]) -> Result<Vec<MatrixRow>, ContractError> {
    let rows = parse_csv(source)?;
    ensure_header(&rows, &MATRIX_HEADER, "matrix")?;
    if rows.len() != 151 {
        return Err(ContractError(format!(
            "expected 150 matrix rows, found {}",
            rows.len() - 1
        )));
    }
    let mapping_set: HashSet<&str> = MAPPING_IDS.into_iter().collect();
    let mut unique = HashSet::new();
    let mut output = Vec::new();
    for (index, row) in rows.iter().skip(1).enumerate() {
        if row.len() != MATRIX_HEADER.len() {
            return Err(ContractError(format!(
                "matrix row {} has wrong column count",
                index + 2
            )));
        }
        if !mapping_set.contains(row[0].as_str()) {
            return Err(ContractError(format!("unknown mapping id {}", row[0])));
        }
        let key = format!("{}|{}|{}|{}", row[0], row[6], row[7], row[8]);
        if !unique.insert(key) {
            return Err(ContractError(format!(
                "duplicate matrix key at row {}",
                index + 2
            )));
        }
        let ordinary = ORDINARY_SCENARIOS.contains(&row[6].as_str());
        if ordinary {
            if row[5] != "all" || row[7] != "n/a" || row[8] != "n/a" || row[9] != "n/a" {
                return Err(ContractError(format!(
                    "ordinary matrix row {} has schema policy",
                    index + 2
                )));
            }
        } else if row[6] != "unknown_field_or_version"
            || row[5] != "schema-evolution-v1-v2"
            || !SCHEMA_DIRECTIONS.contains(&format!("{}/{}", row[7], row[8]).as_str())
        {
            return Err(ContractError(format!(
                "invalid schema matrix row {}",
                index + 2
            )));
        }
        match row[10].as_str() {
            "unavailable" if row[11] != "blocked" => {
                return Err(ContractError(format!(
                    "unavailable row {} is not blocked",
                    index + 2
                )));
            }
            "equivalent" | "nearest" if row[11] != "pending" => {
                return Err(ContractError(format!(
                    "candidate row {} is not pending",
                    index + 2
                )));
            }
            _ => {}
        }
        if row[14] != "unavailable" || row[15].is_empty() || row[16].is_empty() {
            return Err(ContractError(format!(
                "matrix row {} lacks blocker evidence",
                index + 2
            )));
        }
        if !row[17].starts_with("docs/") || row[17].starts_with('/') || row[17].contains("..") {
            return Err(ContractError(format!(
                "matrix row {} has unsafe evidence path",
                index + 2
            )));
        }
        if row.iter().any(|value| looks_like_secret(value)) {
            return Err(ContractError(format!(
                "matrix row {} contains secret-like text",
                index + 2
            )));
        }
        output.push(MatrixRow {
            mapping_id: row[0].clone(),
            ecosystem: row[1].clone(),
            repository: row[2].clone(),
            format: row[3].clone(),
            adapter: row[4].clone(),
            fixture_scope: row[5].clone(),
            scenario: row[6].clone(),
            direction: row[7].clone(),
            decode_policy: row[8].clone(),
            correctness_expectation: row[9].clone(),
            comparison_class: row[10].clone(),
            verification_state: row[11].clone(),
            trust_profile: row[12].clone(),
            input_boundary: row[13].clone(),
            status: row[14].clone(),
            gap_reason: row[15].clone(),
            command_reference: row[16].clone(),
            evidence_reference: row[17].clone(),
        });
    }
    Ok(output)
}

fn parse_strict_json(line: &str) -> Result<Value, ContractError> {
    let mut deserializer = serde_json::Deserializer::from_str(line);
    let value = StrictValue::deserialize(&mut deserializer)
        .map_err(|error| ContractError(format!("invalid JSON: {error}")))?
        .0;
    deserializer
        .end()
        .map_err(|error| ContractError(format!("trailing JSON data: {error}")))?;
    let canonical = canonical_json(&value)?;
    if canonical != line {
        return Err(ContractError("JSON record is not canonical".to_owned()));
    }
    Ok(value)
}

struct StrictValue(Value);

impl<'de> Deserialize<'de> for StrictValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct StrictVisitor;
        impl<'de> Visitor<'de> for StrictVisitor {
            type Value = StrictValue;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON value without duplicate keys or non-finite numbers")
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(StrictValue(Value::Null))
            }
            fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E> {
                Ok(StrictValue(Value::Bool(value)))
            }
            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
                Ok(StrictValue(Value::Number(value.into())))
            }
            fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E> {
                Ok(StrictValue(Value::Number(value.into())))
            }
            fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                if !value.is_finite() {
                    return Err(E::custom("non-finite numbers are forbidden"));
                }
                let number = serde_json::Number::from_f64(value)
                    .ok_or_else(|| E::custom("invalid floating-point number"))?;
                Ok(StrictValue(Value::Number(number)))
            }
            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(StrictValue(Value::String(value.to_owned())))
            }
            fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
                Ok(StrictValue(Value::String(value)))
            }
            fn visit_seq<A>(self, mut access: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let mut values = Vec::new();
                while let Some(value) = access.next_element::<StrictValue>()? {
                    values.push(value.0);
                }
                Ok(StrictValue(Value::Array(values)))
            }
            fn visit_map<A>(self, mut access: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut values = Map::new();
                while let Some((key, value)) = access.next_entry::<String, StrictValue>()? {
                    if values.insert(key, value.0).is_some() {
                        return Err(de::Error::custom("duplicate JSON object key"));
                    }
                }
                Ok(StrictValue(Value::Object(values)))
            }
        }
        deserializer.deserialize_any(StrictVisitor)
    }
}

fn parse_csv(source: &[u8]) -> Result<Vec<Vec<String>>, ContractError> {
    if source.len() > MAX_INPUT_BYTES {
        return Err(ContractError("CSV source exceeds 16 MiB".to_owned()));
    }
    let text = std::str::from_utf8(source)
        .map_err(|error| ContractError(format!("CSV is not UTF-8: {error}")))?;
    if !source.ends_with(b"\n") {
        return Err(ContractError("CSV must end with LF".to_owned()));
    }
    text.split_terminator('\n')
        .enumerate()
        .map(|(index, line)| {
            if line.ends_with('\r') {
                return Err(ContractError(format!("CSV row {} uses CRLF", index + 1)));
            }
            parse_csv_line(line)
        })
        .collect()
}

fn parse_csv_line(line: &str) -> Result<Vec<String>, ContractError> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut chars = line.chars().peekable();
    let mut quoted = false;
    let mut just_closed_quote = false;
    while let Some(character) = chars.next() {
        match (quoted, character) {
            (false, ',') => {
                fields.push(std::mem::take(&mut field));
                just_closed_quote = false;
            }
            (false, '"') if field.is_empty() => quoted = true,
            (false, '"') => return Err(ContractError("unexpected quote in CSV".to_owned())),
            (false, _) if just_closed_quote => {
                return Err(ContractError(
                    "CSV characters after a quoted field are forbidden".to_owned(),
                ));
            }
            (true, '"') if chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            (true, '"') => {
                quoted = false;
                just_closed_quote = true;
            }
            (_, character) => field.push(character),
        }
    }
    if quoted {
        return Err(ContractError("unterminated quoted CSV field".to_owned()));
    }
    fields.push(field);
    Ok(fields)
}

fn ensure_header(rows: &[Vec<String>], expected: &[&str], name: &str) -> Result<(), ContractError> {
    let actual = rows
        .first()
        .ok_or_else(|| ContractError(format!("{name} is empty")))?;
    if actual.iter().map(String::as_str).collect::<Vec<_>>() != expected {
        return Err(ContractError(format!("{name} header mismatch")));
    }
    Ok(())
}

fn string_field(object: &Map<String, Value>, name: &str) -> Result<String, ContractError> {
    object
        .get(name)
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .ok_or_else(|| ContractError(format!("field {name} must be a string")))
}

fn canonical_json(value: &Value) -> Result<String, ContractError> {
    serde_json::to_string(&canonicalize(value))
        .map_err(|error| ContractError(format!("cannot canonicalize JSON: {error}")))
}

fn canonicalize(value: &Value) -> Value {
    match value {
        Value::Object(object) => Value::Object(
            object
                .iter()
                .map(|(key, value)| (key.clone(), canonicalize(value)))
                .collect(),
        ),
        Value::Array(values) => Value::Array(values.iter().map(canonicalize).collect()),
        other => other.clone(),
    }
}

fn validate_nfc(value: &Value) -> Result<(), ContractError> {
    match value {
        Value::String(text) => {
            if text.nfc().collect::<String>() != *text {
                return Err(ContractError("fixture contains non-NFC text".to_owned()));
            }
        }
        Value::Array(values) => {
            for value in values {
                validate_nfc(value)?;
            }
        }
        Value::Object(object) => {
            for (key, value) in object {
                if key.nfc().collect::<String>() != *key {
                    return Err(ContractError("fixture contains non-NFC key".to_owned()));
                }
                validate_nfc(value)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn reject_printable_unicode_escapes(line: &str) -> Result<(), ContractError> {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index + 1 < bytes.len() {
        if bytes[index] == b'\\' && bytes[index + 1] == b'u' {
            if index + 6 >= bytes.len() {
                return Err(ContractError("truncated unicode escape".to_owned()));
            }
            let digits = &line[index + 2..index + 6];
            let code = u16::from_str_radix(digits, 16)
                .map_err(|_| ContractError("invalid unicode escape".to_owned()))?;
            if code > 0x1f {
                return Err(ContractError(
                    "printable unicode escapes are forbidden".to_owned(),
                ));
            }
            index += 6;
        } else {
            index += 1;
        }
    }
    Ok(())
}

fn is_lower_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn looks_like_secret(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    ["token=", "password=", "secret=", "credential=", "/users/"]
        .iter()
        .any(|needle| lower.contains(needle))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut value = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        write!(&mut value, "{byte:02x}").expect("writing to String cannot fail");
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_in_contract_has_expected_counts_and_hashes() {
        let contract = load_contract().expect("checked-in #120 contract must validate");
        assert_eq!(contract.fixtures.len(), 9);
        assert_eq!(contract.manifest.len(), 9);
        assert_eq!(contract.matrix.len(), 150);
        assert!(is_lower_hex(&contract.fixture_source_sha256, 64));
        assert!(is_lower_hex(&contract.manifest_sha256, 64));
        assert!(is_lower_hex(&contract.matrix_sha256, 64));
    }

    #[test]
    fn duplicate_keys_are_rejected() {
        let source = br#"{"a":1,"a":2}
"#;
        assert!(validate_fixture_jsonl(source).is_err());
    }

    #[test]
    fn non_nfc_text_is_rejected() {
        let source = br#"{"canonical_fields":{"value":"e\u0301"},"equality":"typed-deep-equal","family":"x","fixture_id":"serde-small-nested-v1","fixture_set_version":"serialization-cross-repo-0.5.5-v1","generation":{},"manifest_schema_version":"1.0","notes":"x","size_class":"small","variant":"v1"}
"#;
        assert!(validate_fixture_jsonl(source).is_err());
    }

    #[test]
    fn unknown_major_and_manifest_hash_mismatch_are_rejected() {
        let source = String::from_utf8(FIXTURE_SOURCE.to_vec())
            .expect("checked-in fixture source is UTF-8")
            .replace(
                "serialization-cross-repo-0.5.5-v1",
                "serialization-cross-repo-9.0-v1",
            );
        assert!(validate_fixture_jsonl(source.as_bytes()).is_err());

        let fixtures = parse_fixture_source(FIXTURE_SOURCE).expect("fixtures validate");
        let manifest = String::from_utf8(MANIFEST_SOURCE.to_vec())
            .expect("checked-in manifest is UTF-8")
            .replacen(
                "07f8371ea6559ab5d8e611e6ee326f7c68768af92b57afdfb1f318d0e7267adc",
                "17f8371ea6559ab5d8e611e6ee326f7c68768af92b57afdfb1f318d0e7267adc",
                1,
            );
        assert!(parse_manifest(manifest.as_bytes(), &fixtures).is_err());
    }

    #[test]
    fn malformed_csv_and_unsafe_matrix_reference_are_rejected() {
        assert!(parse_csv(b"a,b\"c\n").is_err());
        let matrix = String::from_utf8(MATRIX_SOURCE.to_vec())
            .expect("checked-in matrix is UTF-8")
            .replacen("docs/", "/etc/", 1);
        assert!(parse_matrix(matrix.as_bytes()).is_err());
    }
}
