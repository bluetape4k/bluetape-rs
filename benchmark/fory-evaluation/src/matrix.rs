//! 다섯 언어 xlang/IDL matrix의 고정 cardinality와 fail-closed evidence입니다.
//!
//! 이 모듈은 외부 언어 serializer를 Rust 안에서 흉내 내지 않습니다. checked-in
//! inventory로 필요한 row key를 확장하고, 실제 runner/IDL compiler가 없으면 모든
//! 관련 row를 동일한 `BLOCKED_*` 상태로 materialize합니다. 따라서 일부 Rust
//! round-trip 성공을 다언어 호환성으로 과장할 수 없습니다.

use crate::{EvaluationError, FixtureCatalog, RunMetadata};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Display, Formatter, Write as _};

const INVENTORY_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/schema/evidence-inventory-v1.json"
));
const RUNNER_DIGEST_MANIFEST_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/provenance/expected-runner-digests.json"
));
const EXPECTED_SOURCES_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/provenance/expected-sources.json"
));
const GENERATED_OUTPUT_MANIFEST_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/provenance/generated-output-v1.json"
));
const EVOLUTION_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/schema/evolution-v1-v2.tsv"
));
const REFERENCE_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/schema/reference-vectors.tsv"
));
const MALFORMED_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/schema/malformed-vectors.tsv"
));
const SECURITY_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/schema/security-probes.tsv"
));
const FDL_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/schema/fory-fixtures.fdl"
));
const FDL_V2_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/schema/fory-fixtures-v2.fdl"
));
const EXPECTED_LANGUAGES: [Language; 5] = [
    Language::Rust,
    Language::Go,
    Language::Kotlin,
    Language::Java,
    Language::Python,
];
const EXPECTED_OPERATIONS: [&str; 2] = ["encode", "decode"];
const EXPECTED_FIXTURES: [&str; 6] = [
    "small_nested_dto",
    "collection_list",
    "unicode_text_heavy",
    "numeric_heavy",
    "optional_null_like",
    "medium_cache_payload",
];
const EXPECTED_MALFORMED_ROWS: [(&str, &str, &str, &str, &str, &str, &str); 32] = [
    (
        "zero",
        "all",
        "0-byte input",
        "empty_input",
        "EmptyInput",
        "reject",
        "empty_input",
    ),
    (
        "input-exact",
        "all",
        "exactly max_input_bytes",
        "none",
        "None",
        "accept",
        "none",
    ),
    (
        "input-plus-one",
        "all",
        "max_input_bytes+1 before parse",
        "input_bytes",
        "PayloadTooLarge",
        "reject",
        "input_bytes",
    ),
    (
        "schema-exact",
        "all",
        "exactly max_schema_bytes",
        "none",
        "None",
        "accept",
        "none",
    ),
    (
        "schema-plus-one",
        "all",
        "max_schema_bytes+1 before registration",
        "schema_bytes",
        "SchemaTooLarge",
        "reject",
        "schema_bytes",
    ),
    (
        "decoded-exact",
        "all",
        "preflight metadata exactly max_decoded_bytes",
        "none",
        "None",
        "accept",
        "none",
    ),
    (
        "decoded-plus-one",
        "all",
        "preflight metadata max_decoded_bytes+1",
        "decoded_bytes",
        "ResourceLimit",
        "reject",
        "decoded_bytes",
    ),
    (
        "depth-exact",
        "all",
        "root depth 0 and max edge depth exactly max_depth",
        "none",
        "None",
        "accept",
        "none",
    ),
    (
        "depth-plus-one",
        "all",
        "one edge beyond max_depth",
        "depth",
        "ResourceLimit",
        "reject",
        "depth",
    ),
    (
        "reference-exact",
        "all",
        "unique reference IDs exactly max_references",
        "none",
        "None",
        "accept",
        "none",
    ),
    (
        "reference-plus-one",
        "all",
        "one new unique reference beyond limit",
        "references",
        "ResourceLimit",
        "reject",
        "references",
    ),
    (
        "record-exact",
        "all",
        "logical records emitted exactly max_records",
        "none",
        "None",
        "accept",
        "none",
    ),
    (
        "record-plus-one",
        "all",
        "one logical record beyond max_records",
        "records",
        "ResourceLimit",
        "reject",
        "records",
    ),
    (
        "output-exact",
        "runner",
        "bytes written exactly max_runner_output_bytes",
        "none",
        "None",
        "accept",
        "none",
    ),
    (
        "output-plus-one",
        "runner",
        "one byte beyond output budget before write",
        "output",
        "ResourceLimit",
        "reject",
        "output",
    ),
    (
        "temp-exact",
        "runner",
        "bytes staged exactly max_temp_bytes",
        "none",
        "None",
        "accept",
        "none",
    ),
    (
        "temp-plus-one",
        "runner",
        "one byte beyond temp budget before write",
        "temp",
        "ResourceLimit",
        "reject",
        "temp",
    ),
    (
        "wall-time-exact",
        "runner",
        "fake child clock exactly 30_000 ms",
        "none",
        "None",
        "accept",
        "none",
    ),
    (
        "wall-time-plus-one",
        "runner",
        "fake child clock at 30_001 ms",
        "wall_time",
        "Timeout",
        "reject",
        "wall_time",
    ),
    (
        "truncated-first",
        "all",
        "truncate first framed byte",
        "truncated",
        "InvalidData",
        "reject",
        "truncated",
    ),
    (
        "truncated-middle",
        "all",
        "truncate middle framed byte",
        "truncated",
        "InvalidData",
        "reject",
        "truncated",
    ),
    (
        "truncated-last",
        "all",
        "truncate final framed byte",
        "truncated",
        "InvalidData",
        "reject",
        "truncated",
    ),
    (
        "random-bytes",
        "all",
        "deterministic seeded random bytes",
        "random_bytes",
        "InvalidData",
        "reject",
        "random_bytes",
    ),
    (
        "wrong-mode",
        "all",
        "valid payload with another mode tuple",
        "wrong_mode",
        "TypeMismatch",
        "reject",
        "wrong_mode",
    ),
    (
        "wrong-type",
        "all",
        "valid envelope with another logical type",
        "wrong_type",
        "TypeMismatch",
        "reject",
        "wrong_type",
    ),
    (
        "unknown-namespace",
        "all",
        "valid type under non-allowlisted namespace",
        "registration",
        "RegistrationDenied",
        "reject",
        "unknown_namespace",
    ),
    (
        "depth-bomb",
        "all",
        "deterministic nesting one edge beyond max_depth",
        "depth",
        "ResourceLimit",
        "reject",
        "depth",
    ),
    (
        "huge-record",
        "all",
        "deterministic records one beyond max_records",
        "records",
        "ResourceLimit",
        "reject",
        "records",
    ),
    (
        "huge-reference",
        "all",
        "deterministic refs one beyond max_references",
        "references",
        "ResourceLimit",
        "reject",
        "references",
    ),
    (
        "symlink-input",
        "runner",
        "input path is a symlink",
        "symlink",
        "InputRejected",
        "reject",
        "symlink",
    ),
    (
        "output-flood",
        "runner",
        "child attempts max_runner_output_bytes+1",
        "output",
        "ResourceLimit",
        "reject",
        "output",
    ),
    (
        "timeout-child",
        "runner",
        "deterministic child exceeds fake wall clock",
        "wall_time",
        "Timeout",
        "reject",
        "wall_time",
    ),
];
const EXPECTED_PRECEDENCE_STAGES: [&str; 17] = [
    "empty_input",
    "input_bytes",
    "schema_bytes",
    "decoded_bytes",
    "depth",
    "references",
    "records",
    "output",
    "temp",
    "wall_time",
    "truncated",
    "random_bytes",
    "wrong_mode",
    "wrong_type",
    "registration",
    "symlink",
    "none",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RunnerDigestManifest {
    schema_version: u32,
    status: String,
    policy: String,
    runners: Vec<RunnerDescriptor>,
    blocker_code: String,
    reproduction_command: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RunnerDescriptor {
    language: Language,
    runner: String,
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    executable_abs_path: Option<String>,
    #[serde(default)]
    expected_executable_sha256: Option<String>,
    #[serde(default)]
    source_lock_hash: Option<String>,
    #[serde(default)]
    provenance_revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExpectedSourcesManifest {
    schema_version: u32,
    sources: Vec<ExpectedSource>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExpectedSource {
    kind: String,
    name: String,
    version: String,
    #[serde(default)]
    console_script: Option<String>,
    #[serde(default)]
    wheel_sha256: Option<String>,
    #[serde(default)]
    schema_path: Option<String>,
    #[serde(default)]
    schema_sha256: Option<String>,
    #[serde(default)]
    generated_output_sha256: Option<String>,
    #[serde(default)]
    generated_output_manifest: Option<String>,
    #[serde(default)]
    generated_output_manifest_sha256: Option<String>,
    #[serde(default)]
    command: Option<String>,
    compile_status: String,
}

/// matrix에 참여하는 언어입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// Rust producer/consumer입니다.
    Rust,
    /// Go producer/consumer입니다.
    Go,
    /// Kotlin producer/consumer입니다.
    Kotlin,
    /// Java producer/consumer입니다.
    Java,
    /// Python producer/consumer입니다.
    Python,
}

impl Display for Language {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Rust => "rust",
            Self::Go => "go",
            Self::Kotlin => "kotlin",
            Self::Java => "java",
            Self::Python => "python",
        })
    }
}

/// cross-language matrix에서 실행하는 mode입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatrixMode {
    /// 명시적 logical name registration을 사용하는 xlang object mode입니다.
    XlangObject,
    /// generated static model을 사용하는 Fory IDL mode입니다.
    ForyIdl,
}

impl Display for MatrixMode {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::XlangObject => "xlang_object",
            Self::ForyIdl => "fory_idl",
        })
    }
}

/// matrix row의 최종 evidence 상태입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum MatrixRowStatus {
    /// 실제 runner가 canonical value를 검증했습니다.
    Pass,
    /// runner가 contract를 실행했지만 값이 어긋났습니다.
    Fail,
    /// runner/compiler를 재현할 수 없어 실행하지 않았습니다.
    Blocked,
}

impl Display for MatrixRowStatus {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Pass => "PASS",
            Self::Fail => "FAIL",
            Self::Blocked => "BLOCKED",
        })
    }
}

/// checked-in evidence inventory의 mode cardinality입니다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryMode {
    /// mode 이름입니다.
    pub mode: MatrixMode,
    /// same-language와 directed cross-language를 포함한 expected row 수입니다.
    pub expected_rows: usize,
    /// metric row가 적용되는 대상입니다.
    pub applicability: String,
}

/// checked-in non-metric source digest와 cardinality입니다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventorySourceArtifact {
    /// repository-relative source path입니다.
    pub path: String,
    /// source의 SHA-256입니다.
    pub sha256: String,
    /// header를 제외한 data row 수입니다.
    pub data_rows: usize,
}

/// evolution/malformed/reference/security oracle의 exact set입니다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NonMetricInventory {
    /// evolution row 수입니다.
    pub evolution_rows: usize,
    /// reference row 수입니다.
    pub reference_rows: usize,
    /// malformed row 수입니다.
    pub malformed_rows: usize,
    /// security probe ID의 exact 순서입니다.
    pub security_probe_ids: Vec<String>,
    /// 허용되는 applicability 값입니다.
    pub applicability: Vec<String>,
}

/// matrix row key 확장을 고정하는 checked-in inventory입니다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceInventory {
    /// inventory schema revision입니다.
    pub schema_version: u32,
    /// canonical fixture ID 순서입니다.
    pub fixture_ids: Vec<String>,
    /// matrix 언어 순서입니다.
    pub languages: Vec<Language>,
    /// metric operation 순서입니다.
    pub operations: Vec<String>,
    /// canonical row-key encoding 계약입니다.
    pub row_key: RowKeyContract,
    /// mode별 expected cardinality입니다.
    pub modes: Vec<InventoryMode>,
    /// non-metric source digest 목록입니다.
    pub source_artifacts: Vec<InventorySourceArtifact>,
    /// non-metric exact set입니다.
    pub non_metric: NonMetricInventory,
}

/// metric row의 canonical key encoding입니다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowKeyContract {
    /// encoding revision입니다.
    pub encoding: String,
    /// key field 수입니다.
    pub field_count: usize,
    /// key field 순서입니다.
    pub fields: Vec<String>,
    /// length 계산 규칙입니다.
    pub length: String,
    /// percent encoding 규칙입니다.
    pub percent_encoding: String,
}

impl EvidenceInventory {
    /// 저장소에 고정된 inventory를 읽고 구조·cardinality를 검증합니다.
    pub fn load() -> Result<Self, EvaluationError> {
        let inventory = serde_json::from_str::<Self>(INVENTORY_SOURCE)
            .map_err(|_| EvaluationError::EvidenceInventoryInvalid)?;
        inventory.validate()?;
        inventory.validate_authoritative_sources()?;
        Ok(inventory)
    }

    /// canonical fixture와 inventory의 확장을 함께 검증합니다.
    pub fn validate_against(&self, catalog: &FixtureCatalog) -> Result<(), EvaluationError> {
        self.validate()?;
        let actual = catalog
            .fixtures()
            .iter()
            .map(|fixture| fixture.id.as_str())
            .collect::<Vec<_>>();
        if actual
            != self
                .fixture_ids
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
        {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), EvaluationError> {
        if self.schema_version != 1
            || self.fixture_ids
                != EXPECTED_FIXTURES
                    .iter()
                    .map(|value| (*value).to_owned())
                    .collect::<Vec<_>>()
            || self.languages != EXPECTED_LANGUAGES
            || self.operations
                != EXPECTED_OPERATIONS
                    .iter()
                    .map(|value| (*value).to_owned())
                    .collect::<Vec<_>>()
            || self.row_key.encoding != "row-v1"
            || self.row_key.field_count != 7
            || self.row_key.fields
                != [
                    "mode",
                    "producer",
                    "consumer",
                    "fixture_id",
                    "operation",
                    "direction",
                    "payload_kind",
                ]
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
            || self.row_key.length != "normalized UTF-8 byte length"
            || self.row_key.percent_encoding
                != "unreserved ASCII only; all other UTF-8 bytes use uppercase %HH"
        {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        let modes = self
            .modes
            .iter()
            .map(|mode| (mode.mode, mode.expected_rows, mode.applicability.as_str()))
            .collect::<Vec<_>>();
        if modes
            != vec![
                (MatrixMode::XlangObject, 300, "runner"),
                (MatrixMode::ForyIdl, 300, "runner"),
            ]
        {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        if self.source_artifacts.len() != 6
            || self.non_metric.evolution_rows != 48
            || self.non_metric.reference_rows != 12
            || self.non_metric.malformed_rows != 32
            || self.non_metric.security_probe_ids
                != [
                    "network-egress",
                    "memory-limit-plus-one",
                    "process-count-exact",
                    "process-count-plus-one",
                    "process-tree-containment",
                ]
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
            || self.non_metric.applicability
                != ["all", "runner"]
                    .into_iter()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
        {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        Ok(())
    }

    fn validate_authoritative_sources(&self) -> Result<(), EvaluationError> {
        for artifact in &self.source_artifacts {
            let (source, expected_rows) = match artifact.path.as_str() {
                "benchmark/fory-evaluation/schema/evolution-v1-v2.tsv" => (EVOLUTION_SOURCE, 48),
                "benchmark/fory-evaluation/schema/reference-vectors.tsv" => (REFERENCE_SOURCE, 12),
                "benchmark/fory-evaluation/schema/malformed-vectors.tsv" => (MALFORMED_SOURCE, 32),
                "benchmark/fory-evaluation/schema/security-probes.tsv" => (SECURITY_SOURCE, 5),
                "benchmark/fory-evaluation/schema/fory-fixtures.fdl" => (FDL_SOURCE, 0),
                "benchmark/fory-evaluation/schema/fory-fixtures-v2.fdl" => (FDL_V2_SOURCE, 0),
                _ => return Err(EvaluationError::EvidenceInventoryInvalid),
            };
            if artifact.data_rows != expected_rows
                || sha256_hex(source.as_bytes()) != artifact.sha256
                || (expected_rows > 0 && source.lines().skip(1).count() != expected_rows)
            {
                return Err(EvaluationError::EvidenceInventoryInvalid);
            }
        }
        validate_evolution_source()?;
        validate_reference_source()?;
        validate_malformed_source()?;
        validate_security_source()?;
        Ok(())
    }

    /// mode별 expected metric row 수입니다.
    pub fn expected_rows(&self, mode: MatrixMode) -> usize {
        self.modes
            .iter()
            .find(|entry| entry.mode == mode)
            .map_or(0, |entry| entry.expected_rows)
    }
}

fn validate_evolution_source() -> Result<(), EvaluationError> {
    let fdl_v1_hash = sha256_hex(FDL_SOURCE.as_bytes());
    let fdl_v2_hash = sha256_hex(FDL_V2_SOURCE.as_bytes());
    let mut rows = 0usize;
    for line in EVOLUTION_SOURCE.lines().skip(1) {
        let fields = line.split('\t').collect::<Vec<_>>();
        if fields.len() != 9
            || !EXPECTED_FIXTURES.contains(&fields[0])
            || !["add", "remove", "default", "reorder"].contains(&fields[1])
            || !["writer_to_reader", "reader_to_writer"].contains(&fields[2])
            || fields[5].len() != 64
            || fields[6].len() != 64
            || fields[7] != "EXACT_UNSUPPORTED:BLOCKED_IDL_COMPILER_UNAVAILABLE"
            || fields[8] != "BLOCKED_IDL_COMPILER_UNAVAILABLE"
        {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        let expected = if fields[2] == "writer_to_reader" {
            ("fdl-v1", "fdl-v2")
        } else {
            ("fdl-v2", "fdl-v1")
        };
        if fields[3] != expected.0
            || fields[4] != expected.1
            || fields[5]
                != if expected.0 == "fdl-v1" {
                    &fdl_v1_hash
                } else {
                    &fdl_v2_hash
                }
            || fields[6]
                != if expected.1 == "fdl-v1" {
                    &fdl_v1_hash
                } else {
                    &fdl_v2_hash
                }
        {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        rows += 1;
    }
    if rows == 48 {
        Ok(())
    } else {
        Err(EvaluationError::EvidenceInventoryInvalid)
    }
}

fn validate_reference_source() -> Result<(), EvaluationError> {
    let expected_modes = ["native_rust", "xlang_object", "fory_idl"];
    let mut rows = 0usize;
    for line in REFERENCE_SOURCE.lines().skip(1) {
        let fields = line.split('\t').collect::<Vec<_>>();
        if fields.len() != 5
            || !expected_modes.contains(&fields[0])
            || !["reference_shared", "reference_circular"].contains(&fields[1])
            || !EXPECTED_OPERATIONS.contains(&fields[2])
        {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        let expected_outcome = if fields[0] == "native_rust" {
            "PASS_REQUIRED"
        } else {
            "BLOCKED_REFERENCE_POLICY"
        };
        let expected_fallback = if fields[0] == "native_rust" {
            "BLOCKED_API_UNSUPPORTED"
        } else {
            "BLOCKED_REFERENCE_POLICY"
        };
        if fields[3] != expected_outcome || fields[4] != expected_fallback {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        rows += 1;
    }
    if rows == 12 {
        Ok(())
    } else {
        Err(EvaluationError::EvidenceInventoryInvalid)
    }
}

fn validate_malformed_source() -> Result<(), EvaluationError> {
    let actual = MALFORMED_SOURCE.lines().skip(1).collect::<Vec<_>>();
    if actual.len() != EXPECTED_MALFORMED_ROWS.len() {
        return Err(EvaluationError::EvidenceInventoryInvalid);
    }
    for (line, expected) in actual.iter().zip(EXPECTED_MALFORMED_ROWS) {
        let fields = line.split('\t').collect::<Vec<_>>();
        let expected_fields = [
            expected.0, expected.1, expected.2, expected.3, expected.4, expected.5, expected.6,
        ];
        if fields.len() != 7 || fields.as_slice() != expected_fields {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
    }
    Ok(())
}

fn validate_security_source() -> Result<(), EvaluationError> {
    let expected = [
        ("network-egress", "deny", "BLOCKED_NETWORK_POLICY_UNPROVEN"),
        (
            "memory-limit-plus-one",
            "deny",
            "BLOCKED_MEMORY_ENFORCEMENT_UNPROVEN",
        ),
        (
            "process-count-exact",
            "allow",
            "BLOCKED_PROCESS_CONTAINMENT_UNPROVEN",
        ),
        (
            "process-count-plus-one",
            "deny",
            "BLOCKED_PROCESS_CONTAINMENT_UNPROVEN",
        ),
        (
            "process-tree-containment",
            "deny",
            "BLOCKED_PROCESS_CONTAINMENT_UNPROVEN",
        ),
    ];
    let actual = SECURITY_SOURCE
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    if actual.len() != expected.len()
        || actual.iter().enumerate().any(|(index, fields)| {
            fields.len() != 4
                || fields[0] != expected[index].0
                || fields[1] != "runner"
                || fields[2] != expected[index].1
                || fields[3] != expected[index].2
        })
    {
        return Err(EvaluationError::EvidenceInventoryInvalid);
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        write!(&mut output, "{byte:02x}").expect("writing a digest to String cannot fail");
    }
    output
}

/// 언어 toolchain의 read-only capability probe 결과입니다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageCapability {
    /// 언어입니다.
    pub language: Language,
    /// checked-in descriptor의 runner 이름입니다.
    pub executable: String,
    /// checked-in descriptor의 absolute executable path입니다.
    pub executable_abs_path: Option<String>,
    /// locked runner version입니다.
    pub version: Option<String>,
    /// checked-in executable digest입니다.
    pub expected_executable_sha256: Option<String>,
    /// checked-in lock/source digest입니다.
    pub source_lock_hash: Option<String>,
    /// runner provenance revision입니다.
    pub provenance_revision: Option<String>,
    /// checked-in runner가 provision되어 있는지 여부입니다.
    pub available: bool,
    /// checked-in Fory runner가 없을 때의 정확한 blocker입니다.
    pub blocker_code: String,
}

/// IDL compiler (`foryc`) capability의 read-only probe 결과입니다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdlCompilerCapability {
    /// compiler executable입니다.
    pub executable: String,
    /// ambient PATH를 사용하지 않으므로 실행 경로는 기록하지 않습니다.
    pub resolved_path: Option<String>,
    /// checked-in compiler receipt의 version입니다.
    pub version: Option<String>,
    /// checked-in compiler/generated receipt가 유효한지 여부입니다.
    pub available: bool,
    /// 실행 불가 이유입니다.
    pub blocker_code: String,
    /// compiler receipt의 source reference입니다.
    pub provenance_ref: String,
    /// compiler receipt의 SHA-256입니다.
    pub provenance_sha256: String,
}

/// checked-in runner descriptor만 읽고 ambient toolchain을 실행하지 않습니다.
pub fn probe_language_capabilities() -> Vec<LanguageCapability> {
    let manifest = serde_json::from_str::<RunnerDigestManifest>(RUNNER_DIGEST_MANIFEST_SOURCE)
        .expect("checked-in runner digest manifest must be valid");
    EXPECTED_LANGUAGES
        .into_iter()
        .map(|language| {
            let descriptor = manifest
                .runners
                .iter()
                .find(|runner| runner.language == language)
                .expect("runner digest manifest must cover every language");
            LanguageCapability {
                language,
                executable: descriptor.runner.clone(),
                executable_abs_path: descriptor.executable_abs_path.clone(),
                version: descriptor.version.clone(),
                expected_executable_sha256: descriptor.expected_executable_sha256.clone(),
                source_lock_hash: descriptor.source_lock_hash.clone(),
                provenance_revision: descriptor.provenance_revision.clone(),
                available: descriptor.expected_executable_sha256.is_some()
                    && descriptor.executable_abs_path.is_some(),
                blocker_code: manifest.blocker_code.clone(),
            }
        })
        .collect()
}

/// checked-in `foryc` compile receipt를 읽고 ambient PATH를 사용하지 않습니다.
pub fn probe_idl_compiler() -> IdlCompilerCapability {
    let manifest = serde_json::from_str::<ExpectedSourcesManifest>(EXPECTED_SOURCES_SOURCE)
        .expect("checked-in expected sources manifest must be valid");
    let source = manifest
        .sources
        .iter()
        .find(|source| source.name == "fory-compiler")
        .expect("expected sources must include fory-compiler");
    let receipt_valid = source.version == "1.7.8"
        && source.compile_status == "pass"
        && source.console_script.as_deref() == Some("foryc")
        && source.schema_path.as_deref()
            == Some("benchmark/fory-evaluation/schema/fory-fixtures.fdl")
        && source.schema_sha256.as_deref() == Some(&sha256_hex(FDL_SOURCE.as_bytes()))
        && source.generated_output_manifest.as_deref()
            == Some("benchmark/fory-evaluation/provenance/generated-output-v1.json")
        && source.generated_output_manifest_sha256.as_deref()
            == Some(&sha256_hex(GENERATED_OUTPUT_MANIFEST_SOURCE.as_bytes()));
    IdlCompilerCapability {
        executable: source
            .console_script
            .clone()
            .unwrap_or_else(|| "foryc".to_owned()),
        resolved_path: None,
        version: Some(source.version.clone()),
        available: receipt_valid,
        blocker_code: if receipt_valid {
            "BLOCKED_LANGUAGE_RUNNER_NOT_PROVISIONED".to_owned()
        } else {
            "BLOCKED_IDL_COMPILER_UNAVAILABLE".to_owned()
        },
        provenance_ref: "benchmark/fory-evaluation/provenance/expected-sources.json#fory-compiler"
            .to_owned(),
        provenance_sha256: sha256_hex(EXPECTED_SOURCES_SOURCE.as_bytes()),
    }
}

/// matrix의 하나의 deterministic evidence row입니다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatrixEvidenceRow {
    /// xlang 또는 IDL mode입니다.
    pub mode: MatrixMode,
    /// producer 언어입니다.
    pub producer: Language,
    /// consumer 언어입니다.
    pub consumer: Language,
    /// canonical fixture ID입니다.
    pub fixture_id: String,
    /// encode 또는 decode입니다.
    pub operation: String,
    /// same 또는 directed cross-language입니다.
    pub direction: String,
    /// raw Fory bytes 또는 combined decode payload입니다.
    pub payload_kind: String,
    /// 계획의 row-v1 canonical key입니다.
    pub row_key: String,
    /// 최종 상태입니다.
    pub row_status: MatrixRowStatus,
    /// 상태가 BLOCKED/FAIL일 때의 typed code입니다.
    pub blocker_code: Option<String>,
    /// 재현 가능한 sanitized command입니다.
    pub reproduction_command: String,
    /// source/evidence inventory reference입니다.
    pub source_ref: String,
    /// blocker evidence의 canonical reference입니다.
    pub evidence_ref: String,
    /// blocker evidence projection의 SHA-256입니다.
    pub evidence_sha256: String,
}

impl MatrixEvidenceRow {
    fn tuple_fields(&self) -> [String; 7] {
        [
            self.mode.to_string(),
            self.producer.to_string(),
            self.consumer.to_string(),
            self.fixture_id.clone(),
            self.operation.clone(),
            self.direction.clone(),
            self.payload_kind.clone(),
        ]
    }
}

const EVIDENCE_DOCUMENT_PATH: &str = "benchmark/evidence.json";
const NON_METRIC_REPRODUCTION_COMMAND: &str =
    "cargo run -p fory-evaluation --locked -- run --output <run-dir> --version 0.5.4";
const EMPTY_STREAM_SHA256: &str =
    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvidenceObject {
    status: MatrixRowStatus,
    blocker_code: Option<String>,
    reproduction_command: String,
    exit_code: Option<i32>,
    stdout_sha256: Option<String>,
    stderr_sha256: Option<String>,
    source_ref: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvidenceSource {
    source_key: String,
    kind: String,
    mode: String,
    runner: String,
    id: String,
    reproduction_command: String,
    status: MatrixRowStatus,
    expected_result: String,
    observed_result: String,
    blocker_code: Option<String>,
    stdout_sha256: String,
    stderr_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvidenceDocument {
    schema_version: String,
    rows: BTreeMap<String, EvidenceObject>,
    sources: BTreeMap<String, EvidenceSource>,
}

fn rfc6901_escape(value: &str) -> String {
    value.replace('~', "~0").replace('/', "~1")
}

fn pointer_token(value: &str) -> String {
    percent_encode(&rfc6901_escape(value))
}

fn evidence_pointer(key: &str) -> String {
    format!("{EVIDENCE_DOCUMENT_PATH}#/rows/{}", pointer_token(key))
}

fn source_pointer(key: &str) -> String {
    format!("{EVIDENCE_DOCUMENT_PATH}#/sources/{}", pointer_token(key))
}

fn evidence_source_key(kind: &str, mode: &str, runner: &str, id: &str) -> String {
    format!("evidence-v1|{kind}|{mode}|{runner}|{}", pointer_token(id))
}

fn canonical_value(value: &Value) -> Value {
    match value {
        Value::Object(object) => {
            let mut entries = object.iter().collect::<Vec<_>>();
            entries.sort_by(|left, right| left.0.cmp(right.0));
            let mut sorted = serde_json::Map::new();
            for (key, value) in entries {
                sorted.insert(key.clone(), canonical_value(value));
            }
            Value::Object(sorted)
        }
        Value::Array(values) => Value::Array(values.iter().map(canonical_value).collect()),
        other => other.clone(),
    }
}

fn canonical_json(value: &Value) -> Result<String, EvaluationError> {
    serde_json::to_string(&canonical_value(value))
        .map_err(|_| EvaluationError::EvidenceInventoryInvalid)
}

fn canonical_json_sha256(value: &Value) -> Result<String, EvaluationError> {
    Ok(sha256_hex(canonical_json(value)?.as_bytes()))
}

fn metric_evidence_object(row: &MatrixEvidenceRow, source_key: &str) -> EvidenceObject {
    EvidenceObject {
        status: row.row_status,
        blocker_code: row.blocker_code.clone(),
        reproduction_command: row.reproduction_command.clone(),
        exit_code: None,
        stdout_sha256: Some(EMPTY_STREAM_SHA256.to_owned()),
        stderr_sha256: Some(EMPTY_STREAM_SHA256.to_owned()),
        source_ref: Some(source_pointer(source_key)),
    }
}

fn metric_evidence_source(row: &MatrixEvidenceRow) -> EvidenceSource {
    let source_key = evidence_source_key(
        "generation-deadline",
        &row.mode.to_string(),
        "none",
        &row.row_key,
    );
    EvidenceSource {
        source_key,
        kind: "generation-deadline".to_owned(),
        mode: row.mode.to_string(),
        runner: "none".to_owned(),
        id: row.row_key.clone(),
        reproduction_command: row.reproduction_command.clone(),
        status: row.row_status,
        expected_result: row.row_status.to_string(),
        observed_result: row
            .blocker_code
            .clone()
            .unwrap_or_else(|| row.row_status.to_string()),
        blocker_code: row.blocker_code.clone(),
        stdout_sha256: EMPTY_STREAM_SHA256.to_owned(),
        stderr_sha256: EMPTY_STREAM_SHA256.to_owned(),
    }
}

#[allow(clippy::too_many_arguments)]
fn insert_non_metric_evidence(
    rows: &mut BTreeMap<String, EvidenceObject>,
    sources: &mut BTreeMap<String, EvidenceSource>,
    kind: &str,
    mode: &str,
    runner: &str,
    id: String,
    expected_result: String,
    blocker_code: &str,
) -> Result<(), EvaluationError> {
    let source_key = evidence_source_key(kind, mode, runner, &id);
    let source = EvidenceSource {
        source_key: source_key.clone(),
        kind: kind.to_owned(),
        mode: mode.to_owned(),
        runner: runner.to_owned(),
        id,
        reproduction_command: NON_METRIC_REPRODUCTION_COMMAND.to_owned(),
        status: MatrixRowStatus::Blocked,
        expected_result,
        observed_result: "BLOCKED".to_owned(),
        blocker_code: Some(blocker_code.to_owned()),
        stdout_sha256: EMPTY_STREAM_SHA256.to_owned(),
        stderr_sha256: EMPTY_STREAM_SHA256.to_owned(),
    };
    let evidence = EvidenceObject {
        status: MatrixRowStatus::Blocked,
        blocker_code: Some(blocker_code.to_owned()),
        reproduction_command: NON_METRIC_REPRODUCTION_COMMAND.to_owned(),
        exit_code: None,
        stdout_sha256: Some(EMPTY_STREAM_SHA256.to_owned()),
        stderr_sha256: Some(EMPTY_STREAM_SHA256.to_owned()),
        source_ref: Some(source_pointer(&source_key)),
    };
    if rows.insert(source_key.clone(), evidence).is_some()
        || sources.insert(source_key, source).is_some()
    {
        return Err(EvaluationError::EvidenceInventoryInvalid);
    }
    Ok(())
}

/// matrix 산출물에 결합하는 실행 provenance입니다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatrixProvenance {
    /// source commit입니다.
    pub repository_commit: String,
    /// fixture manifest version입니다.
    pub fixture_manifest_version: String,
    /// fixture manifest digest입니다.
    pub fixture_manifest_digest: String,
    /// Rust compiler provenance입니다.
    pub rustc: String,
    /// Cargo provenance입니다.
    pub cargo: String,
    /// 실행 platform입니다.
    pub platform: String,
    /// CPU 식별자입니다.
    pub cpu_model: String,
    /// 실행 시각입니다.
    pub timestamp_unix: u64,
    /// 실제 command입니다.
    pub command: String,
    /// checked-in evidence inventory digest입니다.
    pub inventory_sha256: String,
    /// checked-in runner manifest digest입니다.
    pub runner_manifest_sha256: String,
    /// checked-in generated-output manifest digest입니다.
    pub generated_output_manifest_sha256: String,
    /// checked-in generated-output combined digest입니다.
    pub generated_output_sha256: String,
}

impl MatrixProvenance {
    fn from_metadata(metadata: &RunMetadata) -> Self {
        let expected_sources =
            serde_json::from_str::<serde_json::Value>(EXPECTED_SOURCES_SOURCE).unwrap();
        let generated_output_sha256 = expected_sources["sources"]
            .as_array()
            .and_then(|sources| {
                sources
                    .iter()
                    .find(|source| source["name"] == "fory-compiler")
            })
            .and_then(|source| source["generated_output_sha256"].as_str())
            .unwrap_or_default()
            .to_owned();
        let generated_output_manifest_sha256 = expected_sources["sources"]
            .as_array()
            .and_then(|sources| {
                sources
                    .iter()
                    .find(|source| source["name"] == "fory-compiler")
            })
            .and_then(|source| source["generated_output_manifest_sha256"].as_str())
            .unwrap_or_default()
            .to_owned();
        Self {
            repository_commit: metadata.repository_commit.clone(),
            fixture_manifest_version: metadata.fixture_manifest_version.clone(),
            fixture_manifest_digest: metadata.fixture_manifest_digest.clone(),
            rustc: metadata.rustc.clone(),
            cargo: metadata.cargo.clone(),
            platform: metadata.platform.clone(),
            cpu_model: metadata.cpu_model.clone(),
            timestamp_unix: metadata.timestamp_unix,
            command: metadata.command.clone(),
            inventory_sha256: sha256_hex(INVENTORY_SOURCE.as_bytes()),
            runner_manifest_sha256: sha256_hex(RUNNER_DIGEST_MANIFEST_SOURCE.as_bytes()),
            generated_output_manifest_sha256,
            generated_output_sha256,
        }
    }
}

fn percent_encode(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| {
            if matches!(byte,
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'~' | b'-'
            ) {
                (*byte as char).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

fn canonical_row_key(fields: &[String; 7]) -> String {
    let encoded = fields
        .iter()
        .map(|field| format!("{}:{}", field.len(), percent_encode(field)))
        .collect::<Vec<_>>()
        .join(";");
    format!("row-v1|7|{encoded}")
}

/// xlang와 Fory IDL matrix의 deterministic row 집합입니다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrossLanguageMatrix {
    /// fixed inventory입니다.
    pub inventory: EvidenceInventory,
    /// toolchain capability evidence입니다.
    pub capabilities: Vec<LanguageCapability>,
    /// Fory IDL compiler evidence입니다.
    pub idl_compiler: IdlCompilerCapability,
    /// 모든 matrix artifact에 결합되는 provenance입니다.
    pub provenance: MatrixProvenance,
    /// 600개 expected row입니다.
    pub rows: Vec<MatrixEvidenceRow>,
}

impl CrossLanguageMatrix {
    /// 외부 runner가 아직 provision되지 않은 상태를 정확히 600 BLOCKED rows로 만듭니다.
    pub fn blocked(catalog: &FixtureCatalog) -> Result<Self, EvaluationError> {
        let metadata = RunMetadata::from_catalog(catalog)?;
        Self::blocked_with_metadata(catalog, &metadata)
    }

    /// 실행 metadata를 결합해 blocker matrix를 materialize합니다.
    pub fn blocked_with_metadata(
        catalog: &FixtureCatalog,
        metadata: &RunMetadata,
    ) -> Result<Self, EvaluationError> {
        let inventory = EvidenceInventory::load()?;
        inventory.validate_against(catalog)?;
        let capabilities = probe_language_capabilities();
        let idl_compiler = probe_idl_compiler();
        let provenance = MatrixProvenance::from_metadata(metadata);
        let idl_blocker_code = if idl_compiler.available {
            "BLOCKED_LANGUAGE_RUNNER_NOT_PROVISIONED"
        } else {
            "BLOCKED_IDL_COMPILER_UNAVAILABLE"
        };
        let mut rows = Vec::with_capacity(600);
        for mode in &inventory.modes {
            for producer in EXPECTED_LANGUAGES {
                for consumer in EXPECTED_LANGUAGES {
                    for fixture_id in &inventory.fixture_ids {
                        for operation in EXPECTED_OPERATIONS {
                            let same = producer == consumer;
                            let direction = if same { "same" } else { "producer_to_consumer" };
                            let blocker_code = match mode.mode {
                                MatrixMode::XlangObject => "BLOCKED_RUNNER_NOT_PROVISIONED",
                                MatrixMode::ForyIdl => idl_blocker_code,
                            };
                            let payload_kind = if operation == "encode" {
                                "raw_fory"
                            } else {
                                "combined"
                            };
                            let row_key = canonical_row_key(&[
                                mode.mode.to_string(),
                                producer.to_string(),
                                consumer.to_string(),
                                fixture_id.clone(),
                                operation.to_owned(),
                                direction.to_owned(),
                                payload_kind.to_owned(),
                            ]);
                            let source_ref = if mode.mode == MatrixMode::ForyIdl {
                                "benchmark/fory-evaluation/provenance/expected-sources.json#fory-compiler"
                                    .to_owned()
                            } else {
                                "benchmark/fory-evaluation/provenance/expected-runner-digests.json"
                                    .to_owned()
                            };
                            rows.push(MatrixEvidenceRow {
                                mode: mode.mode,
                                producer,
                                consumer,
                                fixture_id: fixture_id.clone(),
                                operation: operation.to_owned(),
                                direction: direction.to_owned(),
                                payload_kind: payload_kind.to_owned(),
                                row_key,
                                row_status: MatrixRowStatus::Blocked,
                                blocker_code: Some(blocker_code.to_owned()),
                                reproduction_command: "cargo run -p fory-evaluation --locked -- run --output <run-dir> --version 0.5.4".to_owned(),
                                source_ref,
                                evidence_ref: String::new(),
                                evidence_sha256: String::new(),
                            });
                        }
                    }
                }
            }
        }
        let mut matrix = Self {
            inventory,
            capabilities,
            idl_compiler,
            provenance,
            rows,
        };
        matrix.bind_metric_evidence()?;
        matrix.validate()?;
        Ok(matrix)
    }

    fn bind_metric_evidence(&mut self) -> Result<(), EvaluationError> {
        for row in &mut self.rows {
            let source = metric_evidence_source(row);
            let object = metric_evidence_object(row, &source.source_key);
            let value = serde_json::to_value(object)
                .map_err(|_| EvaluationError::EvidenceInventoryInvalid)?;
            row.evidence_ref = evidence_pointer(&row.row_key);
            row.evidence_sha256 = canonical_json_sha256(&value)?;
        }
        Ok(())
    }

    fn evidence_document(&self) -> Result<EvidenceDocument, EvaluationError> {
        let mut rows = BTreeMap::new();
        let mut sources = BTreeMap::new();
        for row in &self.rows {
            let source = metric_evidence_source(row);
            let row_key = row.row_key.clone();
            if rows
                .insert(row_key, metric_evidence_object(row, &source.source_key))
                .is_some()
                || sources.insert(source.source_key.clone(), source).is_some()
            {
                return Err(EvaluationError::EvidenceInventoryInvalid);
            }
        }

        for line in EVOLUTION_SOURCE.lines().skip(1) {
            let fields = line.split('\t').collect::<Vec<_>>();
            for mode in [MatrixMode::XlangObject, MatrixMode::ForyIdl] {
                insert_non_metric_evidence(
                    &mut rows,
                    &mut sources,
                    "evolution",
                    &mode.to_string(),
                    "none",
                    format!("{}|{}|{}", fields[0], fields[1], fields[2]),
                    fields[7].to_owned(),
                    fields[8],
                )?;
            }
        }
        for line in REFERENCE_SOURCE.lines().skip(1) {
            let fields = line.split('\t').collect::<Vec<_>>();
            insert_non_metric_evidence(
                &mut rows,
                &mut sources,
                "reference",
                fields[0],
                "none",
                format!("{}|{}", fields[1], fields[2]),
                fields[3].to_owned(),
                fields[4],
            )?;
        }
        for line in MALFORMED_SOURCE.lines().skip(1) {
            let fields = line.split('\t').collect::<Vec<_>>();
            let expected_result = format!(
                "category={};first_failure_code={};precedence_stage={};outcome={}",
                fields[4],
                fields[6],
                fields[3],
                fields[5].to_ascii_uppercase()
            );
            let blocker_code = if fields[1] == "runner" {
                "BLOCKED_RUNNER_NOT_PROVISIONED"
            } else {
                "BLOCKED_NON_METRIC_ORACLE_NOT_EXECUTED"
            };
            if fields[1] == "all" {
                for mode in [
                    "native_rust".to_owned(),
                    MatrixMode::XlangObject.to_string(),
                    MatrixMode::ForyIdl.to_string(),
                ] {
                    insert_non_metric_evidence(
                        &mut rows,
                        &mut sources,
                        "malformed",
                        &mode,
                        "none",
                        fields[0].to_owned(),
                        expected_result.clone(),
                        blocker_code,
                    )?;
                }
            } else {
                for mode in [MatrixMode::XlangObject, MatrixMode::ForyIdl] {
                    for language in EXPECTED_LANGUAGES {
                        insert_non_metric_evidence(
                            &mut rows,
                            &mut sources,
                            "malformed",
                            &mode.to_string(),
                            &language.to_string(),
                            fields[0].to_owned(),
                            expected_result.clone(),
                            blocker_code,
                        )?;
                    }
                }
            }
        }
        for stage in EXPECTED_PRECEDENCE_STAGES {
            for mode in ["native_rust", "xlang_object", "fory_idl"] {
                insert_non_metric_evidence(
                    &mut rows,
                    &mut sources,
                    "precedence",
                    mode,
                    "none",
                    stage.to_owned(),
                    format!("exact_precedence={stage}"),
                    "BLOCKED_PRECEDENCE_ORACLE_NOT_EXECUTED",
                )?;
            }
        }
        for line in SECURITY_SOURCE.lines().skip(1) {
            let fields = line.split('\t').collect::<Vec<_>>();
            insert_non_metric_evidence(
                &mut rows,
                &mut sources,
                "security",
                "native_rust",
                "rust",
                fields[0].to_owned(),
                fields[2].to_owned(),
                fields[3],
            )?;
            for mode in [MatrixMode::XlangObject, MatrixMode::ForyIdl] {
                for language in EXPECTED_LANGUAGES {
                    insert_non_metric_evidence(
                        &mut rows,
                        &mut sources,
                        "security",
                        &mode.to_string(),
                        &language.to_string(),
                        fields[0].to_owned(),
                        fields[2].to_owned(),
                        fields[3],
                    )?;
                }
            }
        }
        if rows.len() != 973 || sources.len() != 973 {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        Ok(EvidenceDocument {
            schema_version: "evidence-v1".to_owned(),
            rows,
            sources,
        })
    }

    /// canonical-json-v1 규칙으로 전체 metric/non-metric 증거를 렌더링합니다.
    pub fn render_evidence_json(&self) -> Result<String, EvaluationError> {
        let document = self.evidence_document()?;
        let value = serde_json::to_value(document)
            .map_err(|_| EvaluationError::EvidenceInventoryInvalid)?;
        canonical_json(&value)
    }

    /// evidence 문서와 row/source pointer·digest binding을 독립적으로 검증합니다.
    pub fn validate_evidence_json(&self, json: &str) -> Result<(), EvaluationError> {
        let value = serde_json::from_str::<Value>(json)
            .map_err(|_| EvaluationError::EvidenceInventoryInvalid)?;
        let document = serde_json::from_value::<EvidenceDocument>(value.clone())
            .map_err(|_| EvaluationError::EvidenceInventoryInvalid)?;
        if canonical_json(&value)? != json {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        for row in &self.rows {
            let source = metric_evidence_source(row);
            let object = document
                .rows
                .get(&row.row_key)
                .ok_or(EvaluationError::EvidenceInventoryInvalid)?;
            if object.source_ref.as_deref() != Some(source_pointer(&source.source_key).as_str())
                || row.evidence_ref != evidence_pointer(&row.row_key)
                || row.evidence_sha256
                    != canonical_json_sha256(
                        &serde_json::to_value(object)
                            .map_err(|_| EvaluationError::EvidenceInventoryInvalid)?,
                    )?
            {
                return Err(EvaluationError::EvidenceInventoryInvalid);
            }
            if document.sources.get(&source.source_key) != Some(&source) {
                return Err(EvaluationError::EvidenceInventoryInvalid);
            }
        }
        let expected = self.evidence_document()?;
        if document != expected {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        Ok(())
    }

    /// row cardinality, unique key, and status binding을 검증합니다.
    pub fn validate(&self) -> Result<(), EvaluationError> {
        let mut keys = BTreeSet::new();
        for mode in [MatrixMode::XlangObject, MatrixMode::ForyIdl] {
            let expected = self.inventory.expected_rows(mode);
            let rows = self
                .rows
                .iter()
                .filter(|row| row.mode == mode)
                .collect::<Vec<_>>();
            if rows.len() != expected
                || rows.iter().any(|row| {
                    let fields = row.tuple_fields();
                    let expected_key = canonical_row_key(&fields);
                    let expected_blocker = match row.mode {
                        MatrixMode::XlangObject => "BLOCKED_RUNNER_NOT_PROVISIONED",
                        MatrixMode::ForyIdl if self.idl_compiler.available => {
                            "BLOCKED_LANGUAGE_RUNNER_NOT_PROVISIONED"
                        }
                        MatrixMode::ForyIdl => "BLOCKED_IDL_COMPILER_UNAVAILABLE",
                    };
                    let Some(blocker_code) = row.blocker_code.as_deref() else {
                        return true;
                    };
                    row.row_status != MatrixRowStatus::Blocked
                        || blocker_code != expected_blocker
                        || !EXPECTED_LANGUAGES.contains(&row.producer)
                        || !EXPECTED_LANGUAGES.contains(&row.consumer)
                        || !EXPECTED_FIXTURES.contains(&row.fixture_id.as_str())
                        || !EXPECTED_OPERATIONS.contains(&row.operation.as_str())
                        || row.direction
                            != if row.producer == row.consumer {
                                "same"
                            } else {
                                "producer_to_consumer"
                            }
                        || row.payload_kind
                            != if row.operation == "encode" {
                                "raw_fory"
                            } else {
                                "combined"
                            }
                        || expected_key != row.row_key
                        || !keys.insert(row.row_key.clone())
                        || row.evidence_ref != evidence_pointer(&row.row_key)
                })
            {
                return Err(EvaluationError::EvidenceInventoryInvalid);
            }
        }
        if keys.len() != self.rows.len() {
            return Err(EvaluationError::EvidenceInventoryInvalid);
        }
        for row in &self.rows {
            let object = metric_evidence_object(row, &metric_evidence_source(row).source_key);
            let expected_sha = canonical_json_sha256(
                &serde_json::to_value(object)
                    .map_err(|_| EvaluationError::EvidenceInventoryInvalid)?,
            )?;
            if row.evidence_sha256 != expected_sha {
                return Err(EvaluationError::EvidenceInventoryInvalid);
            }
        }
        self.validate_evidence_json(&self.render_evidence_json()?)?;
        Ok(())
    }

    /// matrix CSV를 deterministic하게 렌더링합니다.
    pub fn render_csv(&self) -> String {
        let mut output = String::from(
            "mode,producer,consumer,fixture_id,operation,direction,payload_kind,row_key,row_status,blocker_code,reproduction_command,source_ref,evidence_ref,evidence_sha256\n",
        );
        for row in &self.rows {
            output.push_str(
                &[
                    row.mode.to_string(),
                    row.producer.to_string(),
                    row.consumer.to_string(),
                    row.fixture_id.clone(),
                    row.operation.clone(),
                    row.direction.clone(),
                    row.payload_kind.clone(),
                    row.row_key.clone(),
                    row.row_status.to_string(),
                    row.blocker_code.clone().unwrap_or_default(),
                    row.reproduction_command.clone(),
                    row.source_ref.clone(),
                    row.evidence_ref.clone(),
                    row.evidence_sha256.clone(),
                ]
                .into_iter()
                .map(|field| csv_field(&field))
                .collect::<Vec<_>>()
                .join(","),
            );
            output.push('\n');
        }
        output
    }

    /// 하나의 mode만 deterministic하게 렌더링합니다.
    pub fn render_mode_csv(&self, mode: MatrixMode) -> String {
        let mut filtered = self.clone();
        filtered.rows.retain(|row| row.mode == mode);
        filtered.render_csv()
    }

    /// matrix manifest와 toolchain capability를 JSON으로 렌더링합니다.
    pub fn render_manifest(&self) -> Result<String, EvaluationError> {
        let mut by_mode = BTreeMap::new();
        for mode in [MatrixMode::XlangObject, MatrixMode::ForyIdl] {
            let rows = self.rows.iter().filter(|row| row.mode == mode).count();
            by_mode.insert(mode.to_string(), rows);
        }
        let evidence_document = self.evidence_document()?;
        let evidence_keys = evidence_document.rows.keys().cloned().collect::<Vec<_>>();
        let metric_keys = self
            .rows
            .iter()
            .map(|row| row.row_key.clone())
            .collect::<BTreeSet<_>>();
        let evidence_rows = evidence_document
            .rows
            .iter()
            .filter(|(key, _)| !metric_keys.contains(*key))
            .map(|(key, row)| {
                serde_json::json!({
                    "key": key,
                    "status": row.status,
                    "blocker_code": row.blocker_code,
                    "reproduction_command": row.reproduction_command,
                    "evidence_ref": evidence_pointer(key),
                })
            })
            .collect::<Vec<_>>();
        let evidence_sha256 = canonical_json_sha256(
            &serde_json::to_value(&evidence_document)
                .map_err(|_| EvaluationError::EvidenceInventoryInvalid)?,
        )?;
        serde_json::to_string_pretty(&serde_json::json!({
            "schema_version": 1,
            "status": "BLOCKED",
            "reason": "required language runners and/or foryc are not provisioned in this locked workspace",
            "repository_commit": self.provenance.repository_commit,
            "fixture_manifest_version": self.provenance.fixture_manifest_version,
            "fixture_manifest_digest": self.provenance.fixture_manifest_digest,
            "rustc": self.provenance.rustc,
            "cargo": self.provenance.cargo,
            "platform": self.provenance.platform,
            "cpu_model": self.provenance.cpu_model,
            "timestamp_unix": self.provenance.timestamp_unix,
            "command": self.provenance.command,
            "source_hashes": {
                "evidence_inventory_sha256": self.provenance.inventory_sha256,
                "runner_manifest_sha256": self.provenance.runner_manifest_sha256,
                "generated_output_manifest_sha256": self.provenance.generated_output_manifest_sha256,
                "generated_output_sha256": self.provenance.generated_output_sha256,
            },
            "expected_rows": self.rows.len(),
            "observed_rows": self.rows.len(),
            "expected_metric_rows": self.rows.len(),
            "observed_metric_rows": self.rows.len(),
            "evidence_document": EVIDENCE_DOCUMENT_PATH,
            "expected_evidence_rows": 973,
            "observed_evidence_rows": 973,
            "expected_by_mode": by_mode,
            "evidence_sha256": evidence_sha256,
            "expected_evidence_keys": evidence_keys,
            "observed_evidence_keys": evidence_document.rows.keys().cloned().collect::<Vec<_>>(),
            "evidence_rows": evidence_rows,
            "capabilities": self.capabilities,
            "idl_compiler": self.idl_compiler,
            "rows": self.rows,
        }))
        .map_err(|_| EvaluationError::EvidenceInventoryInvalid)
    }

    /// reader-facing Korean blocker report를 렌더링합니다.
    pub fn render_report(&self) -> String {
        let provisioned = self
            .capabilities
            .iter()
            .filter(|capability| capability.available)
            .map(|capability| capability.language.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "# Fory xlang/IDL matrix 평가\n\nstatus: BLOCKED\nexpected_rows: {}\nobserved_rows: {}\nrepository_commit: {}\nfixture_manifest_digest: {}\ninventory_sha256: {}\nrunner_manifest_sha256: {}\ngenerated_output_manifest_sha256: {}\ngenerated_output_sha256: {}\n\n## 판정\n\nRust xlang probe는 별도 Rust 증거로 유지하지만, 다섯 언어 runner가 checked-in locked/offline 계약으로 provision되지 않아 600개 cross-language row를 실행하지 않았습니다. 모든 row는 `BLOCKED_RUNNER_NOT_PROVISIONED`, `BLOCKED_LANGUAGE_RUNNER_NOT_PROVISIONED` 또는 `BLOCKED_IDL_COMPILER_UNAVAILABLE`로 materialize했습니다. 이 판정은 ambient `PATH` probe가 아니라 checked-in runner/compiler receipt에 결합합니다.\n\n- checked-in runner가 provision된 언어: {}\n- Fory IDL compiler receipt: {}\n- production `crates/serialization`과 root feature graph: 변경하지 않음\n- partial matrix 성공: 허용하지 않음\n\n## 재현\n\n`cargo run -p fory-evaluation --locked -- run --output <run-dir> --version 0.5.4`\n\n`foryc` generated-output hash는 checked-in provenance에 기록했지만, 각 언어 runtime runner와 locked/offline dependency가 모두 확보될 때까지 동일 inventory는 BLOCKED로 유지합니다.\n",
            self.rows.len(),
            self.rows.len(),
            self.provenance.repository_commit,
            self.provenance.fixture_manifest_digest,
            self.provenance.inventory_sha256,
            self.provenance.runner_manifest_sha256,
            self.provenance.generated_output_manifest_sha256,
            self.provenance.generated_output_sha256,
            if provisioned.is_empty() {
                "없음"
            } else {
                &provisioned
            },
            if self.idl_compiler.available {
                "checked-in compile receipt validated; runtime runner remains blocked"
            } else {
                "BLOCKED_IDL_COMPILER_UNAVAILABLE"
            }
        )
    }
}

fn csv_field(value: &str) -> String {
    if value
        .chars()
        .any(|character| matches!(character, ',' | '"' | '\n' | '\r'))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_expands_to_two_three_hundred_row_modes() {
        let catalog = FixtureCatalog::load().expect("fixture catalog");
        let matrix = CrossLanguageMatrix::blocked(&catalog).expect("matrix contract");
        assert_eq!(matrix.rows.len(), 600);
        assert_eq!(
            matrix
                .rows
                .iter()
                .filter(|row| row.mode == MatrixMode::XlangObject)
                .count(),
            300
        );
        assert_eq!(
            matrix
                .rows
                .iter()
                .filter(|row| row.mode == MatrixMode::ForyIdl)
                .count(),
            300
        );
        assert!(matrix.rows.iter().all(|row| {
            row.row_status == MatrixRowStatus::Blocked && row.blocker_code.is_some()
        }));
    }

    #[test]
    fn row_keys_are_unique_and_csv_is_escaped() {
        let catalog = FixtureCatalog::load().expect("fixture catalog");
        let matrix = CrossLanguageMatrix::blocked(&catalog).expect("matrix contract");
        let csv = matrix.render_csv();
        assert_eq!(csv.lines().count(), 601);
        assert!(
            csv.lines()
                .next()
                .unwrap()
                .starts_with("mode,producer,consumer")
        );
        assert!(csv.contains("BLOCKED_RUNNER_NOT_PROVISIONED"));
        assert!(
            csv.contains("BLOCKED_IDL_COMPILER_UNAVAILABLE")
                || csv.contains("BLOCKED_LANGUAGE_RUNNER_NOT_PROVISIONED")
        );
    }
}
