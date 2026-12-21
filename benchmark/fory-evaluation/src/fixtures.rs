use crate::{EvaluationError, ResourceBudget};
use std::collections::BTreeMap;

/// 기존 0.5.0 serialization benchmark가 공유하는 canonical source 경로입니다.
pub const CANONICAL_FIXTURE_SOURCE: &str = "docs/benchmark/serialization-fixtures.tsv";
/// 기존 0.5.0 fixture manifest의 고정 revision입니다.
pub const FIXTURE_MANIFEST_VERSION: &str = "serialization-0.5.0-v1";
/// checked-in canonical TSV에 대한 trusted digest입니다.
pub const TRUSTED_CANONICAL_SOURCE_DIGEST: &str = "fnv1a64:9c8463ee8a12742e";
/// checked-in fixture manifest에 대한 trusted digest입니다.
pub const TRUSTED_FIXTURE_MANIFEST_DIGEST: &str = "fnv1a64:283ce88456c93704";
const FIXTURE_HEADER: &str =
    "fixture_id\tfixture_kind\tfixture_size\titerations\tcanonical_payload";
const MANIFEST_HEADER: &str = "manifest_version,fixture_id,fixture_kind,fixture_size,description,iterations,canonical_source,canonical_checksum";
/// canonical TSV 입력의 최대 크기입니다.
pub const MAX_CANONICAL_SOURCE_BYTES: usize = 1024 * 1024;
/// canonical manifest 입력의 최대 크기입니다.
pub const MAX_FIXTURE_MANIFEST_BYTES: usize = 1024 * 1024;
const EXPECTED_FIXTURE_IDS: [&str; 6] = [
    "small_nested_dto",
    "collection_list",
    "unicode_text_heavy",
    "numeric_heavy",
    "optional_null_like",
    "medium_cache_payload",
];

/// canonical TSV 한 행을 typed fixture로 보존합니다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureSpec {
    /// canonical fixture ID입니다.
    pub id: String,
    /// fixture kind입니다.
    pub kind: String,
    /// fixture size class입니다.
    pub size: String,
    /// steady-state iteration 수입니다.
    pub iterations: u32,
    /// 원본에서 읽은 canonical payload입니다.
    pub canonical_payload: String,
    /// manifest가 선언한 FNV-1a 64-bit checksum입니다.
    pub canonical_checksum: String,
}

/// canonical source와 manifest를 함께 읽은 authoritative fixture 집합입니다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureCatalog {
    manifest_version: String,
    source_path: String,
    source_bytes: u64,
    manifest_bytes: u64,
    source_digest: String,
    manifest_digest: String,
    fixtures: Vec<FixtureSpec>,
}

impl FixtureCatalog {
    /// 저장소에 checked-in 된 0.5.0 source와 manifest를 읽습니다.
    pub fn load() -> Result<Self, EvaluationError> {
        let catalog = Self::from_sources(
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/benchmark/serialization-fixtures.tsv"
            )),
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/benchmark/serialization-fixtures-manifest.csv"
            )),
        )?;
        if catalog.source_digest != TRUSTED_CANONICAL_SOURCE_DIGEST
            || catalog.manifest_digest != TRUSTED_FIXTURE_MANIFEST_DIGEST
        {
            return Err(EvaluationError::FixtureDigestMismatch);
        }
        Ok(catalog)
    }

    /// 테스트나 재현 도구가 제공한 source/manifest 쌍을 검증합니다.
    pub fn from_sources(source: &str, manifest: &str) -> Result<Self, EvaluationError> {
        Self::from_sources_with_budget(source, manifest, ResourceBudget::default())
    }

    /// 고정 resource budget을 parser ingress에 적용해 source/manifest 쌍을 검증합니다.
    pub fn from_sources_with_budget(
        source: &str,
        manifest: &str,
        budget: ResourceBudget,
    ) -> Result<Self, EvaluationError> {
        if source.is_empty() || manifest.is_empty() {
            return Err(EvaluationError::EmptyInput);
        }
        if source.len() > MAX_CANONICAL_SOURCE_BYTES {
            return Err(EvaluationError::FixtureSourceTooLarge);
        }
        if manifest.len() > MAX_FIXTURE_MANIFEST_BYTES {
            return Err(EvaluationError::ManifestTooLarge);
        }
        if source.len() as u64 > budget.max_input_bytes {
            return Err(EvaluationError::BudgetExceeded(
                crate::BudgetViolation::InputBytes,
            ));
        }
        if manifest.len() as u64 > budget.max_schema_bytes {
            return Err(EvaluationError::BudgetExceeded(
                crate::BudgetViolation::SchemaBytes,
            ));
        }
        let source_rows = parse_source(source)?;
        let manifest_rows = parse_manifest(manifest)?;
        if source_rows.len() != EXPECTED_FIXTURE_IDS.len()
            || manifest_rows.len() != EXPECTED_FIXTURE_IDS.len()
        {
            return Err(EvaluationError::FixtureCatalogCardinality);
        }

        let mut manifest_by_id = BTreeMap::new();
        for row in manifest_rows {
            if manifest_by_id.insert(row.fixture_id.clone(), row).is_some() {
                return Err(EvaluationError::DuplicateFixture);
            }
        }

        let mut fixtures = Vec::with_capacity(source_rows.len());
        for (index, row) in source_rows.into_iter().enumerate() {
            if row.id != EXPECTED_FIXTURE_IDS[index] {
                return Err(EvaluationError::UnknownFixture);
            }
            let manifest_row = manifest_by_id
                .remove(&row.id)
                .ok_or(EvaluationError::ManifestMismatch)?;
            if manifest_row.manifest_version != FIXTURE_MANIFEST_VERSION
                || manifest_row.fixture_kind != row.kind
                || manifest_row.fixture_size != row.size
                || manifest_row.iterations != row.iterations
                || manifest_row.canonical_source != CANONICAL_FIXTURE_SOURCE
            {
                return Err(EvaluationError::ManifestMismatch);
            }
            let expected_checksum = format!("fnv1a64:{:016x}", fnv1a64(&row.canonical_payload));
            if manifest_row.canonical_checksum != expected_checksum {
                return Err(EvaluationError::FixtureChecksumMismatch);
            }
            fixtures.push(FixtureSpec {
                id: row.id,
                kind: row.kind,
                size: row.size,
                iterations: row.iterations,
                canonical_payload: row.canonical_payload,
                canonical_checksum: expected_checksum,
            });
        }
        if !manifest_by_id.is_empty() {
            return Err(EvaluationError::UnknownFixture);
        }

        Ok(Self {
            manifest_version: FIXTURE_MANIFEST_VERSION.to_owned(),
            source_path: CANONICAL_FIXTURE_SOURCE.to_owned(),
            source_bytes: source.len() as u64,
            manifest_bytes: manifest.len() as u64,
            source_digest: digest(source),
            manifest_digest: digest(manifest),
            fixtures,
        })
    }

    /// manifest revision을 반환합니다.
    pub fn manifest_version(&self) -> &str {
        &self.manifest_version
    }

    /// canonical source 경로를 반환합니다.
    pub fn source_path(&self) -> &str {
        &self.source_path
    }

    /// canonical TSV source의 실제 byte 수를 반환합니다.
    pub const fn source_bytes(&self) -> u64 {
        self.source_bytes
    }

    /// fixture manifest의 실제 byte 수를 반환합니다.
    pub const fn manifest_bytes(&self) -> u64 {
        self.manifest_bytes
    }

    /// canonical TSV source의 독립 digest를 반환합니다.
    pub fn source_digest(&self) -> &str {
        &self.source_digest
    }

    /// fixture manifest의 독립 digest를 반환합니다.
    pub fn manifest_digest(&self) -> &str {
        &self.manifest_digest
    }

    /// canonical fixture를 선언 순서대로 반환합니다.
    pub fn fixtures(&self) -> &[FixtureSpec] {
        &self.fixtures
    }

    /// fixture ID로 조회합니다.
    pub fn fixture(&self, id: &str) -> Result<&FixtureSpec, EvaluationError> {
        self.fixtures
            .iter()
            .find(|fixture| fixture.id == id)
            .ok_or(EvaluationError::UnknownFixture)
    }
}

#[derive(Debug)]
struct SourceRow {
    id: String,
    kind: String,
    size: String,
    iterations: u32,
    canonical_payload: String,
}

#[derive(Debug)]
struct ManifestRow {
    manifest_version: String,
    fixture_id: String,
    fixture_kind: String,
    fixture_size: String,
    iterations: u32,
    canonical_source: String,
    canonical_checksum: String,
}

fn parse_source(source: &str) -> Result<Vec<SourceRow>, EvaluationError> {
    let mut lines = source.lines();
    if lines.next() != Some(FIXTURE_HEADER) {
        return Err(EvaluationError::FixtureSourceMalformed);
    }
    lines
        .map(|line| {
            if line.is_empty() {
                return Err(EvaluationError::FixtureSourceMalformed);
            }
            let columns = line.split('\t').collect::<Vec<_>>();
            if columns.len() != 5 {
                return Err(EvaluationError::FixtureSourceMalformed);
            }
            let iterations = columns[3]
                .parse::<u32>()
                .map_err(|_| EvaluationError::InvalidFixtureField)?;
            if columns[0].is_empty()
                || columns[1].is_empty()
                || columns[2].is_empty()
                || columns[4].is_empty()
                || iterations == 0
            {
                return Err(EvaluationError::InvalidFixtureField);
            }
            Ok(SourceRow {
                id: columns[0].to_owned(),
                kind: columns[1].to_owned(),
                size: columns[2].to_owned(),
                iterations,
                canonical_payload: columns[4].to_owned(),
            })
        })
        .collect()
}

fn parse_manifest(manifest: &str) -> Result<Vec<ManifestRow>, EvaluationError> {
    let mut lines = manifest.lines();
    if lines.next() != Some(MANIFEST_HEADER) {
        return Err(EvaluationError::ManifestMalformed);
    }
    lines
        .map(|line| {
            let columns = parse_csv_line(line)?;
            if columns.len() != 8 {
                return Err(EvaluationError::ManifestMalformed);
            }
            let iterations = columns[5]
                .parse::<u32>()
                .map_err(|_| EvaluationError::ManifestMalformed)?;
            if columns[0].is_empty()
                || columns[1].is_empty()
                || columns[2].is_empty()
                || columns[3].is_empty()
                || columns[4].is_empty()
                || columns[6].is_empty()
                || columns[7].is_empty()
                || iterations == 0
            {
                return Err(EvaluationError::ManifestMalformed);
            }
            Ok(ManifestRow {
                manifest_version: columns[0].clone(),
                fixture_id: columns[1].clone(),
                fixture_kind: columns[2].clone(),
                fixture_size: columns[3].clone(),
                iterations,
                canonical_source: columns[6].clone(),
                canonical_checksum: columns[7].clone(),
            })
        })
        .collect()
}

fn parse_csv_line(line: &str) -> Result<Vec<String>, EvaluationError> {
    let mut columns = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                current.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => {
                columns.push(std::mem::take(&mut current));
            }
            _ => current.push(ch),
        }
    }
    if quoted {
        return Err(EvaluationError::ManifestMalformed);
    }
    columns.push(current);
    Ok(columns)
}

fn digest(value: &str) -> String {
    format!("fnv1a64:{:016x}", fnv1a64(value))
}

/// canonical payload에 사용하는 FNV-1a 64-bit hash입니다.
pub fn fnv1a64(value: &str) -> u64 {
    value
        .as_bytes()
        .iter()
        .fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        })
}
