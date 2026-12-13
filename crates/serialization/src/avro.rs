//! Schema-first Apache Avro serialization for cache payloads.
//!
//! The adapter writes one Avro Object Container File datum with an explicit
//! writer schema. Decoding always uses the caller-provided reader schema; the
//! payload cannot select a Rust type, schema registry entry, or fallback
//! adapter. `AvroSerializer<Writer, Reader>` can therefore model schema
//! evolution without weakening the existing Serde/Postcard/JSON contracts.
//!
//! # Examples
//!
//! ```
//! use bluetape_rs_serialization::{AvroSchema, AvroSerializer, Deserializer, Serializer};
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Debug, PartialEq, Serialize, Deserialize)]
//! struct Account {
//!     id: i64,
//!     name: String,
//! }
//!
//! let schema = AvroSchema::parse_str(
//!     r#"{
//!         "type": "record",
//!         "name": "Account",
//!         "fields": [
//!             {"name": "id", "type": "long"},
//!             {"name": "name", "type": "string"}
//!         ]
//!     }"#,
//! )
//! .unwrap();
//! let serializer = AvroSerializer::<Account>::new(schema)?;
//! let value = Account { id: 42, name: "cache-entry".to_owned() };
//! let payload = serializer.serialize(&value)?;
//! assert_eq!(serializer.deserialize(&payload)?, value);
//! # Ok::<(), bluetape_rs_serialization::SerializationError>(())
//! ```
//!
//! `AvroSerializer::with_schemas` accepts distinct writer and reader schemas and
//! types. The reader schema must be able to read the writer schema according to
//! Apache Avro schema resolution. Cache namespace, schema migration, rollback,
//! and rebuild-on-miss policy remain caller responsibilities.

use crate::{
    AdapterId, ContentType, Deserializer, PayloadMetadataPolicy, SerializationConfig,
    SerializationError, SerializationFormat, SerializationOperation, SerializationTrustProfile,
    SerializedPayload, Serializer,
};
use apache_avro::{Codec, Reader, Writer, from_value, schema_compatibility::SchemaCompatibility};
use serde::{Serialize, de::DeserializeOwned};
use std::marker::PhantomData;

const FORMAT_ID: &str = "avro";
const CONTENT_TYPE: &str = "application/avro";
const ADAPTER_ID: &str = "apache_avro";
const ENVELOPE_VERSION: u16 = 1;

/// Re-export of the backend schema type used by the schema-first API.
pub use apache_avro::Schema as AvroSchema;

/// Compression choices supported without enabling an additional native codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvroCodec {
    /// No block compression.
    #[default]
    Null,
    /// Avro's built-in deflate codec.
    Deflate,
}

impl From<AvroCodec> for Codec {
    fn from(codec: AvroCodec) -> Self {
        match codec {
            AvroCodec::Null => Self::Null,
            AvroCodec::Deflate => Self::Deflate(Default::default()),
        }
    }
}

/// Schema-bound Avro serializer and deserializer.
///
/// `Writer` and `Reader` are independent compile-time targets. With the
/// default `Reader = Writer`, the adapter is a normal typed round-trip codec.
/// `with_schemas` can instead bind a v1 writer to a v2 reader (or the reverse)
/// while keeping schema resolution explicit.
#[derive(Debug, Clone)]
pub struct AvroSerializer<WriterType, ReaderType = WriterType> {
    config: SerializationConfig,
    writer_schema: AvroSchema,
    reader_schema: AvroSchema,
    codec: AvroCodec,
    marker: PhantomData<fn() -> (WriterType, ReaderType)>,
}

impl<T> AvroSerializer<T> {
    /// Creates an Avro adapter using the same schema for writing and reading.
    pub fn new(writer_schema: AvroSchema) -> Result<Self, SerializationError> {
        Self::with_schemas(writer_schema.clone(), writer_schema)
    }
}

impl<WriterType, ReaderType> AvroSerializer<WriterType, ReaderType> {
    /// Creates an adapter with explicit writer and reader schemas.
    ///
    /// The reader schema is checked with Avro's compatibility rules before the
    /// adapter is returned. This rejects incompatible migrations early rather
    /// than turning them into cache misses at decode time.
    ///
    /// # Errors
    ///
    /// Returns [`SerializationError::InvalidConfig`] when the canonical
    /// metadata or schema compatibility contract is invalid.
    pub fn with_schemas(
        writer_schema: AvroSchema,
        reader_schema: AvroSchema,
    ) -> Result<Self, SerializationError> {
        Self::with_config(Self::default_config()?, writer_schema, reader_schema)
    }

    /// Creates an adapter with custom size/trust configuration and explicit schemas.
    pub fn with_config(
        config: SerializationConfig,
        writer_schema: AvroSchema,
        reader_schema: AvroSchema,
    ) -> Result<Self, SerializationError> {
        if config.format().as_str() != FORMAT_ID {
            return Err(SerializationError::invalid_config(
                "format",
                "Avro adapter requires format avro",
            ));
        }
        if config.content_type().as_str() != CONTENT_TYPE {
            return Err(SerializationError::invalid_config(
                "content_type",
                "Avro adapter requires content type application/avro",
            ));
        }
        if config.adapter_id().as_str() != ADAPTER_ID {
            return Err(SerializationError::invalid_config(
                "adapter_id",
                "Avro adapter requires adapter id apache_avro",
            ));
        }
        if config.version().get() != ENVELOPE_VERSION {
            return Err(SerializationError::invalid_config(
                "version",
                "Avro adapter supports envelope version 1",
            ));
        }
        if !matches!(
            config.trust_profile(),
            SerializationTrustProfile::TrustedInternal | SerializationTrustProfile::StaticallyTyped
        ) {
            return Err(SerializationError::invalid_config(
                "trust_profile",
                "Avro adapter requires trusted_internal or statically_typed",
            ));
        }
        SchemaCompatibility::can_read(&writer_schema, &reader_schema).map_err(|_| {
            SerializationError::invalid_config(
                "reader_schema",
                "reader schema cannot read writer schema",
            )
        })?;

        Ok(Self {
            config,
            writer_schema,
            reader_schema,
            codec: AvroCodec::default(),
            marker: PhantomData,
        })
    }

    /// Returns the canonical Avro metadata configuration.
    pub fn default_config() -> Result<SerializationConfig, SerializationError> {
        Ok(SerializationConfig::new(
            SerializationFormat::new(FORMAT_ID)?,
            AdapterId::new(ADAPTER_ID)?,
        )?
        .with_content_type(ContentType::new(CONTENT_TYPE)?))
    }

    /// Returns an adapter using a different codec.
    #[must_use]
    pub fn with_codec(mut self, codec: AvroCodec) -> Self {
        self.codec = codec;
        self
    }

    /// Returns the immutable serialization configuration.
    #[must_use]
    pub fn config(&self) -> &SerializationConfig {
        &self.config
    }

    /// Returns the schema used to encode values and expected in the OCF header.
    #[must_use]
    pub fn writer_schema(&self) -> &AvroSchema {
        &self.writer_schema
    }

    /// Returns the schema used to resolve and decode values.
    #[must_use]
    pub fn reader_schema(&self) -> &AvroSchema {
        &self.reader_schema
    }

    /// Returns the selected Avro codec.
    #[must_use]
    pub fn codec(&self) -> AvroCodec {
        self.codec
    }

    /// Encodes one value as an Avro Object Container File payload.
    ///
    /// The final OCF bytes, including schema and codec headers, are subject to
    /// the configured payload-size limit.
    pub fn serialize_value(
        &self,
        value: &WriterType,
    ) -> Result<SerializedPayload, SerializationError>
    where
        WriterType: Serialize,
    {
        let mut writer = Writer::with_codec(&self.writer_schema, Vec::new(), self.codec.into());
        writer.append_ser(value).map_err(|error| {
            SerializationError::redacted_adapter_failure(
                self.config.adapter_id().clone(),
                SerializationOperation::Serialize,
                error,
            )
        })?;
        let bytes = writer.into_inner().map_err(|error| {
            SerializationError::redacted_adapter_failure(
                self.config.adapter_id().clone(),
                SerializationOperation::Serialize,
                error,
            )
        })?;
        let metadata = self.config.metadata_for_size(bytes.len())?;
        SerializedPayload::new(bytes, metadata)
    }

    /// Decodes one value after validating metadata and the configured schemas.
    ///
    /// Empty, multiple-datum, malformed, truncated, and schema-mismatched OCF
    /// inputs are returned as payload-free [`SerializationError`] values.
    pub fn deserialize_value(
        &self,
        payload: &SerializedPayload,
    ) -> Result<ReaderType, SerializationError>
    where
        ReaderType: DeserializeOwned,
    {
        self.expected_metadata().validate(payload.metadata())?;
        let mut reader =
            Reader::with_schema(&self.reader_schema, payload.bytes()).map_err(|_| {
                SerializationError::malformed_input(
                    SerializationOperation::Deserialize,
                    self.config.adapter_id().clone(),
                    "Avro object container is malformed",
                )
            })?;

        if reader.writer_schema() != &self.writer_schema {
            return Err(SerializationError::malformed_input(
                SerializationOperation::Deserialize,
                self.config.adapter_id().clone(),
                "Avro writer schema does not match configured schema",
            ));
        }

        let value = match reader.next() {
            Some(Ok(value)) => value,
            Some(Err(_)) => {
                return Err(SerializationError::malformed_input(
                    SerializationOperation::Deserialize,
                    self.config.adapter_id().clone(),
                    "Avro datum is malformed",
                ));
            }
            None => {
                return Err(SerializationError::malformed_input(
                    SerializationOperation::Deserialize,
                    self.config.adapter_id().clone(),
                    "Avro object container has no datum",
                ));
            }
        };

        if reader.next().is_some() {
            return Err(SerializationError::malformed_input(
                SerializationOperation::Deserialize,
                self.config.adapter_id().clone(),
                "Avro object container has multiple data items",
            ));
        }

        from_value(&value).map_err(|error| {
            SerializationError::redacted_adapter_failure(
                self.config.adapter_id().clone(),
                SerializationOperation::Deserialize,
                error,
            )
        })
    }

    fn expected_metadata(&self) -> PayloadMetadataPolicy {
        self.config.metadata_policy()
    }
}

impl<WriterType, ReaderType> Serializer<WriterType> for AvroSerializer<WriterType, ReaderType>
where
    WriterType: Serialize,
{
    fn serialize(&self, value: &WriterType) -> Result<SerializedPayload, SerializationError> {
        self.serialize_value(value)
    }
}

impl<WriterType, ReaderType> Deserializer<ReaderType> for AvroSerializer<WriterType, ReaderType>
where
    ReaderType: DeserializeOwned,
{
    fn deserialize(&self, payload: &SerializedPayload) -> Result<ReaderType, SerializationError> {
        self.deserialize_value(payload)
    }

    fn expected_metadata(&self) -> PayloadMetadataPolicy {
        self.expected_metadata()
    }
}

impl AvroCodec {
    /// Returns the backend codec name used in diagnostics and reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Deflate => "deflate",
        }
    }
}

impl std::fmt::Display for AvroCodec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
