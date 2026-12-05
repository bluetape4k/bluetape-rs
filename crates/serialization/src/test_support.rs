//! `serde` 기반 serialization 계약을 검증하는 선택적 test-support helper입니다.
//!
//! 이 모듈은 [`test-support`](https://docs.rs/bluetape-rs-serialization) feature를
//! 켠 테스트에서만 공개됩니다. production cache, eviction, migration, 또는
//! 특정 test framework를 소유하지 않고, caller가 만든
//! [`SerializedPayload`] 경계만 검증합니다.
//!
//! `SerializedPayload::new`가 거부하는 bytes/metadata 불일치는
//! [`assert_error_kind`]로 검증하고, 빈 bytes는 adapter가 허용하는 타입인지에
//! 따라 성공 또는 `MalformedInput`이 될 수 있습니다. metadata mismatch와
//! malformed payload는 caller의 cache-miss 정책을 대체하지 않습니다.

use crate::{
    Deserializer, SerializationError, SerializationErrorKind, SerializationOperation,
    SerializedPayload, Serializer,
};
use serde::{Serialize, de::DeserializeOwned};

/// 값이 serialize/decode 후 동일하게 복원되는지 검증하고 payload를 반환합니다.
///
/// 이 assertion은 `T`를 payload bytes에서 동적으로 선택하지 않습니다. 호출자가
/// 제공한 serializer/deserializer의 compile-time target과 `PartialEq` 계약을
/// 그대로 사용합니다. 실패 시 [`SerializationError`]의 payload-free 진단만
/// panic 메시지에 포함합니다.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "postcard")]
/// # fn main() -> Result<(), bluetape_rs_serialization::SerializationError> {
/// use bluetape_rs_serialization::{PostcardSerializer, test_support::assert_round_trip};
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Debug, PartialEq, Serialize, Deserialize)]
/// struct CacheValue {
///     key: String,
/// }
///
/// let serializer = PostcardSerializer::<CacheValue>::new_default()?;
/// let value = CacheValue { key: "cache-key".to_owned() };
/// let payload = assert_round_trip(&serializer, &value);
/// assert_eq!(payload.metadata().payload_size(), payload.bytes().len());
/// # Ok(())
/// # }
/// ```
#[track_caller]
pub fn assert_round_trip<T, S>(serializer: &S, value: &T) -> SerializedPayload
where
    T: Serialize + DeserializeOwned + PartialEq,
    S: Serializer<T> + Deserializer<T>,
{
    let payload = serializer
        .serialize(value)
        .unwrap_or_else(|error| panic!("serialization failed: {:?}", error.kind()));
    let decoded = serializer
        .deserialize(&payload)
        .unwrap_or_else(|error| panic!("deserialization failed: {:?}", error.kind()));
    assert!(decoded.eq(value), "serialized value did not round-trip");
    payload
}

/// `Result`가 기대한 [`SerializationErrorKind`]를 반환하는지 검증합니다.
///
/// 이 helper는 `SerializedPayload::new`의 invalid metadata, encode 실패,
/// deserialize 실패처럼 모든 serialization 방향에서 재사용할 수 있습니다.
/// 성공 결과는 테스트 계약 위반이므로 panic합니다.
///
/// # Examples
///
/// ```
/// use bluetape_rs_serialization::{
///     SerializationError, SerializationErrorKind, test_support::assert_error_kind,
/// };
///
/// let error = assert_error_kind::<()>(
///     Err(SerializationError::invalid_config("format", "test")),
///     SerializationErrorKind::InvalidConfig,
/// );
/// assert_eq!(error.kind(), SerializationErrorKind::InvalidConfig);
/// ```
#[track_caller]
pub fn assert_error_kind<T>(
    result: Result<T, SerializationError>,
    expected_kind: SerializationErrorKind,
) -> SerializationError {
    let error = match result {
        Ok(_) => panic!("expected serialization error kind {expected_kind:?}, got success"),
        Err(error) => error,
    };
    assert_eq!(
        error.kind(),
        expected_kind,
        "unexpected serialization error kind"
    );
    error
}

/// payload를 decode할 때 기대한 오류 종류와 deserialize 방향을 검증합니다.
///
/// Metadata mismatch, version mismatch, target type mismatch처럼 adapter가
/// 반환하는 구체적 실패 종류를 지정합니다. 원시 bytes를 오류 메시지에
/// 출력하지 않는 것은 adapter의 [`SerializationError`] 계약이 담당합니다.
#[track_caller]
pub fn assert_deserialize_error<T, D>(
    deserializer: &D,
    payload: &SerializedPayload,
    expected_kind: SerializationErrorKind,
) -> SerializationError
where
    T: DeserializeOwned,
    D: Deserializer<T>,
{
    let error = assert_error_kind(deserializer.deserialize(payload), expected_kind);
    assert_eq!(
        error.operation(),
        Some(SerializationOperation::Deserialize),
        "expected a deserialize error"
    );
    error
}

/// payload가 malformed input으로 거부되는지 검증합니다.
///
/// 잘린 bytes, 잘못된 varint/UTF-8/enum, trailing bytes, 또는 compile-time
/// target과 맞지 않는 payload를 검증할 때 사용합니다. Empty bytes의 의미는
/// target adapter가 결정하므로 unit-like 값에는 성공하고 ordinary 값에는
/// `MalformedInput`이 될 수 있습니다.
#[track_caller]
pub fn assert_malformed<T, D>(deserializer: &D, payload: &SerializedPayload) -> SerializationError
where
    T: DeserializeOwned,
    D: Deserializer<T>,
{
    assert_deserialize_error(
        deserializer,
        payload,
        SerializationErrorKind::MalformedInput,
    )
}

/// bytes와 metadata가 내부 cache payload 경계를 함께 만족하는지 검증합니다.
///
/// `SerializedPayload`는 production cache envelope나 eviction policy가 아닙니다.
/// 이 helper는 bytes 길이와 metadata의 `payload_size`가 일치하고, caller가
/// 제공한 양수 `max_payload_size`를 넘지 않는지만 검사합니다. Empty payload는
/// 허용되며, 허용 여부 자체는 adapter의 타입별 decode 계약으로 검증해야 합니다.
#[track_caller]
pub fn assert_cache_payload_boundary(payload: &SerializedPayload, max_payload_size: usize) {
    assert!(max_payload_size > 0, "cache payload limit must be positive");
    assert_eq!(
        payload.metadata().payload_size(),
        payload.bytes().len(),
        "cache payload metadata size must match bytes"
    );
    assert!(
        payload.bytes().len() <= max_payload_size,
        "cache payload exceeds configured size limit"
    );
}
