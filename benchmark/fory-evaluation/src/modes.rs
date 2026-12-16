use crate::{EvaluationError, FixtureCatalog, FixtureSpec};
use std::collections::BTreeSet;
use std::fmt::{Display, Formatter};

const NATIVE_NAMESPACE: &str = "bluetape.fory.evaluation.native.v1";
const XLANG_NAMESPACE: &str = "bluetape.fory.evaluation.xlang.v1";
const IDL_NAMESPACE: &str = "bluetape.fory.evaluation.idl.v1";
const LOGICAL_NAMES: [&str; 6] = [
    "SmallNestedDto",
    "CollectionList",
    "UnicodeTextHeavy",
    "NumericHeavy",
    "OptionalNullLike",
    "MediumCachePayload",
];

/// 평가 harness가 분리해서 관측하는 Fory mode입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvaluationMode {
    /// Rust-only native mode입니다.
    NativeRust,
    /// cross-language object mode입니다.
    XlangObject,
    /// checked-in IDL subset mode입니다.
    ForyIdl,
}

impl EvaluationMode {
    /// mode의 고정 계약을 반환합니다.
    pub const fn contract(self) -> ModeContract {
        match self {
            Self::NativeRust => ModeContract {
                mode: Self::NativeRust,
                namespace: NATIVE_NAMESPACE,
                compatible: false,
                reference_tracking: true,
                registration: RegistrationKind::StaticRust,
                idl_revision: None,
            },
            Self::XlangObject => ModeContract {
                mode: Self::XlangObject,
                namespace: XLANG_NAMESPACE,
                compatible: true,
                reference_tracking: false,
                registration: RegistrationKind::ExplicitNameAllowlist,
                idl_revision: None,
            },
            Self::ForyIdl => ModeContract {
                mode: Self::ForyIdl,
                namespace: IDL_NAMESPACE,
                compatible: true,
                reference_tracking: false,
                registration: RegistrationKind::GeneratedStatic,
                idl_revision: Some("idl-v1"),
            },
        }
    }

    /// 모든 평가 mode를 선언 순서대로 반환합니다.
    pub const fn all() -> [Self; 3] {
        [Self::NativeRust, Self::XlangObject, Self::ForyIdl]
    }
}

impl Display for EvaluationMode {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::NativeRust => "native_rust",
            Self::XlangObject => "xlang_object",
            Self::ForyIdl => "fory_idl",
        })
    }
}

/// encode/decode 방향을 표현합니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FixtureDirection {
    /// canonical value를 encode합니다.
    Encode,
    /// encoded bytes를 decode합니다.
    Decode,
}

impl Display for FixtureDirection {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Encode => "encode",
            Self::Decode => "decode",
        })
    }
}

/// mode별 immutable configuration입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeContract {
    /// mode identifier입니다.
    pub mode: EvaluationMode,
    /// logical namespace입니다.
    pub namespace: &'static str,
    /// schema compatible flag입니다.
    pub compatible: bool,
    /// reference tracking flag입니다.
    pub reference_tracking: bool,
    /// registration allowlist 종류입니다.
    pub registration: RegistrationKind,
    /// IDL mode의 schema revision입니다.
    pub idl_revision: Option<&'static str>,
}

impl ModeContract {
    /// allowlist에 있는 logical name과 namespace를 검증합니다.
    pub fn validate_registration(
        &self,
        namespace: &str,
        logical_name: &str,
    ) -> Result<(), EvaluationError> {
        if namespace != self.namespace
            || !validate_namespace(namespace)
            || !validate_logical_name(logical_name)
            || !LOGICAL_NAMES.contains(&logical_name)
        {
            return Err(EvaluationError::InvalidModeRegistration);
        }
        Ok(())
    }
}

/// mode가 사용하는 registration 정책입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationKind {
    /// Rust type을 static으로 등록합니다.
    StaticRust,
    /// xlang logical name allowlist를 명시적으로 등록합니다.
    ExplicitNameAllowlist,
    /// IDL generated static model을 등록합니다.
    GeneratedStatic,
}

impl Display for RegistrationKind {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::StaticRust => "static_rust",
            Self::ExplicitNameAllowlist => "explicit_name_allowlist",
            Self::GeneratedStatic => "generated_static",
        })
    }
}

/// mode와 logical type의 registration tuple입니다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registration {
    /// registration mode입니다.
    pub mode: EvaluationMode,
    /// registration namespace입니다.
    pub namespace: String,
    /// registration logical name입니다.
    pub logical_name: String,
}

/// registry manifest의 fixture mapping입니다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryEntry {
    /// canonical fixture ID입니다.
    pub fixture_id: String,
    /// fixture kind입니다.
    pub fixture_kind: String,
    /// mode-independent logical type name입니다.
    pub logical_name: String,
    /// 해당 fixture의 기본 namespace입니다.
    pub namespace: String,
    /// canonical checksum입니다.
    pub canonical_checksum: String,
    /// field/tag 선언 순서입니다.
    pub field_order: String,
    /// expected value class입니다.
    pub expected_value_class: String,
}

/// checked-in registry.toml을 typed manifest로 표현합니다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryManifest {
    manifest_version: String,
    allowed_namespaces: Vec<String>,
    logical_names: Vec<String>,
    entries: Vec<RegistryEntry>,
}

impl RegistryManifest {
    /// checked-in registry와 canonical fixture를 함께 검증해 로드합니다.
    pub fn load(catalog: &FixtureCatalog) -> Result<Self, EvaluationError> {
        let manifest = Self::from_toml(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/schema/registry.toml"
        )))?;
        manifest.validate_against(catalog)?;
        Ok(manifest)
    }

    /// registry TOML을 syntax-level에서 typed manifest로 읽습니다.
    pub fn from_toml(source: &str) -> Result<Self, EvaluationError> {
        let mut manifest_version = None;
        let mut allowed_namespaces = None;
        let mut logical_names = None;
        let mut entries = Vec::new();
        let mut current: Option<RegistryEntryBuilder> = None;

        for line in source.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(section) = line
                .strip_prefix('[')
                .and_then(|value| value.strip_suffix(']'))
            {
                if let Some(builder) = current.take() {
                    entries.push(builder.finish()?);
                }
                let fixture_id = section
                    .strip_prefix("fixture.")
                    .filter(|value| !value.is_empty())
                    .ok_or(EvaluationError::RegistryMalformed)?;
                current = Some(RegistryEntryBuilder {
                    fixture_id: fixture_id.to_owned(),
                    ..RegistryEntryBuilder::default()
                });
                continue;
            }
            let (key, value) = line
                .split_once('=')
                .ok_or(EvaluationError::RegistryMalformed)?;
            let key = key.trim();
            let value = value.trim();
            if let Some(entry) = current.as_mut() {
                match key {
                    "fixture_kind" => entry.fixture_kind = Some(parse_string(value)?),
                    "logical_name" => entry.logical_name = Some(parse_string(value)?),
                    "namespace" => entry.namespace = Some(parse_string(value)?),
                    "canonical_checksum" => entry.canonical_checksum = Some(parse_string(value)?),
                    "field_order" => entry.field_order = Some(parse_string(value)?),
                    "expected_value_class" => {
                        entry.expected_value_class = Some(parse_string(value)?)
                    }
                    _ => return Err(EvaluationError::RegistryMalformed),
                }
            } else {
                match key {
                    "manifest_version" => manifest_version = Some(parse_string(value)?),
                    "allowed_namespaces" => allowed_namespaces = Some(parse_array(value)?),
                    "logical_names" => logical_names = Some(parse_array(value)?),
                    _ => return Err(EvaluationError::RegistryMalformed),
                }
            }
        }
        if let Some(builder) = current {
            entries.push(builder.finish()?);
        }
        Ok(Self {
            manifest_version: manifest_version.ok_or(EvaluationError::RegistryMalformed)?,
            allowed_namespaces: allowed_namespaces.ok_or(EvaluationError::RegistryMalformed)?,
            logical_names: logical_names.ok_or(EvaluationError::RegistryMalformed)?,
            entries,
        })
    }

    /// canonical fixture와 registry mapping을 검증합니다.
    pub fn validate_against(&self, catalog: &FixtureCatalog) -> Result<(), EvaluationError> {
        if self.manifest_version != "fory-evaluation-registry-v1"
            || self.allowed_namespaces
                != [NATIVE_NAMESPACE, XLANG_NAMESPACE, IDL_NAMESPACE]
                    .into_iter()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            || self.logical_names
                != LOGICAL_NAMES
                    .iter()
                    .map(|name| (*name).to_owned())
                    .collect::<Vec<_>>()
            || self.entries.len() != catalog.fixtures().len()
        {
            return Err(EvaluationError::RegistryMalformed);
        }
        let mut seen = BTreeSet::new();
        let mut seen_fixture_ids = BTreeSet::new();
        for entry in &self.entries {
            let fixture = catalog.fixture(&entry.fixture_id)?;
            if entry.fixture_kind != fixture.kind
                || entry.canonical_checksum != fixture.canonical_checksum
                || !self.allowed_namespaces.contains(&entry.namespace)
                || !self.logical_names.contains(&entry.logical_name)
                || !validate_namespace(&entry.namespace)
                || !validate_logical_name(&entry.logical_name)
                || entry.field_order.is_empty()
                || entry.expected_value_class.is_empty()
            {
                return Err(EvaluationError::RegistryMalformed);
            }
            if !seen_fixture_ids.insert(entry.fixture_id.clone()) {
                return Err(EvaluationError::DuplicateFixture);
            }
            if !seen.insert((entry.namespace.clone(), entry.logical_name.clone())) {
                return Err(EvaluationError::RegistryCollision);
            }
        }
        if catalog
            .fixtures()
            .iter()
            .any(|fixture| !seen_fixture_ids.contains(&fixture.id))
        {
            return Err(EvaluationError::ManifestMismatch);
        }
        Ok(())
    }

    /// registry entry를 선언 순서대로 반환합니다.
    pub fn entries(&self) -> &[RegistryEntry] {
        &self.entries
    }
}

/// mode 등록 tuple의 중복과 namespace/type 충돌을 검증합니다.
pub fn validate_registrations(registrations: &[Registration]) -> Result<(), EvaluationError> {
    let mut seen = BTreeSet::new();
    for registration in registrations {
        registration
            .mode
            .contract()
            .validate_registration(&registration.namespace, &registration.logical_name)?;
        if !seen.insert((
            registration.namespace.clone(),
            registration.logical_name.clone(),
        )) {
            return Err(EvaluationError::RegistryCollision);
        }
    }
    Ok(())
}

/// logical type name의 ASCII allowlist 규칙을 검증합니다.
pub fn validate_logical_name(value: &str) -> bool {
    validate_identifier(value)
}

/// namespace의 ASCII allowlist 규칙을 검증합니다.
pub fn validate_namespace(value: &str) -> bool {
    validate_identifier(value) && !value.contains("postcard-v1")
}

/// typed benchmark matrix row입니다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixRow {
    /// ecosystem label입니다.
    pub ecosystem: String,
    /// serializer format label입니다.
    pub format: String,
    /// adapter label입니다.
    pub adapter: String,
    /// 평가 mode입니다.
    pub mode: EvaluationMode,
    /// fixture ID입니다.
    pub fixture_id: String,
    /// fixture kind입니다.
    pub fixture_kind: String,
    /// fixture size class입니다.
    pub fixture_size: String,
    /// encode/decode 방향입니다.
    pub direction: FixtureDirection,
    /// 측정된 payload bytes입니다.
    pub encoded_bytes: Option<u64>,
    /// steady-state loop의 반복 횟수입니다.
    pub iterations: u32,
    /// 반복 loop 전체의 nanoseconds입니다.
    pub total_ns: Option<u128>,
    /// builder와 registration setup의 nanoseconds입니다.
    pub setup_ns: Option<u128>,
    /// allocator 계측 여부를 설명하는 provenance입니다.
    pub allocation_note: String,
    /// timing 측정 방법과 sample 정책입니다.
    pub timing_provenance: String,
}

impl MatrixRow {
    /// fixture catalog의 한 행을 평가 matrix row로 만듭니다.
    pub fn new(fixture: &FixtureSpec, mode: EvaluationMode, direction: FixtureDirection) -> Self {
        Self {
            ecosystem: "bluetape-rs".to_owned(),
            format: "fory".to_owned(),
            adapter: mode.to_string(),
            mode,
            fixture_id: fixture.id.clone(),
            fixture_kind: fixture.kind.clone(),
            fixture_size: fixture.size.clone(),
            direction,
            encoded_bytes: None,
            iterations: fixture.iterations,
            total_ns: None,
            setup_ns: None,
            allocation_note: "allocations-not-instrumented".to_owned(),
            timing_provenance: "rust-instant-loop".to_owned(),
        }
    }
}

#[derive(Debug, Default)]
struct RegistryEntryBuilder {
    fixture_id: String,
    fixture_kind: Option<String>,
    logical_name: Option<String>,
    namespace: Option<String>,
    canonical_checksum: Option<String>,
    field_order: Option<String>,
    expected_value_class: Option<String>,
}

impl RegistryEntryBuilder {
    fn finish(self) -> Result<RegistryEntry, EvaluationError> {
        Ok(RegistryEntry {
            fixture_id: self.fixture_id,
            fixture_kind: self
                .fixture_kind
                .ok_or(EvaluationError::RegistryMalformed)?,
            logical_name: self
                .logical_name
                .ok_or(EvaluationError::RegistryMalformed)?,
            namespace: self.namespace.ok_or(EvaluationError::RegistryMalformed)?,
            canonical_checksum: self
                .canonical_checksum
                .ok_or(EvaluationError::RegistryMalformed)?,
            field_order: self.field_order.ok_or(EvaluationError::RegistryMalformed)?,
            expected_value_class: self
                .expected_value_class
                .ok_or(EvaluationError::RegistryMalformed)?,
        })
    }
}

fn parse_string(value: &str) -> Result<String, EvaluationError> {
    let value = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .ok_or(EvaluationError::RegistryMalformed)?;
    if value.contains('\\') {
        return Err(EvaluationError::RegistryMalformed);
    }
    Ok(value.to_owned())
}

fn parse_array(value: &str) -> Result<Vec<String>, EvaluationError> {
    let value = value
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .ok_or(EvaluationError::RegistryMalformed)?;
    value
        .split(',')
        .map(|item| parse_string(item.trim()))
        .collect()
}

fn validate_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if value.len() > 128 || !first.is_ascii_alphabetic() {
        return false;
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
}
