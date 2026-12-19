//! Fory 1.7.8 API compile probe와 typed roundtrip 경계입니다.
//!
//! 이 모듈은 production serializer가 아니라 평가 전용 fixture를 실제 Fory
//! API에 연결하는 얇은 probe입니다. 등록은 첫 encode/decode 전에 끝내고,
//! Fory가 입증하지 못하는 decoded-byte/reference-count budget은 성공으로
//! 바꾸지 않고 `BLOCKED_DECODE_BUDGET_UNENFORCED`로 유지합니다.

use crate::{EvaluationError, EvaluationMode, FixtureCatalog, ResourceBudget};
use fory::{Fory, ForyStruct, RcWeak};
use std::cell::RefCell;
use std::fmt::{Display, Formatter};
use std::hint::black_box;
use std::rc::Rc;
use thiserror::Error;

/// Fory probe에서 payload를 포함하지 않고 반환하는 오류입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ProbeError {
    /// 등록 API가 실패했습니다.
    #[error("Fory registration failed")]
    Registration,
    /// encode API가 실패했습니다.
    #[error("Fory serialization failed")]
    Serialization,
    /// decode API가 실패했습니다.
    #[error("Fory deserialization failed")]
    Deserialization,
    /// 첫 root operation 이후 등록을 시도했습니다.
    #[error("Fory registration is frozen after the first root operation")]
    RegistrationFrozen,
    /// decode ingress가 configured raw-input cap을 초과했습니다.
    #[error("Fory decode input exceeds the configured cap: {actual} > {max}")]
    InputBytesExceeded { actual: u64, max: u64 },
}

/// 실제 Fory API가 증명한 probe 결과와 fail-closed 판정입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeStatus {
    /// typed API와 roundtrip이 통과했습니다.
    Pass,
    /// probe 자체가 예상하지 못한 오류로 실패했습니다.
    Failed,
    /// API가 승인 설계의 capability를 제공하지 않습니다.
    BlockedApiUnsupported,
    /// 해당 capability는 별도 API/compiler probe가 끝날 때까지 평가하지 않습니다.
    Deferred,
    /// decode 전에 전체 decoded-byte/reference budget을 입증할 수 없습니다.
    BlockedDecodeBudgetUnenforced,
}

impl Display for ProbeStatus {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Pass => "PASS",
            Self::Failed => "FAILED",
            Self::BlockedApiUnsupported => "BLOCKED_API_UNSUPPORTED",
            Self::Deferred => "DEFERRED_NOT_PROBED",
            Self::BlockedDecodeBudgetUnenforced => "BLOCKED_DECODE_BUDGET_UNENFORCED",
        })
    }
}

/// 승인된 decode budget 판정 문자열입니다.
pub const BLOCKED_DECODE_BUDGET_UNENFORCED: &str = "BLOCKED_DECODE_BUDGET_UNENFORCED";
/// Fory 1.7.8 IDL compiler surface는 별도 source/API probe로 평가할 대상입니다.
pub const FORY_IDL_DEFERRED_REASON: &str = "Fory 1.7.8 IDL compiler는 별도 Python fory-compiler==1.7.8/foryc 도구이며, pinned provenance만 기록했고 이 runtime probe에서는 compiler 설치·실행과 generated output hash 검증을 하지 않았습니다.";

/// Fory 1.7.8 public builder가 실제로 read-back할 수 있는 decode guard입니다.
///
/// 이 값들은 decoded allocation·container·dynamic depth를 제한하는 runtime guard이지,
/// 전체 decoded-byte/reference/record telemetry를 제공하는 계약이 아닙니다. 따라서
/// [`decode_budget_status`]는 이 구조체가 채워져도 `BLOCKED_DECODE_BUDGET_UNENFORCED`를
/// 유지합니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeGuardConfiguration {
    /// materialized graph memory의 근사 cap입니다.
    pub max_graph_memory_bytes: u64,
    /// 새 input byte로 뒷받침되지 않는 collection item의 root allowance입니다.
    pub max_unbacked_container_items: u64,
    /// dynamic object nesting depth cap입니다.
    pub max_dyn_depth: u64,
}

/// 내부 Fory 객체를 외부에 노출하지 않는 평가 probe입니다.
pub struct ForyProbe {
    fory: Fory,
    mode: EvaluationMode,
    fixtures: CanonicalFixtures,
}

/// timed loop에서 재생성하지 않는 canonical typed 값 집합입니다.
#[derive(Debug)]
struct CanonicalFixtures {
    small: SmallNestedDto,
    collection: CollectionList,
    unicode: UnicodeTextHeavy,
    numeric: NumericHeavy,
    optional: OptionalNullLike,
    cache: MediumCachePayload,
}

impl CanonicalFixtures {
    fn new() -> Self {
        let (small, collection, unicode, numeric, optional, cache) = canonical_values();
        Self {
            small,
            collection,
            unicode,
            numeric,
            optional,
            cache,
        }
    }
}

impl ForyProbe {
    /// probe가 사용하는 평가 mode입니다.
    pub const fn mode(&self) -> EvaluationMode {
        self.mode
    }

    /// xlang 호환 mode인지 반환합니다.
    pub const fn is_xlang(&self) -> bool {
        matches!(self.mode, EvaluationMode::XlangObject)
    }

    /// schema compatibility flag입니다.
    pub const fn is_compatible(&self) -> bool {
        matches!(self.mode, EvaluationMode::XlangObject)
    }

    /// reference tracking 사용 여부입니다.
    pub const fn tracks_references(&self) -> bool {
        matches!(self.mode, EvaluationMode::NativeRust)
    }

    /// canonical fixture의 encode payload 크기를 반환합니다.
    pub fn encoded_payload_sizes(&self) -> Result<[u64; 6], ProbeError> {
        encoded_sizes(self)
    }

    /// canonical six fixture의 typed encode/decode roundtrip을 수행합니다.
    pub fn roundtrip(&self) -> Result<(), ProbeError> {
        typed_roundtrip(self)
    }

    /// canonical fixture 하나를 encode하고 payload bytes를 반환합니다.
    pub fn encode_fixture(&self, fixture_id: &str) -> Result<Vec<u8>, ProbeError> {
        encode_fixture(self, fixture_id)
    }

    /// canonical fixture 하나의 payload를 typed value로 decode하고 equality를 확인합니다.
    pub fn decode_fixture(&self, fixture_id: &str, payload: &[u8]) -> Result<(), ProbeError> {
        self.decode_fixture_with_budget(fixture_id, payload, &ResourceBudget::default())
    }

    /// configured raw-input cap을 먼저 적용한 뒤 canonical typed value를 decode합니다.
    pub fn decode_fixture_with_budget(
        &self,
        fixture_id: &str,
        payload: &[u8],
        budget: &ResourceBudget,
    ) -> Result<(), ProbeError> {
        decode_fixture(self, fixture_id, payload, budget)
    }

    /// canonical equality 검증을 제외한 typed decode만 수행합니다.
    ///
    /// preflight에서는 [`Self::decode_fixture`]로 canonical equality를
    /// 확인하고, 이 메서드는 그 검증 비용이 steady-state timing에 섞이지
    /// 않도록 benchmark loop에서만 사용합니다.
    pub fn decode_fixture_payload(
        &self,
        fixture_id: &str,
        payload: &[u8],
    ) -> Result<(), ProbeError> {
        self.decode_fixture_payload_with_budget(fixture_id, payload, &ResourceBudget::default())
    }

    /// configured raw-input cap을 먼저 적용한 뒤 equality 없는 steady-state decode를 수행합니다.
    pub fn decode_fixture_payload_with_budget(
        &self,
        fixture_id: &str,
        payload: &[u8],
        budget: &ResourceBudget,
    ) -> Result<(), ProbeError> {
        decode_fixture_payload(self, fixture_id, payload, budget)
    }

    /// Fory builder에 적용된 공개 decode guard를 read-back합니다.
    pub fn decode_guard_configuration(&self) -> DecodeGuardConfiguration {
        DecodeGuardConfiguration {
            max_graph_memory_bytes: self.fory.config().max_graph_memory_bytes() as u64,
            max_unbacked_container_items: self.fory.config().max_unbacked_container_items() as u64,
            max_dyn_depth: self.fory.get_max_dyn_depth() as u64,
        }
    }

    fn inner(&self) -> &Fory {
        &self.fory
    }

    fn inner_mut(&mut self) -> &mut Fory {
        &mut self.fory
    }
}

/// Fory native/xlang probe용 `small_nested_dto` child입니다.
#[derive(Debug, Clone, PartialEq, ForyStruct)]
pub struct NestedChild {
    /// child 활성화 여부입니다.
    pub enabled: bool,
    /// child tag 목록입니다.
    pub tags: Vec<String>,
}

/// canonical nested DTO의 typed Fory 표현입니다.
#[derive(Debug, Clone, PartialEq, ForyStruct)]
pub struct SmallNestedDto {
    /// cache entry 식별자입니다.
    pub id: u64,
    /// cache entry 이름입니다.
    pub name: String,
    /// nested child입니다.
    pub child: NestedChild,
}

/// collection fixture의 한 item입니다.
#[derive(Debug, Clone, PartialEq, ForyStruct)]
pub struct CollectionItem {
    /// item 순번입니다.
    pub id: u32,
    /// item 값입니다.
    pub value: String,
}

/// canonical collection fixture입니다.
#[derive(Debug, Clone, PartialEq, ForyStruct)]
pub struct CollectionList {
    /// 순서가 고정된 item 목록입니다.
    pub items: Vec<CollectionItem>,
}

/// canonical Unicode text fixture입니다.
#[derive(Debug, Clone, PartialEq, ForyStruct)]
pub struct UnicodeTextHeavy {
    /// 제목입니다.
    pub title: String,
    /// paragraph 목록입니다.
    pub paragraphs: Vec<String>,
}

/// canonical numeric fixture입니다.
#[derive(Debug, Clone, PartialEq, ForyStruct)]
pub struct NumericHeavy {
    /// signed 값 목록입니다.
    pub signed: Vec<i64>,
    /// unsigned 값 목록입니다.
    pub unsigned: Vec<u64>,
    /// 부동소수점 비율 목록입니다.
    pub ratios: Vec<f64>,
}

/// optional fixture의 nested 값입니다.
#[derive(Debug, Clone, PartialEq, ForyStruct)]
pub struct OptionalValue {
    /// nullable 문자열입니다.
    pub value: Option<String>,
}

/// canonical optional/null-like fixture입니다.
#[derive(Debug, Clone, PartialEq, ForyStruct)]
pub struct OptionalNullLike {
    /// present 값입니다.
    pub present: Option<String>,
    /// absent 값입니다.
    pub absent: Option<u64>,
    /// nullable 값 목록입니다.
    pub mixed: Vec<OptionalValue>,
    /// nullable nested child입니다.
    pub nested: Option<NestedChild>,
}

/// medium cache payload의 한 record입니다.
#[derive(Debug, Clone, PartialEq, ForyStruct)]
pub struct CacheRecord {
    /// record key입니다.
    pub key: String,
    /// record value입니다.
    pub value: String,
    /// record version입니다.
    pub version: u32,
}

/// canonical medium cache payload입니다.
#[derive(Debug, Clone, PartialEq, ForyStruct)]
pub struct MediumCachePayload {
    /// namespace입니다.
    pub namespace: String,
    /// cache key입니다.
    pub cache_key: String,
    /// cache tag 목록입니다.
    pub tags: Vec<String>,
    /// deterministic record 목록입니다.
    pub records: Vec<CacheRecord>,
}

/// Fory reference tracking compile probe용 circular node입니다.
#[derive(Debug, ForyStruct)]
pub struct CircularNode {
    /// node 값입니다.
    pub value: i32,
    /// parent weak link입니다.
    pub parent: RcWeak<RefCell<CircularNode>>,
    /// child strong links입니다.
    pub children: Vec<Rc<RefCell<CircularNode>>>,
}

/// Fory native mode의 고정 numeric registration ID입니다.
pub const NATIVE_SMALL_NESTED_DTO_ID: u32 = 0x1150_0001;
/// Fory native mode의 collection registration ID입니다.
pub const NATIVE_COLLECTION_LIST_ID: u32 = 0x1150_0002;
/// Fory native mode의 Unicode registration ID입니다.
pub const NATIVE_UNICODE_TEXT_HEAVY_ID: u32 = 0x1150_0003;
/// Fory native mode의 numeric registration ID입니다.
pub const NATIVE_NUMERIC_HEAVY_ID: u32 = 0x1150_0004;
/// Fory native mode의 optional registration ID입니다.
pub const NATIVE_OPTIONAL_NULL_LIKE_ID: u32 = 0x1150_0005;
/// Fory native mode의 cache registration ID입니다.
pub const NATIVE_MEDIUM_CACHE_PAYLOAD_ID: u32 = 0x1150_0006;
/// Fory native mode의 nested child registration ID입니다.
pub const NATIVE_NESTED_CHILD_ID: u32 = 0x1150_1001;
/// Fory native mode의 collection item registration ID입니다.
pub const NATIVE_COLLECTION_ITEM_ID: u32 = 0x1150_1002;
/// Fory native mode의 optional item registration ID입니다.
pub const NATIVE_OPTIONAL_VALUE_ID: u32 = 0x1150_1003;
/// Fory native mode의 cache record registration ID입니다.
pub const NATIVE_CACHE_RECORD_ID: u32 = 0x1150_1004;

const XLANG_NAMESPACE: &str = "bluetape.fory.evaluation.xlang.v1";

/// xlang mode가 명시적으로 등록하는 root 및 nested support logical name입니다.
pub const XLANG_SUPPORT_LOGICAL_NAMES: [&str; 10] = [
    "NestedChild",
    "CollectionItem",
    "OptionalValue",
    "CacheRecord",
    "SmallNestedDto",
    "CollectionList",
    "UnicodeTextHeavy",
    "NumericHeavy",
    "OptionalNullLike",
    "MediumCachePayload",
];

/// registry.toml의 canonical root logical name 순서입니다.
pub const XLANG_ROOT_LOGICAL_NAMES: [&str; 6] = [
    "SmallNestedDto",
    "CollectionList",
    "UnicodeTextHeavy",
    "NumericHeavy",
    "OptionalNullLike",
    "MediumCachePayload",
];

fn xlang_name(logical_name: &str) -> String {
    format!("{XLANG_NAMESPACE}.{logical_name}")
}

fn register_native_types(fory: &mut Fory) -> Result<(), ProbeError> {
    fory.register::<NestedChild>(NATIVE_NESTED_CHILD_ID)
        .map_err(|_| ProbeError::Registration)?;
    fory.register::<CollectionItem>(NATIVE_COLLECTION_ITEM_ID)
        .map_err(|_| ProbeError::Registration)?;
    fory.register::<OptionalValue>(NATIVE_OPTIONAL_VALUE_ID)
        .map_err(|_| ProbeError::Registration)?;
    fory.register::<CacheRecord>(NATIVE_CACHE_RECORD_ID)
        .map_err(|_| ProbeError::Registration)?;
    fory.register::<SmallNestedDto>(NATIVE_SMALL_NESTED_DTO_ID)
        .map_err(|_| ProbeError::Registration)?;
    fory.register::<CollectionList>(NATIVE_COLLECTION_LIST_ID)
        .map_err(|_| ProbeError::Registration)?;
    fory.register::<UnicodeTextHeavy>(NATIVE_UNICODE_TEXT_HEAVY_ID)
        .map_err(|_| ProbeError::Registration)?;
    fory.register::<NumericHeavy>(NATIVE_NUMERIC_HEAVY_ID)
        .map_err(|_| ProbeError::Registration)?;
    fory.register::<OptionalNullLike>(NATIVE_OPTIONAL_NULL_LIKE_ID)
        .map_err(|_| ProbeError::Registration)?;
    fory.register::<MediumCachePayload>(NATIVE_MEDIUM_CACHE_PAYLOAD_ID)
        .map_err(|_| ProbeError::Registration)?;
    Ok(())
}

fn register_xlang_types(fory: &mut Fory) -> Result<(), ProbeError> {
    // Nested structural serializers are registered under the same explicit
    // namespace even though they are not canonical root entries in registry.toml.
    // This keeps compatible peers from relying on implicit type loading.
    for (name, register) in XLANG_SUPPORT_LOGICAL_NAMES.iter().zip([
        register_xlang_nested_child as fn(&mut Fory, &str) -> Result<(), ProbeError>,
        register_xlang_collection_item,
        register_xlang_optional_value,
        register_xlang_cache_record,
        register_xlang_small_nested_dto,
        register_xlang_collection_list,
        register_xlang_unicode_text_heavy,
        register_xlang_numeric_heavy,
        register_xlang_optional_null_like,
        register_xlang_medium_cache_payload,
    ]) {
        register(fory, &xlang_name(name))?;
    }
    Ok(())
}

fn register_xlang_nested_child(fory: &mut Fory, name: &str) -> Result<(), ProbeError> {
    fory.register_by_name::<NestedChild>(name)
        .map_err(|_| ProbeError::Registration)
}

fn register_xlang_collection_item(fory: &mut Fory, name: &str) -> Result<(), ProbeError> {
    fory.register_by_name::<CollectionItem>(name)
        .map_err(|_| ProbeError::Registration)
}

fn register_xlang_optional_value(fory: &mut Fory, name: &str) -> Result<(), ProbeError> {
    fory.register_by_name::<OptionalValue>(name)
        .map_err(|_| ProbeError::Registration)
}

fn register_xlang_cache_record(fory: &mut Fory, name: &str) -> Result<(), ProbeError> {
    fory.register_by_name::<CacheRecord>(name)
        .map_err(|_| ProbeError::Registration)
}

fn register_xlang_small_nested_dto(fory: &mut Fory, name: &str) -> Result<(), ProbeError> {
    fory.register_by_name::<SmallNestedDto>(name)
        .map_err(|_| ProbeError::Registration)
}

fn register_xlang_collection_list(fory: &mut Fory, name: &str) -> Result<(), ProbeError> {
    fory.register_by_name::<CollectionList>(name)
        .map_err(|_| ProbeError::Registration)
}

fn register_xlang_unicode_text_heavy(fory: &mut Fory, name: &str) -> Result<(), ProbeError> {
    fory.register_by_name::<UnicodeTextHeavy>(name)
        .map_err(|_| ProbeError::Registration)
}

fn register_xlang_numeric_heavy(fory: &mut Fory, name: &str) -> Result<(), ProbeError> {
    fory.register_by_name::<NumericHeavy>(name)
        .map_err(|_| ProbeError::Registration)
}

fn register_xlang_optional_null_like(fory: &mut Fory, name: &str) -> Result<(), ProbeError> {
    fory.register_by_name::<OptionalNullLike>(name)
        .map_err(|_| ProbeError::Registration)
}

fn register_xlang_medium_cache_payload(fory: &mut Fory, name: &str) -> Result<(), ProbeError> {
    fory.register_by_name::<MediumCachePayload>(name)
        .map_err(|_| ProbeError::Registration)
}

/// Native Rust cache 후보의 Fory instance를 생성합니다.
pub fn native_fory() -> Result<ForyProbe, ProbeError> {
    let mut fory = build_fory(false, false, true);
    register_native_types(&mut fory)?;
    Ok(ForyProbe {
        fory,
        mode: EvaluationMode::NativeRust,
        fixtures: CanonicalFixtures::new(),
    })
}

/// Xlang object 후보의 Fory instance를 생성합니다.
pub fn xlang_fory() -> Result<ForyProbe, ProbeError> {
    let mut fory = build_fory(true, true, false);
    register_xlang_types(&mut fory)?;
    Ok(ForyProbe {
        fory,
        mode: EvaluationMode::XlangObject,
        fixtures: CanonicalFixtures::new(),
    })
}

fn build_fory(xlang: bool, compatible: bool, track_ref: bool) -> Fory {
    let budget = ResourceBudget::default();
    Fory::builder()
        .xlang(xlang)
        .compatible(compatible)
        .track_ref(track_ref)
        .max_graph_memory_bytes(
            usize::try_from(budget.max_decoded_bytes)
                .expect("default decoded budget must fit usize"),
        )
        .max_unbacked_container_items(
            usize::try_from(budget.max_records).expect("default record budget must fit usize"),
        )
        .max_dyn_depth(u32::try_from(budget.max_depth).expect("default depth budget must fit u32"))
        .build()
}

/// canonical fixture six 행을 실제 typed Fory 값으로 만듭니다.
pub fn canonical_values() -> (
    SmallNestedDto,
    CollectionList,
    UnicodeTextHeavy,
    NumericHeavy,
    OptionalNullLike,
    MediumCachePayload,
) {
    (
        SmallNestedDto {
            id: 42,
            name: "cache-entry".to_owned(),
            child: NestedChild {
                enabled: true,
                tags: vec!["cache".to_owned(), "v0.5".to_owned()],
            },
        },
        CollectionList {
            items: (0..16)
                .map(|id| CollectionItem {
                    id,
                    value: format!("item-{id:02}"),
                })
                .collect(),
        },
        UnicodeTextHeavy {
            title: "직렬화 기준선 — cache-first".to_owned(),
            paragraphs: vec![
                "캐시 데이터와 Unicode boundary를 함께 검증합니다: 日本語、中文、emoji 🚀🦀, café."
                    .to_owned();
                12
            ],
        },
        NumericHeavy {
            signed: vec![-1, 0, 1, i32::MIN as i64, i32::MAX as i64, -9_876_543_210],
            unsigned: vec![0, 1, 127, 128, 255, 256, u32::MAX as u64, 9_876_543_210],
            ratios: vec![0.0, 0.5, 1.0, 1.5, 10.25, 1000.125],
        },
        OptionalNullLike {
            present: Some("present-value".to_owned()),
            absent: None,
            mixed: vec![
                OptionalValue {
                    value: Some("first".to_owned()),
                },
                OptionalValue { value: None },
                OptionalValue {
                    value: Some("third".to_owned()),
                },
                OptionalValue { value: None },
            ],
            nested: Some(NestedChild {
                enabled: false,
                tags: Vec::new(),
            }),
        },
        MediumCachePayload {
            namespace: "postcard-v1".to_owned(),
            cache_key: "account:42:profile".to_owned(),
            tags: vec![
                "cache".to_owned(),
                "internal".to_owned(),
                "0.5.0".to_owned(),
            ],
            records: (0..128)
                .map(|index| CacheRecord {
                    key: format!("field-{index:03}"),
                    value: format!("value-{index:03}-deterministic-payload"),
                    version: 1,
                })
                .collect(),
        },
    )
}

fn canonical_payloads(
    values: &(
        SmallNestedDto,
        CollectionList,
        UnicodeTextHeavy,
        NumericHeavy,
        OptionalNullLike,
        MediumCachePayload,
    ),
) -> [String; 6] {
    let (small, collection, unicode, numeric, optional, cache) = values;
    let collection_items = collection
        .items
        .iter()
        .map(|item| format!("{}:{}", item.id, item.value))
        .collect::<Vec<_>>()
        .join("|");
    let signed = numeric
        .signed
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("|");
    let unsigned = numeric
        .unsigned
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("|");
    let ratios = numeric
        .ratios
        .iter()
        .map(|ratio| {
            if ratio.fract() == 0.0 {
                format!("{ratio:.1}")
            } else {
                ratio.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("|");
    let mixed = optional
        .mixed
        .iter()
        .map(|item| item.value.as_deref().unwrap_or("null"))
        .collect::<Vec<_>>()
        .join("|");
    let tags = cache.tags.join("|");
    [
        format!(
            "id={};name={};child.enabled={};child.tags={}",
            small.id,
            small.name,
            small.child.enabled,
            small.child.tags.join("|")
        ),
        format!("items={collection_items}"),
        format!(
            "title={};paragraph={};paragraph_count={}",
            unicode.title,
            unicode
                .paragraphs
                .first()
                .map(String::as_str)
                .unwrap_or_default(),
            unicode.paragraphs.len()
        ),
        format!("signed={signed};unsigned={unsigned};ratios={ratios}"),
        format!(
            "present={};absent={};mixed={mixed};nested.enabled={};nested.tags={}",
            optional.present.as_deref().unwrap_or("null"),
            optional
                .absent
                .map_or_else(|| "null".to_owned(), |value| value.to_string()),
            optional
                .nested
                .as_ref()
                .map(|nested| nested.enabled)
                .unwrap_or(false),
            optional
                .nested
                .as_ref()
                .map(|nested| nested.tags.join("|"))
                .unwrap_or_default()
        ),
        format!(
            "namespace={};cache_key={};tags={};record_count={};record_key_template=field-{{index:03}};record_value_template=value-{{index:03}}-deterministic-payload;record_version={}",
            cache.namespace,
            cache.cache_key,
            tags,
            cache.records.len(),
            cache
                .records
                .first()
                .map(|record| record.version)
                .unwrap_or_default()
        ),
    ]
}

/// 모든 canonical fixture 값이 source catalog의 six ID와 대응하는지 확인합니다.
pub fn validate_canonical_shape(catalog: &FixtureCatalog) -> Result<(), EvaluationError> {
    let expected = [
        "small_nested_dto",
        "collection_list",
        "unicode_text_heavy",
        "numeric_heavy",
        "optional_null_like",
        "medium_cache_payload",
    ];
    if catalog
        .fixtures()
        .iter()
        .map(|fixture| fixture.id.as_str())
        .eq(expected)
    {
        let values = canonical_values();
        let (_, collection, unicode, _, optional, cache) = &values;
        if collection
            .items
            .iter()
            .enumerate()
            .any(|(index, item)| item.id as usize != index || item.value != format!("item-{index:02}"))
            || unicode.paragraphs.iter().any(|paragraph| {
                paragraph != "캐시 데이터와 Unicode boundary를 함께 검증합니다: 日本語、中文、emoji 🚀🦀, café."
            })
            || cache.records.iter().enumerate().any(|(index, record)| {
                record.key != format!("field-{index:03}")
                    || record.value != format!("value-{index:03}-deterministic-payload")
                    || record.version != 1
            })
            || optional.mixed.len() != 4
        {
            return Err(EvaluationError::InvalidFixtureField);
        }
        let payloads = canonical_payloads(&values);
        for (fixture, expected_payload) in catalog.fixtures().iter().zip(payloads) {
            if fixture.canonical_payload != expected_payload {
                return Err(EvaluationError::InvalidFixtureField);
            }
        }
        Ok(())
    } else {
        Err(EvaluationError::UnknownFixture)
    }
}

/// Native mode에서 six typed fixture를 encode/decode합니다.
pub fn native_roundtrip() -> Result<(), ProbeError> {
    let probe = native_fory()?;
    typed_roundtrip(&probe)
}

/// Xlang mode에서 six typed fixture를 encode/decode합니다.
pub fn xlang_roundtrip() -> Result<(), ProbeError> {
    let probe = xlang_fory()?;
    typed_roundtrip(&probe)
}

fn typed_roundtrip(probe: &ForyProbe) -> Result<(), ProbeError> {
    for fixture_id in [
        "small_nested_dto",
        "collection_list",
        "unicode_text_heavy",
        "numeric_heavy",
        "optional_null_like",
        "medium_cache_payload",
    ] {
        let payload = encode_fixture(probe, fixture_id)?;
        decode_fixture(probe, fixture_id, &payload, &ResourceBudget::default())?;
    }
    Ok(())
}

fn encode_fixture(probe: &ForyProbe, fixture_id: &str) -> Result<Vec<u8>, ProbeError> {
    let fory = probe.inner();
    match fixture_id {
        "small_nested_dto" => fory
            .serialize(&probe.fixtures.small)
            .map_err(|_| ProbeError::Serialization),
        "collection_list" => fory
            .serialize(&probe.fixtures.collection)
            .map_err(|_| ProbeError::Serialization),
        "unicode_text_heavy" => fory
            .serialize(&probe.fixtures.unicode)
            .map_err(|_| ProbeError::Serialization),
        "numeric_heavy" => fory
            .serialize(&probe.fixtures.numeric)
            .map_err(|_| ProbeError::Serialization),
        "optional_null_like" => fory
            .serialize(&probe.fixtures.optional)
            .map_err(|_| ProbeError::Serialization),
        "medium_cache_payload" => fory
            .serialize(&probe.fixtures.cache)
            .map_err(|_| ProbeError::Serialization),
        _ => Err(ProbeError::Serialization),
    }
}

fn decode_fixture(
    probe: &ForyProbe,
    fixture_id: &str,
    payload: &[u8],
    budget: &ResourceBudget,
) -> Result<(), ProbeError> {
    ensure_decode_input(payload, budget)?;
    let fory = probe.inner();
    let matches = match fixture_id {
        "small_nested_dto" => fory
            .deserialize::<SmallNestedDto>(payload)
            .map(|value| value == probe.fixtures.small),
        "collection_list" => fory
            .deserialize::<CollectionList>(payload)
            .map(|value| value == probe.fixtures.collection),
        "unicode_text_heavy" => fory
            .deserialize::<UnicodeTextHeavy>(payload)
            .map(|value| value == probe.fixtures.unicode),
        "numeric_heavy" => fory
            .deserialize::<NumericHeavy>(payload)
            .map(|value| value == probe.fixtures.numeric),
        "optional_null_like" => fory
            .deserialize::<OptionalNullLike>(payload)
            .map(|value| value == probe.fixtures.optional),
        "medium_cache_payload" => fory
            .deserialize::<MediumCachePayload>(payload)
            .map(|value| value == probe.fixtures.cache),
        _ => return Err(ProbeError::Deserialization),
    }
    .map_err(|_| ProbeError::Deserialization)?;
    if matches {
        Ok(())
    } else {
        Err(ProbeError::Deserialization)
    }
}

fn decode_fixture_payload(
    probe: &ForyProbe,
    fixture_id: &str,
    payload: &[u8],
    budget: &ResourceBudget,
) -> Result<(), ProbeError> {
    ensure_decode_input(payload, budget)?;
    let fory = probe.inner();
    match fixture_id {
        "small_nested_dto" => fory.deserialize::<SmallNestedDto>(payload).map(|value| {
            black_box(value);
        }),
        "collection_list" => fory.deserialize::<CollectionList>(payload).map(|value| {
            black_box(value);
        }),
        "unicode_text_heavy" => fory.deserialize::<UnicodeTextHeavy>(payload).map(|value| {
            black_box(value);
        }),
        "numeric_heavy" => fory.deserialize::<NumericHeavy>(payload).map(|value| {
            black_box(value);
        }),
        "optional_null_like" => fory.deserialize::<OptionalNullLike>(payload).map(|value| {
            black_box(value);
        }),
        "medium_cache_payload" => fory
            .deserialize::<MediumCachePayload>(payload)
            .map(|value| {
                black_box(value);
            }),
        _ => return Err(ProbeError::Deserialization),
    }
    .map_err(|_| ProbeError::Deserialization)
}

fn ensure_decode_input(payload: &[u8], budget: &ResourceBudget) -> Result<(), ProbeError> {
    let actual = payload.len() as u64;
    if actual > budget.max_input_bytes {
        return Err(ProbeError::InputBytesExceeded {
            actual,
            max: budget.max_input_bytes,
        });
    }
    Ok(())
}

fn encoded_sizes(probe: &ForyProbe) -> Result<[u64; 6], ProbeError> {
    [
        "small_nested_dto",
        "collection_list",
        "unicode_text_heavy",
        "numeric_heavy",
        "optional_null_like",
        "medium_cache_payload",
    ]
    .into_iter()
    .map(|fixture_id| Ok(encode_fixture(probe, fixture_id)?.len() as u64))
    .collect::<Result<Vec<_>, ProbeError>>()?
    .try_into()
    .map_err(|_| ProbeError::Serialization)
}

/// native 또는 xlang typed fixture의 encode payload 크기만 반환합니다.
///
/// 내부 `fory::Fory` 객체는 반환하지 않으므로 호출자가 registration이나
/// decode 경계를 우회할 수 없습니다.
pub fn encoded_payload_sizes(mode: EvaluationMode) -> Result<[u64; 6], ProbeError> {
    let probe = match mode {
        EvaluationMode::NativeRust => native_fory()?,
        EvaluationMode::XlangObject => xlang_fory()?,
        EvaluationMode::ForyIdl => return Err(ProbeError::Registration),
    };
    probe.encoded_payload_sizes()
}

/// 첫 root operation 뒤 registration freeze가 실제 API에서 enforced 되는지 확인합니다.
pub fn registration_freeze_probe() -> Result<(), ProbeError> {
    let mut probe = native_fory()?;
    let fory = probe.inner_mut();
    let value = SmallNestedDto {
        id: 1,
        name: "freeze".to_owned(),
        child: NestedChild {
            enabled: true,
            tags: Vec::new(),
        },
    };
    let bytes = fory
        .serialize(&value)
        .map_err(|_| ProbeError::Serialization)?;
    let _: SmallNestedDto = fory
        .deserialize(&bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    match fory.register::<CircularNode>(0x1150_2001) {
        Ok(()) => Ok(()),
        Err(fory::Error::NotAllowed(_)) => Err(ProbeError::RegistrationFrozen),
        Err(_) => Err(ProbeError::Registration),
    }
}

fn is_circular_api_unsupported(error: &fory::Error) -> bool {
    matches!(
        error,
        fory::Error::Unsupported(_) | fory::Error::NotAllowed(_) | fory::Error::InvalidRef(_)
    )
}

/// Native reference tracking의 shared/circular compile/API probe입니다.
pub fn circular_reference_probe() -> Result<ProbeStatus, ProbeError> {
    let mut probe = native_fory()?;
    let fory = probe.inner_mut();
    match fory.register::<CircularNode>(0x1150_2001) {
        Ok(()) => {}
        Err(error) if is_circular_api_unsupported(&error) => {
            return Ok(ProbeStatus::BlockedApiUnsupported);
        }
        Err(_) => return Err(ProbeError::Registration),
    }
    let root = Rc::new(RefCell::new(CircularNode {
        value: 1,
        parent: RcWeak::new(),
        children: Vec::new(),
    }));
    let child = Rc::new(RefCell::new(CircularNode {
        value: 2,
        parent: RcWeak::from(&root),
        children: Vec::new(),
    }));
    root.borrow_mut().children.push(child);
    let bytes = match fory.serialize(&root) {
        Ok(bytes) => bytes,
        Err(error) if is_circular_api_unsupported(&error) => {
            return Ok(ProbeStatus::BlockedApiUnsupported);
        }
        Err(_) => return Err(ProbeError::Serialization),
    };
    let decoded: Rc<RefCell<CircularNode>> = match fory.deserialize(&bytes) {
        Ok(decoded) => decoded,
        Err(error) if is_circular_api_unsupported(&error) => {
            return Ok(ProbeStatus::BlockedApiUnsupported);
        }
        Err(_) => return Err(ProbeError::Deserialization),
    };
    let parent = decoded
        .borrow()
        .children
        .first()
        .and_then(|node| node.borrow().parent.upgrade())
        .ok_or(ProbeError::Deserialization)?;
    if Rc::ptr_eq(&decoded, &parent) {
        Ok(ProbeStatus::Pass)
    } else {
        Ok(ProbeStatus::BlockedApiUnsupported)
    }
}

/// Fory 1.7.8의 public API가 전체 decoded-byte/reference-count cap을 제공하지 않음을
/// 명시적으로 기록합니다.
pub const fn decode_budget_status() -> ProbeStatus {
    ProbeStatus::BlockedDecodeBudgetUnenforced
}

/// mode 계약과 실제 probe 결과를 한 번에 확인합니다.
pub fn probe_status(mode: EvaluationMode) -> ProbeStatus {
    match mode {
        EvaluationMode::NativeRust => match native_roundtrip() {
            Ok(()) => ProbeStatus::Pass,
            Err(_) => ProbeStatus::Failed,
        },
        EvaluationMode::XlangObject => match xlang_roundtrip() {
            Ok(()) => ProbeStatus::Pass,
            Err(_) => ProbeStatus::Failed,
        },
        EvaluationMode::ForyIdl => ProbeStatus::Deferred,
    }
}
