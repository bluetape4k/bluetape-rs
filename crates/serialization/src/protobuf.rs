//! `prost::Message` 기반의 feature-gated Protobuf serialization adapter입니다.
//!
//! `protobuf` feature를 켜면 [`ProtobufSerializer`]를 사용할 수 있습니다.
//! 이 adapter는 Rust target `T`를 compile-time에 고정하며 Serde trait을
//! 요구하지 않습니다. Protobuf wire payload 자체는 schema 또는 namespace를
//! 선택하지 않으므로 cache owner는 schema별 namespace와 migration 정책을
//! 별도로 소유해야 합니다.
//!
//! # Feature
//!
//! 직접 crate를 사용할 때는 `protobuf` feature를, root facade를 사용할 때는
//! `bluetape-rs`의 `serialization-protobuf` feature를 활성화합니다.
//!
//! # Examples
//!
//! ```
//! use bluetape_rs_serialization::ProtobufSerializer;
//!
//! #[derive(Clone, PartialEq, prost::Message)]
//! struct AccountProfile {
//!     #[prost(uint64, tag = "1")]
//!     id: u64,
//!     #[prost(string, tag = "2")]
//!     name: String,
//! }
//!
//! let serializer = ProtobufSerializer::<AccountProfile>::new_default()?;
//! let value = AccountProfile { id: 42, name: "cache-entry".to_owned() };
//! let payload = serializer.serialize_message(&value)?;
//! assert_eq!(serializer.deserialize_message(&payload)?, value);
//! # Ok::<(), bluetape_rs_serialization::SerializationError>(())
//! ```
//!
//! 기본 16 MiB 제한은 최종 Protobuf byte vector가 만들어진 뒤 적용되는
//! pre-parser byte cap입니다. 이것은 encoder의 intermediate allocation,
//! CPU 사용량, decoded object 크기, recursion/depth를 제한하는 hard bound가
//! 아닙니다. Untrusted input에는 별도의 resource, timeout, namespace 정책이
//! 필요합니다.
//!
//! Decoder는 `prost` parser를 호출하기 전에 format, content type, envelope
//! version, trust profile, adapter ID, payload size를 검증합니다. Schema 또는
//! namespace 선택을 payload bytes에 위임하지 않으며, malformed wire input은
//! payload-free error로 변환합니다.

use crate::{
    AdapterId, ContentType, PayloadMetadataPolicy, SerializationConfig, SerializationError,
    SerializationFormat, SerializationOperation, SerializationTrustProfile, SerializedPayload,
};
use prost::Message;
#[cfg(feature = "protobuf-any")]
use prost::Name;
use std::marker::PhantomData;

const FORMAT_ID: &str = "protobuf";
const CONTENT_TYPE: &str = "application/protobuf";
const ADAPTER_ID: &str = "prost";
#[cfg(feature = "protobuf-any")]
const ANY_ADAPTER_ID: &str = "prost-any";
const ENVELOPE_VERSION: u16 = 1;

/// Compile-time target이 고정된 Protobuf serializer와 deserializer입니다.
///
/// Construction에는 `T: prost::Message` bound가 필요하지 않습니다. Encode와
/// decode 방향을 실제로 호출할 때만 각각 해당 bound가 적용됩니다. `T`는
/// [`PhantomData`]로 보존되므로 payload bytes가 Rust target을 동적으로
/// 선택하지 않습니다.
#[derive(Debug, Clone)]
pub struct ProtobufSerializer<T> {
    config: SerializationConfig,
    marker: PhantomData<fn() -> T>,
}

impl<T> ProtobufSerializer<T> {
    /// Canonical Protobuf adapter 설정을 생성합니다.
    ///
    /// 기본 format은 `protobuf`, content type은 `application/protobuf`,
    /// adapter ID는 `prost`, envelope version은 `1`, trust profile은
    /// [`SerializationTrustProfile::StaticallyTyped`], 결과 제한은 16 MiB입니다.
    pub fn new_default() -> Result<Self, SerializationError> {
        Self::new(Self::default_config()?)
    }

    /// Canonical Protobuf 설정을 반환합니다.
    ///
    /// Caller는 이 설정에서 시작해 payload size와 허용된 trust profile만
    /// 조정해야 합니다.
    pub fn default_config() -> Result<SerializationConfig, SerializationError> {
        Ok(
            SerializationConfig::new(canonical_format(), canonical_adapter_id())?
                .with_content_type(canonical_content_type()?),
        )
    }

    /// 명시한 설정에서 Protobuf adapter를 생성합니다.
    ///
    /// Format `protobuf`, content type `application/protobuf`, adapter ID
    /// `prost`, envelope version `1`과 `TrustedInternal` 또는
    /// `StaticallyTyped` trust profile만 허용합니다.
    ///
    /// # Errors
    ///
    /// Canonical 값과 다르거나 지원하지 않는 설정이면
    /// [`SerializationError::InvalidConfig`]를 반환합니다.
    pub fn new(config: SerializationConfig) -> Result<Self, SerializationError> {
        if config.format().as_str() != FORMAT_ID {
            return Err(SerializationError::invalid_config(
                "format",
                "Protobuf adapter requires format protobuf",
            ));
        }
        if config.content_type().as_str() != CONTENT_TYPE {
            return Err(SerializationError::invalid_config(
                "content_type",
                "Protobuf adapter requires content type application/protobuf",
            ));
        }
        if config.adapter_id().as_str() != ADAPTER_ID {
            return Err(SerializationError::invalid_config(
                "adapter_id",
                "Protobuf adapter requires adapter id prost",
            ));
        }
        if config.version().get() != ENVELOPE_VERSION {
            return Err(SerializationError::invalid_config(
                "version",
                "Protobuf adapter supports envelope version 1",
            ));
        }
        if !matches!(
            config.trust_profile(),
            SerializationTrustProfile::TrustedInternal | SerializationTrustProfile::StaticallyTyped
        ) {
            return Err(SerializationError::invalid_config(
                "trust_profile",
                "Protobuf adapter requires trusted_internal or statically_typed",
            ));
        }
        Ok(Self {
            config,
            marker: PhantomData,
        })
    }

    /// Payload metadata에 사용하는 immutable configuration을 반환합니다.
    #[must_use]
    pub fn config(&self) -> &SerializationConfig {
        &self.config
    }
}

impl<T: Message> ProtobufSerializer<T> {
    /// `prost::Message`를 Protobuf payload bytes와 metadata로 인코딩합니다.
    ///
    /// # Errors
    ///
    /// Encoded bytes가 설정된 최대 크기를 초과하면
    /// [`crate::SerializationErrorKind::PayloadSizeLimitExceeded`]를
    /// 반환합니다. Metadata envelope는 bytes를 만든 뒤 생성됩니다.
    pub fn serialize_message(&self, value: &T) -> Result<SerializedPayload, SerializationError> {
        let bytes = value.encode_to_vec();
        let metadata = self.config.metadata_for_size(bytes.len())?;
        SerializedPayload::new(bytes, metadata)
    }
}

impl<T: Message + Default> ProtobufSerializer<T> {
    /// Metadata를 먼저 검증한 뒤 Protobuf bytes를 `T`로 디코딩합니다.
    ///
    /// # Errors
    ///
    /// Metadata 또는 payload size가 맞지 않으면 해당 typed error를 반환하고,
    /// malformed wire bytes는 payload-free `MalformedInput`으로 반환합니다.
    pub fn deserialize_message(
        &self,
        payload: &SerializedPayload,
    ) -> Result<T, SerializationError> {
        self.expected_metadata().validate(payload.metadata())?;
        T::decode(payload.bytes()).map_err(|_| {
            SerializationError::malformed_input(
                SerializationOperation::Deserialize,
                self.config.adapter_id().clone(),
                "protobuf wire input is malformed",
            )
        })
    }

    fn expected_metadata(&self) -> PayloadMetadataPolicy {
        self.config.metadata_policy()
    }
}

fn canonical_format() -> SerializationFormat {
    SerializationFormat::new(FORMAT_ID).expect("canonical protobuf format must be valid")
}

fn canonical_content_type() -> Result<ContentType, SerializationError> {
    ContentType::new(CONTENT_TYPE)
}

fn canonical_adapter_id() -> AdapterId {
    AdapterId::new(ADAPTER_ID).expect("canonical protobuf adapter id must be valid")
}

#[cfg(feature = "protobuf-any")]
/// `google.protobuf.Any` envelope를 사용하는 typed Protobuf adapter입니다.
///
/// `T: prost::Name`의 exact type URL만 허용하며 runtime registry나 URL 기반
/// dynamic dispatch를 수행하지 않습니다. Type URL namespace와 versioning은
/// caller가 소유해야 합니다.
#[derive(Debug, Clone)]
pub struct ProtobufAnySerializer<T> {
    config: SerializationConfig,
    marker: PhantomData<fn() -> T>,
}

#[cfg(feature = "protobuf-any")]
impl<T> ProtobufAnySerializer<T> {
    /// Canonical Protobuf Any adapter 설정으로 생성합니다.
    pub fn new_default() -> Result<Self, SerializationError> {
        Self::new(Self::default_config()?)
    }

    /// Canonical Protobuf Any 설정을 반환합니다.
    pub fn default_config() -> Result<SerializationConfig, SerializationError> {
        Ok(
            SerializationConfig::new(canonical_format(), canonical_any_adapter_id())?
                .with_content_type(canonical_content_type()?),
        )
    }

    /// 명시한 설정에서 Protobuf Any adapter를 생성합니다.
    ///
    /// Format `protobuf`, content type `application/protobuf`, adapter ID
    /// `prost-any`, envelope version `1`과 `TrustedInternal` 또는
    /// `StaticallyTyped` trust profile만 허용합니다.
    pub fn new(config: SerializationConfig) -> Result<Self, SerializationError> {
        if config.format().as_str() != FORMAT_ID {
            return Err(SerializationError::invalid_config(
                "format",
                "Protobuf Any adapter requires format protobuf",
            ));
        }
        if config.content_type().as_str() != CONTENT_TYPE {
            return Err(SerializationError::invalid_config(
                "content_type",
                "Protobuf Any adapter requires content type application/protobuf",
            ));
        }
        if config.adapter_id().as_str() != ANY_ADAPTER_ID {
            return Err(SerializationError::invalid_config(
                "adapter_id",
                "Protobuf Any adapter requires adapter id prost-any",
            ));
        }
        if config.version().get() != ENVELOPE_VERSION {
            return Err(SerializationError::invalid_config(
                "version",
                "Protobuf Any adapter supports envelope version 1",
            ));
        }
        if !matches!(
            config.trust_profile(),
            SerializationTrustProfile::TrustedInternal | SerializationTrustProfile::StaticallyTyped
        ) {
            return Err(SerializationError::invalid_config(
                "trust_profile",
                "Protobuf Any adapter requires trusted_internal or statically_typed",
            ));
        }
        Ok(Self {
            config,
            marker: PhantomData,
        })
    }

    /// Payload metadata에 사용하는 immutable configuration을 반환합니다.
    #[must_use]
    pub fn config(&self) -> &SerializationConfig {
        &self.config
    }
}

#[cfg(feature = "protobuf-any")]
impl<T: Message + Name> ProtobufAnySerializer<T> {
    /// `T`를 exact type URL을 가진 `google.protobuf.Any` payload로 인코딩합니다.
    pub fn serialize_message(&self, value: &T) -> Result<SerializedPayload, SerializationError> {
        let any = prost_types::Any::from_msg(value).map_err(|error| {
            SerializationError::redacted_adapter_failure(
                self.config.adapter_id().clone(),
                SerializationOperation::Serialize,
                error,
            )
        })?;
        let bytes = any.encode_to_vec();
        let metadata = self.config.metadata_for_size(bytes.len())?;
        SerializedPayload::new(bytes, metadata)
    }
}

#[cfg(feature = "protobuf-any")]
impl<T: Message + Name + Default> ProtobufAnySerializer<T> {
    /// Metadata와 exact type URL을 먼저 검증한 뒤 Any value를 `T`로 디코딩합니다.
    pub fn deserialize_message(
        &self,
        payload: &SerializedPayload,
    ) -> Result<T, SerializationError> {
        self.expected_metadata().validate(payload.metadata())?;
        let any = prost_types::Any::decode(payload.bytes()).map_err(|_| {
            SerializationError::malformed_input(
                SerializationOperation::Deserialize,
                self.config.adapter_id().clone(),
                "protobuf Any wire input is malformed",
            )
        })?;
        if any.type_url != T::type_url() {
            return Err(SerializationError::malformed_input(
                SerializationOperation::Deserialize,
                self.config.adapter_id().clone(),
                "protobuf Any type URL mismatch",
            ));
        }
        any.to_msg::<T>().map_err(|_| {
            SerializationError::malformed_input(
                SerializationOperation::Deserialize,
                self.config.adapter_id().clone(),
                "protobuf Any value is malformed",
            )
        })
    }

    fn expected_metadata(&self) -> PayloadMetadataPolicy {
        self.config.metadata_policy()
    }
}

#[cfg(feature = "protobuf-any")]
fn canonical_any_adapter_id() -> AdapterId {
    AdapterId::new(ANY_ADAPTER_ID).expect("canonical protobuf Any adapter id must be valid")
}
