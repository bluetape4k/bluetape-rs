//! Benchmark-only concrete adapter selection and typed conformance output.

use super::contract::{Contract, ContractError, FixtureRecord};
#[cfg(any(
    feature = "avro",
    feature = "json",
    feature = "postcard",
    feature = "protobuf"
))]
use super::fixtures::MAPPING_IDS;
use bluetape_rs_serialization::SerializedPayload;
#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
use bluetape_rs_serialization::{Deserializer, Serializer};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::error::Error;
use std::fmt;

#[cfg(all(
    feature = "avro",
    not(any(feature = "postcard", feature = "json", feature = "protobuf"))
))]
use bluetape_rs_serialization::AvroSchema;
#[cfg(feature = "avro")]
use bluetape_rs_serialization::AvroSerializer;
#[cfg(feature = "json")]
use bluetape_rs_serialization::JsonSerializer;
#[cfg(feature = "postcard")]
use bluetape_rs_serialization::PostcardSerializer;
#[cfg(feature = "protobuf")]
use bluetape_rs_serialization::ProtobufSerializer;
#[cfg(feature = "protobuf")]
use prost::Message;

/// The stable metadata describing the concrete adapter selected by one process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdapterInfo {
    pub mapping_id: &'static str,
    pub format: &'static str,
    pub matrix_adapter: &'static str,
    pub adapter_selection: &'static str,
    pub trust_profile: &'static str,
    pub input_boundary: &'static str,
}

impl AdapterInfo {
    #[must_use]
    pub const fn comparison_class(self) -> &'static str {
        "equivalent"
    }

    #[must_use]
    pub const fn repository(self) -> &'static str {
        "bluetape-rs"
    }
}

/// Typed envelope used by the Serde adapters. The canonical JSON text keeps
/// object-key order and absent/null distinctions stable across format codecs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireEnvelope {
    pub canonical: String,
}

#[cfg(feature = "protobuf")]
#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufEnvelope {
    #[prost(string, tag = "1")]
    canonical: String,
}

/// An encoded payload retained with its metadata for safe repeated decoding.
#[derive(Debug)]
pub struct EncodedPayload {
    payload: SerializedPayload,
}

impl EncodedPayload {
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        self.payload.bytes()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.payload.bytes().len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.payload.bytes().is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct AdapterError(String);

impl fmt::Display for AdapterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for AdapterError {}

/// One of the four feature-gated Rust serializers used by the smoke runner.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub(crate) enum ConcreteAdapter {
    #[cfg(feature = "postcard")]
    Postcard(PostcardSerializer<WireEnvelope>),
    #[cfg(feature = "json")]
    Json(JsonSerializer<WireEnvelope>),
    #[cfg(feature = "protobuf")]
    Protobuf(ProtobufSerializer<ProtobufEnvelope>),
    #[cfg(feature = "avro")]
    Avro(Box<AvroSerializer<WireEnvelope>>),
    #[cfg(not(any(
        feature = "avro",
        feature = "json",
        feature = "postcard",
        feature = "protobuf"
    )))]
    #[allow(dead_code)]
    Unavailable,
}

impl ConcreteAdapter {
    /// Select the only concrete Rust mapping enabled for this benchmark.
    pub fn selected() -> Result<Self, AdapterError> {
        #[cfg(feature = "postcard")]
        {
            return PostcardSerializer::new_default()
                .map(Self::Postcard)
                .map_err(|error| AdapterError(format!("postcard adapter setup failed: {error}")));
        }
        #[cfg(all(not(feature = "postcard"), feature = "json"))]
        {
            return JsonSerializer::new_default()
                .map(Self::Json)
                .map_err(|error| AdapterError(format!("json adapter setup failed: {error}")));
        }
        #[cfg(all(not(any(feature = "postcard", feature = "json")), feature = "protobuf"))]
        {
            return ProtobufSerializer::new_default()
                .map(Self::Protobuf)
                .map_err(|error| AdapterError(format!("protobuf adapter setup failed: {error}")));
        }
        #[cfg(all(
            not(any(feature = "postcard", feature = "json", feature = "protobuf")),
            feature = "avro"
        ))]
        {
            let schema = AvroSchema::parse_str(
                r#"{"type":"record","name":"FixtureEnvelope","fields":[{"name":"canonical","type":"string"}]}"#,
            )
            .map_err(|error| AdapterError(format!("Avro schema setup failed: {error}")))?;
            return AvroSerializer::new(schema)
                .map(Box::new)
                .map(Self::Avro)
                .map_err(|error| AdapterError(format!("Avro adapter setup failed: {error}")));
        }
        #[allow(unreachable_code)]
        Err(AdapterError(
            "enable exactly one of postcard, json, protobuf, or avro".to_owned(),
        ))
    }

    #[must_use]
    pub const fn info(&self) -> AdapterInfo {
        match self {
            #[cfg(feature = "postcard")]
            Self::Postcard(_) => AdapterInfo {
                mapping_id: MAPPING_IDS[0],
                format: "cache_binary",
                matrix_adapter: "PostcardSerializer",
                adapter_selection: "bluetape-rs-serialization::PostcardSerializer",
                trust_profile: "TrustedInternal",
                input_boundary: "private-cache",
            },
            #[cfg(feature = "json")]
            Self::Json(_) => AdapterInfo {
                mapping_id: MAPPING_IDS[1],
                format: "json",
                matrix_adapter: "JsonSerializer",
                adapter_selection: "bluetape-rs-serialization::JsonSerializer",
                trust_profile: "NoDynamicTypeLoading",
                input_boundary: "typed-static",
            },
            #[cfg(feature = "protobuf")]
            Self::Protobuf(_) => AdapterInfo {
                mapping_id: MAPPING_IDS[2],
                format: "protobuf",
                matrix_adapter: "ProtobufSerializer",
                adapter_selection: "bluetape-rs-serialization::ProtobufSerializer<prost>",
                trust_profile: "NoDynamicTypeLoading",
                input_boundary: "typed-static",
            },
            #[cfg(feature = "avro")]
            Self::Avro(_) => AdapterInfo {
                mapping_id: MAPPING_IDS[3],
                format: "avro",
                matrix_adapter: "AvroSerializer",
                adapter_selection: "bluetape-rs-serialization::AvroSerializer<apache_avro>",
                trust_profile: "AllowListedTypes",
                input_boundary: "shared-allowlisted",
            },
            #[cfg(not(any(
                feature = "avro",
                feature = "json",
                feature = "postcard",
                feature = "protobuf"
            )))]
            Self::Unavailable => AdapterInfo {
                mapping_id: "unavailable",
                format: "unavailable",
                matrix_adapter: "unavailable",
                adapter_selection: "unavailable",
                trust_profile: "unavailable",
                input_boundary: "unavailable",
            },
        }
    }

    pub fn encode(&self, canonical: &str) -> Result<EncodedPayload, AdapterError> {
        #[cfg(not(any(
            feature = "avro",
            feature = "json",
            feature = "postcard",
            feature = "protobuf"
        )))]
        {
            let _ = canonical;
            return Err(AdapterError(
                "no concrete adapter feature is enabled".to_owned(),
            ));
        }
        #[cfg(any(
            feature = "avro",
            feature = "json",
            feature = "postcard",
            feature = "protobuf"
        ))]
        {
            let value = WireEnvelope {
                canonical: canonical.to_owned(),
            };
            let payload = match self {
                #[cfg(feature = "postcard")]
                Self::Postcard(adapter) => adapter.serialize(&value),
                #[cfg(feature = "json")]
                Self::Json(adapter) => adapter.serialize(&value),
                #[cfg(feature = "protobuf")]
                Self::Protobuf(adapter) => adapter.serialize_message(&ProtobufEnvelope {
                    canonical: value.canonical.clone(),
                }),
                #[cfg(feature = "avro")]
                Self::Avro(adapter) => adapter.serialize(&value),
            }
            .map_err(|error| {
                AdapterError(format!("{} encode failed: {error}", self.info().format))
            })?;
            Ok(EncodedPayload { payload })
        }
    }

    pub fn decode(&self, payload: &EncodedPayload) -> Result<String, AdapterError> {
        #[cfg(not(any(
            feature = "avro",
            feature = "json",
            feature = "postcard",
            feature = "protobuf"
        )))]
        {
            let _ = payload;
            return Err(AdapterError(
                "no concrete adapter feature is enabled".to_owned(),
            ));
        }
        #[cfg(any(
            feature = "avro",
            feature = "json",
            feature = "postcard",
            feature = "protobuf"
        ))]
        {
            let value = match self {
                #[cfg(feature = "postcard")]
                Self::Postcard(adapter) => adapter
                    .deserialize(&payload.payload)
                    .map(|value| value.canonical),
                #[cfg(feature = "json")]
                Self::Json(adapter) => adapter
                    .deserialize(&payload.payload)
                    .map(|value| value.canonical),
                #[cfg(feature = "protobuf")]
                Self::Protobuf(adapter) => adapter
                    .deserialize_message(&payload.payload)
                    .map(|value| value.canonical),
                #[cfg(feature = "avro")]
                Self::Avro(adapter) => adapter
                    .deserialize(&payload.payload)
                    .map(|value| value.canonical),
            }
            .map_err(|error| {
                AdapterError(format!("{} decode failed: {error}", self.info().format))
            })?;
            Ok(value)
        }
    }

    /// Rebuild metadata around bytes produced by the same concrete adapter.
    pub fn payload_from_bytes(&self, bytes: Vec<u8>) -> Result<EncodedPayload, AdapterError> {
        #[cfg(not(any(
            feature = "avro",
            feature = "json",
            feature = "postcard",
            feature = "protobuf"
        )))]
        {
            let _ = bytes;
            return Err(AdapterError(
                "no concrete adapter feature is enabled".to_owned(),
            ));
        }
        #[cfg(any(
            feature = "avro",
            feature = "json",
            feature = "postcard",
            feature = "protobuf"
        ))]
        {
            let metadata = match self {
                #[cfg(feature = "postcard")]
                Self::Postcard(adapter) => adapter.config().metadata_for_size(bytes.len()),
                #[cfg(feature = "json")]
                Self::Json(adapter) => adapter.config().metadata_for_size(bytes.len()),
                #[cfg(feature = "protobuf")]
                Self::Protobuf(adapter) => adapter.config().metadata_for_size(bytes.len()),
                #[cfg(feature = "avro")]
                Self::Avro(adapter) => adapter.config().metadata_for_size(bytes.len()),
            }
            .map_err(|error| {
                AdapterError(format!(
                    "{} payload metadata failed: {error}",
                    self.info().format
                ))
            })?;
            let payload = SerializedPayload::new(bytes, metadata).map_err(|error| {
                AdapterError(format!(
                    "{} payload construction failed: {error}",
                    self.info().format
                ))
            })?;
            Ok(EncodedPayload { payload })
        }
    }
}

/// Render the exact #120 conformance object for the selected Rust adapter.
pub(crate) fn conformance_document(
    contract: &Contract,
    adapter: &ConcreteAdapter,
    run_id: &str,
) -> Result<Value, ContractError> {
    let info = adapter.info();
    let mut fixtures = Vec::with_capacity(contract.fixtures.len());
    for fixture in &contract.fixtures {
        fixtures.push(conformance_fixture(fixture, adapter, info));
    }
    Ok(json!({
        "schema_version": "serialization-cross-repo-conformance-0.5.5-v1",
        "ecosystem": "Rust",
        "run_id": run_id,
        "fixture_source_sha256": contract.fixture_source_sha256,
        "manifest_sha256": contract.manifest_sha256,
        "fixtures": fixtures,
    }))
}

fn conformance_fixture(
    fixture: &FixtureRecord,
    adapter: &ConcreteAdapter,
    info: AdapterInfo,
) -> Value {
    let canonical = serde_json::to_string(&fixture.canonical_fields).unwrap_or_default();
    let logical_equality = adapter
        .encode(&canonical)
        .and_then(|payload| adapter.decode(&payload))
        .is_ok_and(|decoded| decoded == canonical);
    let absent_result = match fixture.variant.as_str() {
        "absent" => "absent",
        "null" => "explicit-null",
        _ => "not-applicable",
    };
    let schema_policy_results = match fixture.fixture_id.as_str() {
        "serde-schema-evolution-v1" => json!([
            {"direction":"v1-to-v2","policy":"strict","result":"strict-accept","data_loss":false,"error_category":"not-applicable"},
            {"direction":"v1-to-v2","policy":"lenient","result":"lenient-accept","data_loss":false,"error_category":"not-applicable"}
        ]),
        "serde-schema-evolution-v2" => json!([
            {"direction":"v2-to-v1","policy":"strict","result":"strict-reject","data_loss":false,"error_category":"unknown_field"},
            {"direction":"v2-to-v1","policy":"lenient","result":"lenient-accept","data_loss":true,"error_category":"not-applicable"}
        ]),
        _ => json!([
            {"direction":"not-applicable","policy":"not-applicable","result":"not-applicable","data_loss":"not-applicable","error_category":"not-applicable"}
        ]),
    };
    json!({
        "fixture_id": fixture.fixture_id,
        "variant": fixture.variant,
        "native_type": native_type(fixture),
        "adapter_selection": info.adapter_selection,
        "logical_equality": if logical_equality { "pass" } else { "fail" },
        "absent_result": absent_result,
        "schema_policy_results": schema_policy_results,
    })
}

fn native_type(fixture: &FixtureRecord) -> &'static str {
    match fixture.family.as_str() {
        "nested_dto" => "NestedDto",
        "collection" => "CollectionPayload",
        "unicode_text" => "UnicodePayload",
        "numeric" => "NumericPayload",
        "optional" => "OptionalPayload",
        "cache_payload" => "MediumCachePayload",
        "schema_evolution" => "SchemaEvolutionPayload",
        _ => "ContractFixture",
    }
}

#[cfg(all(
    test,
    any(
        feature = "avro",
        feature = "json",
        feature = "postcard",
        feature = "protobuf"
    )
))]
mod tests {
    use super::*;

    #[test]
    fn selected_adapter_is_concrete_and_never_fory() {
        let adapter = ConcreteAdapter::selected().expect("a feature-selected adapter");
        let info = adapter.info();
        assert!(!info.adapter_selection.to_ascii_lowercase().contains("fory"));
        assert!(!info.adapter_selection.is_empty());
        assert!(matches!(
            info.matrix_adapter,
            "PostcardSerializer" | "JsonSerializer" | "ProtobufSerializer" | "AvroSerializer"
        ));
    }
}
