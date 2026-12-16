//! Fory 1.7.8 API compile probe와 typed roundtrip 경계입니다.
//!
//! 이 모듈은 production serializer가 아니라 평가 전용 fixture를 실제 Fory
//! API에 연결하는 얇은 probe입니다. 등록은 첫 encode/decode 전에 끝내고,
//! Fory가 입증하지 못하는 decoded-byte/reference-count budget은 성공으로
//! 바꾸지 않고 `BLOCKED_DECODE_BUDGET_UNENFORCED`로 유지합니다.

use crate::{EvaluationError, EvaluationMode, FixtureCatalog};
use fory::{Fory, ForyStruct, RcWeak};
use std::cell::RefCell;
use std::fmt::{Display, Formatter};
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
    /// decode 전에 전체 decoded-byte/reference budget을 입증할 수 없습니다.
    BlockedDecodeBudgetUnenforced,
}

impl Display for ProbeStatus {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Pass => "PASS",
            Self::Failed => "FAILED",
            Self::BlockedApiUnsupported => "BLOCKED_API_UNSUPPORTED",
            Self::BlockedDecodeBudgetUnenforced => "BLOCKED_DECODE_BUDGET_UNENFORCED",
        })
    }
}

/// 승인된 decode budget 판정 문자열입니다.
pub const BLOCKED_DECODE_BUDGET_UNENFORCED: &str = "BLOCKED_DECODE_BUDGET_UNENFORCED";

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
pub fn native_fory() -> Result<Fory, ProbeError> {
    let mut fory = Fory::builder()
        .xlang(false)
        .compatible(false)
        .track_ref(true)
        .build();
    register_native_types(&mut fory)?;
    Ok(fory)
}

/// Xlang object 후보의 Fory instance를 생성합니다.
pub fn xlang_fory() -> Result<Fory, ProbeError> {
    let mut fory = Fory::builder()
        .xlang(true)
        .compatible(true)
        .track_ref(false)
        .build();
    register_xlang_types(&mut fory)?;
    Ok(fory)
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
        Ok(())
    } else {
        Err(EvaluationError::UnknownFixture)
    }
}

/// Native mode에서 six typed fixture를 encode/decode합니다.
pub fn native_roundtrip() -> Result<(), ProbeError> {
    let fory = native_fory()?;
    let (small, collection, unicode, numeric, optional, cache) = canonical_values();
    let small_bytes = fory
        .serialize(&small)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: SmallNestedDto = fory
        .deserialize(&small_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != small {
        return Err(ProbeError::Deserialization);
    }
    let collection_bytes = fory
        .serialize(&collection)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: CollectionList = fory
        .deserialize(&collection_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != collection {
        return Err(ProbeError::Deserialization);
    }
    let unicode_bytes = fory
        .serialize(&unicode)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: UnicodeTextHeavy = fory
        .deserialize(&unicode_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != unicode {
        return Err(ProbeError::Deserialization);
    }
    let numeric_bytes = fory
        .serialize(&numeric)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: NumericHeavy = fory
        .deserialize(&numeric_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != numeric {
        return Err(ProbeError::Deserialization);
    }
    let optional_bytes = fory
        .serialize(&optional)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: OptionalNullLike = fory
        .deserialize(&optional_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != optional {
        return Err(ProbeError::Deserialization);
    }
    let cache_bytes = fory
        .serialize(&cache)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: MediumCachePayload = fory
        .deserialize(&cache_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != cache {
        return Err(ProbeError::Deserialization);
    }
    Ok(())
}

/// Xlang mode에서 six typed fixture를 encode/decode합니다.
pub fn xlang_roundtrip() -> Result<(), ProbeError> {
    let fory = xlang_fory()?;
    let (small, collection, unicode, numeric, optional, cache) = canonical_values();
    let small_bytes = fory
        .serialize(&small)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: SmallNestedDto = fory
        .deserialize(&small_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != small {
        return Err(ProbeError::Deserialization);
    }
    let collection_bytes = fory
        .serialize(&collection)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: CollectionList = fory
        .deserialize(&collection_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != collection {
        return Err(ProbeError::Deserialization);
    }
    let unicode_bytes = fory
        .serialize(&unicode)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: UnicodeTextHeavy = fory
        .deserialize(&unicode_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != unicode {
        return Err(ProbeError::Deserialization);
    }
    let numeric_bytes = fory
        .serialize(&numeric)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: NumericHeavy = fory
        .deserialize(&numeric_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != numeric {
        return Err(ProbeError::Deserialization);
    }
    let optional_bytes = fory
        .serialize(&optional)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: OptionalNullLike = fory
        .deserialize(&optional_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != optional {
        return Err(ProbeError::Deserialization);
    }
    let cache_bytes = fory
        .serialize(&cache)
        .map_err(|_| ProbeError::Serialization)?;
    let decoded: MediumCachePayload = fory
        .deserialize(&cache_bytes)
        .map_err(|_| ProbeError::Deserialization)?;
    if decoded != cache {
        return Err(ProbeError::Deserialization);
    }
    Ok(())
}

/// 첫 root operation 뒤 registration freeze가 실제 API에서 enforced 되는지 확인합니다.
pub fn registration_freeze_probe() -> Result<(), ProbeError> {
    let mut fory = native_fory()?;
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
    let mut fory = native_fory()?;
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
        EvaluationMode::ForyIdl => ProbeStatus::BlockedApiUnsupported,
    }
}
