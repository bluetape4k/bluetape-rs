//! Postcard 기반의 feature-gated binary serialization adapter입니다.
//!
//! `postcard` feature를 켜면 [`PostcardSerializer`]를 사용할 수 있습니다.
//! 이 adapter는 `postcard` format과 adapter ID, envelope version `1`을
//! 사용하며, caller가 지정한 Rust 타입 `T`를 compile-time에 고정합니다.
//! Postcard wire payload는 self-describing하지 않으므로 타입 스키마가
//! 바뀌면 caller가 cache namespace를 바꾸거나 명시적인 migration을
//! 수행해야 합니다.
//!
//! # Feature
//!
//! 직접 crate를 사용할 때는 `postcard` feature를, root facade를 사용할 때는
//! `bluetape-rs`의 `serialization-postcard` feature를 활성화합니다.
//!
//! # Examples
//!
//! ```
//! # fn main() -> Result<(), bluetape_rs_serialization::SerializationError> {
//! use bluetape_rs_serialization::{PostcardSerializer, Serializer};
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Debug, PartialEq, Serialize, Deserialize)]
//! struct Account {
//!     id: String,
//! }
//!
//! let serializer = PostcardSerializer::<Account>::new_default()?;
//! let value = Account { id: "acct-111".to_owned() };
//! let payload = serializer.serialize(&value)?;
//! assert_eq!(payload.metadata().adapter_id().as_str(), "postcard");
//! # Ok(())
//! # }
//! ```
//!
//! Serializer가 내보내는 envelope metadata version `1`은 Postcard
//! wire-version marker와 다릅니다. `postcard-v1` cache namespace는 이 schema
//! contract와 이후 schema를 격리하기 위한 caller-owned 권장값입니다.
//! Mixed-version reader는 별도 namespace 또는 명시적으로 설계한 migration
//! adapter를 사용해야 합니다. 이 adapter는 automatic fallback,
//! cross-language compatibility, migration을 수행하지 않습니다.
//!
//! 설정된 16 MiB 제한은 최종 serialized byte vector에 적용되며
//! `postcard::to_allocvec`가 반환한 뒤 검사합니다. 이는 intermediate
//! allocation, custom `Serialize`의 CPU/메모리 사용, decoded object
//! allocation, nesting depth를 제한하는 hard bound가 아닙니다. Untrusted
//! input은 `TrustedInternal` 경계 밖에 두고, caller-supplied Rust target에는
//! `StaticallyTyped`와 별도 outer resource policy를 사용해야 합니다.
//!
//! Decode는 Postcard를 호출하기 전에 format, content type, envelope version,
//! trust profile, adapter ID, payload size를 검증합니다. Trailing bytes도
//! 거부합니다. Metadata mismatch, malformed payload, trailing byte는
//! payload-free diagnostic이므로 cache owner는 cache miss로 처리해 entry를
//! evict하거나 rebuild하고 caller의 운영 정책에 따라 alert해야 합니다.
//!
//! ```rust,compile_fail
//! use bluetape_rs_serialization::{Deserializer, PostcardSerializer};
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Serialize, Deserialize)]
//! struct A;
//! #[derive(Serialize, Deserialize)]
//! struct B;
//!
//! fn require_b<D: Deserializer<B>>(_: &D) {}
//!
//! let serializer = PostcardSerializer::<A>::new_default().unwrap();
//! require_b(&serializer);
//! ```

use crate::{
    AdapterId, Deserializer, PayloadMetadataPolicy, SerializationConfig, SerializationError,
    SerializationFormat, SerializationOperation, SerializationTrustProfile, SerializedPayload,
    Serializer,
};
use serde::{Serialize, de::DeserializeOwned};
use std::{error::Error, fmt, marker::PhantomData};

const FORMAT_ID: &str = "postcard";
const ADAPTER_ID: &str = "postcard";
const ENVELOPE_VERSION: u16 = 1;

/// Cache-safe binary payload를 위한 typed Postcard serializer/deserializer입니다.
///
/// Type parameter는 [`PhantomData`]로 보존되며 payload bytes에서 선택되지
/// 않습니다. Construction에는 `T: Serialize` 또는 `T: DeserializeOwned`
/// bound가 필요하지 않고, 각 trait 구현에만 해당 방향의 bound가 적용됩니다.
#[derive(Debug, Clone)]
pub struct PostcardSerializer<T> {
    config: SerializationConfig,
    metadata_policy: PayloadMetadataPolicy,
    marker: PhantomData<fn() -> T>,
}

impl<T> PostcardSerializer<T> {
    /// Canonical Postcard adapter configuration을 생성합니다.
    ///
    /// 기본 format과 adapter ID는 모두 `postcard`, content type은
    /// `application/octet-stream`, envelope version은 `1`, trust profile은
    /// [`SerializationTrustProfile::StaticallyTyped`], result-size limit은
    /// 16 MiB입니다.
    ///
    /// # Errors
    ///
    /// Canonical metadata 값을 만들 수 없으면 [`SerializationError`]를
    /// 반환합니다. 내장 값은 검증된 상수입니다.
    pub fn new_default() -> Result<Self, SerializationError> {
        Self::new(SerializationConfig::new(
            canonical_format(),
            canonical_adapter_id(),
        )?)
    }

    /// 명시적인 serialization config에서 Postcard adapter를 생성합니다.
    ///
    /// Format, adapter ID, envelope version은 canonical `postcard`, `postcard`,
    /// `1`이어야 합니다. 다음 trust profile만
    /// [`SerializationTrustProfile::TrustedInternal`] 및
    /// [`SerializationTrustProfile::StaticallyTyped`] 이 typed adapter와
    /// 호환됩니다.
    ///
    /// # Errors
    ///
    /// 지원하지 않는 format, adapter ID, version, trust profile이면
    /// [`SerializationError::InvalidConfig`]를 반환합니다.
    pub fn new(config: SerializationConfig) -> Result<Self, SerializationError> {
        if config.format().as_str() != FORMAT_ID {
            return Err(SerializationError::invalid_config(
                "format",
                "postcard adapter requires format postcard",
            ));
        }
        if config.adapter_id().as_str() != ADAPTER_ID {
            return Err(SerializationError::invalid_config(
                "adapter_id",
                "postcard adapter requires adapter id postcard",
            ));
        }
        if config.version().get() != ENVELOPE_VERSION {
            return Err(SerializationError::invalid_config(
                "version",
                "postcard adapter supports envelope version 1",
            ));
        }
        if !matches!(
            config.trust_profile(),
            SerializationTrustProfile::TrustedInternal | SerializationTrustProfile::StaticallyTyped
        ) {
            return Err(SerializationError::invalid_config(
                "trust_profile",
                "postcard adapter requires trusted_internal or statically_typed",
            ));
        }
        let metadata_policy = config.metadata_policy();
        Ok(Self {
            config,
            metadata_policy,
            marker: PhantomData,
        })
    }

    /// Payload metadata에 사용하는 immutable configuration을 반환합니다.
    #[must_use]
    pub fn config(&self) -> &SerializationConfig {
        &self.config
    }
}

impl<T> Serializer<T> for PostcardSerializer<T>
where
    T: Serialize,
{
    fn serialize(&self, value: &T) -> Result<SerializedPayload, SerializationError> {
        let bytes = postcard::to_allocvec(value).map_err(|_| {
            SerializationError::redacted_adapter_failure(
                self.config.adapter_id().clone(),
                SerializationOperation::Serialize,
                PostcardAdapterFailure,
            )
        })?;
        let metadata = self.config.metadata_for_size(bytes.len())?;
        SerializedPayload::new(bytes, metadata)
    }
}

impl<T> Deserializer<T> for PostcardSerializer<T>
where
    T: DeserializeOwned,
{
    fn deserialize(&self, payload: &SerializedPayload) -> Result<T, SerializationError> {
        self.metadata_policy.validate(payload.metadata())?;
        let (value, remainder) = postcard::take_from_bytes::<T>(payload.bytes()).map_err(|_| {
            SerializationError::malformed_input(
                SerializationOperation::Deserialize,
                self.config.adapter_id().clone(),
                "postcard payload is malformed",
            )
        })?;
        if !remainder.is_empty() {
            return Err(SerializationError::malformed_input(
                SerializationOperation::Deserialize,
                self.config.adapter_id().clone(),
                "postcard payload contains trailing bytes",
            ));
        }
        Ok(value)
    }

    fn expected_metadata(&self) -> PayloadMetadataPolicy {
        self.metadata_policy.clone()
    }
}

fn canonical_format() -> SerializationFormat {
    SerializationFormat::new(FORMAT_ID).expect("canonical postcard format must be valid")
}

fn canonical_adapter_id() -> AdapterId {
    AdapterId::new(ADAPTER_ID).expect("canonical postcard adapter id must be valid")
}

#[derive(Debug)]
struct PostcardAdapterFailure;

impl fmt::Display for PostcardAdapterFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("postcard adapter failure")
    }
}

impl Error for PostcardAdapterFailure {}
