//! `bluetape-rs`를 위한 Rust-native serialization contract와 opt-in adapter입니다.
//!
//! 이 crate는 metadata, error, configuration, trait contract를 정의합니다.
//! 기본 feature는 없으며 `postcard`, `json`, `protobuf`, `protobuf-any`, `avro`를
//! 호출자가 명시적으로 선택합니다. Global registry, 숨겨진 default adapter,
//! automatic fallback, payload가 선택하는 Rust type은 제공하지 않습니다.
//!
//! Protobuf adapter는 `prost::Message` target을 compile-time에 고정하며 Serde
//! derive를 요구하지 않습니다. `protobuf-any`는 `prost::Name::type_url()`의
//! exact match를 추가합니다.
//!
//! Avro adapter는 caller가 제공한 writer/reader schema에 고정된 Avro Object
//! Container File payload를 사용합니다. Schema registry나 dynamic type
//! discovery는 제공하지 않습니다.
//!
//! ```rust
//! # #[cfg(feature = "protobuf")]
//! # fn main() -> Result<(), bluetape_rs_serialization::SerializationError> {
//! use bluetape_rs_serialization::ProtobufSerializer;
//!
//! let adapter = ProtobufSerializer::<u32>::new_default()?;
//! let payload = adapter.serialize_message(&42)?;
//! assert_eq!(adapter.deserialize_message(&payload)?, 42);
//! # Ok(())
//! # }
//! # #[cfg(not(feature = "protobuf"))]
//! # fn main() {}
//! ```

#[cfg(feature = "avro")]
mod avro;
mod config;
mod error;
mod format;
#[cfg(feature = "json")]
mod json;
mod metadata;
#[cfg(feature = "postcard")]
mod postcard;
#[cfg(feature = "protobuf")]
mod protobuf;
#[cfg(feature = "test-support")]
pub mod test_support;
mod traits;
mod trust;

#[cfg(feature = "avro")]
pub use avro::{AvroCodec, AvroSchema, AvroSerializer};
pub use config::{DEFAULT_MAX_PAYLOAD_SIZE, SerializationConfig};
pub use error::{
    AdapterFailureSource, SerializationError, SerializationErrorKind, SerializationOperation,
};
pub use format::{
    AdapterId, ContentType, MAX_ADAPTER_ID_LEN, MAX_CONTENT_TYPE_LEN, MAX_FORMAT_ID_LEN,
    PayloadVersion, SerializationFormat,
};
#[cfg(feature = "json")]
pub use json::JsonSerializer;
pub use metadata::{PayloadMetadata, PayloadMetadataPolicy, SerializedPayload};
pub use traits::{BinarySerializer, Deserializer, Serializer};
pub use trust::SerializationTrustProfile;

#[cfg(feature = "postcard")]
pub use postcard::PostcardSerializer;
#[cfg(feature = "protobuf-any")]
pub use protobuf::ProtobufAnySerializer;
#[cfg(feature = "protobuf")]
pub use protobuf::ProtobufSerializer;

#[cfg(test)]
mod tests {
    #[test]
    fn crate_metadata_matches_serialization_boundary() {
        assert_eq!(env!("CARGO_PKG_NAME"), "bluetape-rs-serialization");
        assert_eq!(env!("CARGO_PKG_VERSION"), "0.5.3");
    }
}
