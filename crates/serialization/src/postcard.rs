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
//! The serializer emits an envelope metadata version `1`; that version is not
//! the same as a Postcard wire-version marker. The `postcard-v1` cache namespace
//! is a caller-owned recommendation for isolating this schema contract from
//! future schemas. Mixed-version readers must use a separate namespace or an
//! explicitly designed migration adapter. This adapter does not perform
//! automatic fallback, cross-language compatibility, or migration.
//!
//! The configured 16 MiB limit applies to the final serialized byte vector and
//! is checked after `postcard::to_allocvec` returns. It is not a hard bound on
//! intermediate allocation, custom `Serialize` CPU or memory use, decoded
//! object allocation, or nesting depth. Untrusted input must remain outside
//! the `TrustedInternal` boundary; use `StaticallyTyped` for caller-supplied
//! Rust targets and retain an explicit outer resource policy.
//!
//! Decode validates format, content type, envelope version, trust profile,
//! adapter ID, and payload size before invoking Postcard. It also rejects
//! trailing bytes. A metadata mismatch, malformed payload, or trailing byte is
//! a payload-free diagnostic and should be treated by the cache owner as a
//! cache miss: evict or rebuild the entry and alert according to the caller's
//! operational policy.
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

/// A typed Postcard serializer/deserializer for cache-safe binary payloads.
///
/// The type parameter is carried by [`PhantomData`] and is never selected from
/// payload bytes. Construction does not require `T: Serialize` or
/// `T: DeserializeOwned`; those bounds apply only to the corresponding trait
/// implementation.
#[derive(Debug, Clone)]
pub struct PostcardSerializer<T> {
    config: SerializationConfig,
    marker: PhantomData<fn() -> T>,
}

impl<T> PostcardSerializer<T> {
    /// Creates the canonical Postcard adapter configuration.
    ///
    /// The default format and adapter ID are both `postcard`, the content type
    /// is `application/octet-stream`, the envelope version is `1`, the trust
    /// profile is [`SerializationTrustProfile::StaticallyTyped`], and the
    /// result-size limit is 16 MiB.
    ///
    /// # Errors
    ///
    /// Returns [`SerializationError`] if the canonical metadata values cannot
    /// be constructed. The built-in values are validated constants.
    pub fn new_default() -> Result<Self, SerializationError> {
        Self::new(SerializationConfig::new(
            canonical_format(),
            canonical_adapter_id(),
        )?)
    }

    /// Creates a Postcard adapter from an explicit serialization config.
    ///
    /// The format, adapter ID, and envelope version must be the canonical
    /// `postcard`, `postcard`, and `1` values. Only
    /// [`SerializationTrustProfile::TrustedInternal`] and
    /// [`SerializationTrustProfile::StaticallyTyped`] are compatible with
    /// this statically typed adapter.
    ///
    /// # Errors
    ///
    /// Returns [`SerializationError::InvalidConfig`] when the format, adapter
    /// ID, version, or trust profile is not supported.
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
        Ok(Self {
            config,
            marker: PhantomData,
        })
    }

    /// Returns the immutable configuration used for payload metadata.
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
        self.expected_metadata().validate(payload.metadata())?;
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
        self.config.metadata_policy()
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
