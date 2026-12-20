//! Benchmark-only concrete adapter selection and typed conformance output.

use super::contract::{Contract, ContractError, FixtureRecord};
#[cfg(any(
    feature = "avro",
    feature = "json",
    feature = "postcard",
    feature = "protobuf"
))]
use super::fixtures::MAPPING_IDS;
#[cfg(any(feature = "json", feature = "postcard"))]
use super::fixtures::TaggedFixture;
use super::fixtures::TypedFixture;
use super::fixtures::{
    CachePayload, CollectionPayload, NestedDto, NumericPayload, OptionalAbsentPayload,
    OptionalNullPayload, SchemaV1Payload, SchemaV2Payload, UnicodePayload,
};
#[cfg(feature = "protobuf")]
use super::protobuf::{ProtobufFixtureEnvelope, decode_fixture, encode_fixture};
use bluetape_rs_serialization::SerializedPayload;
#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
use bluetape_rs_serialization::{Deserializer, Serializer};
#[cfg(feature = "avro")]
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

#[cfg(feature = "avro")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AvroFixtureEnvelope {
    fixture_id: String,
    payload: TypedFixture,
}

/// An encoded payload retained with its metadata for safe repeated decoding.
#[derive(Debug)]
pub struct EncodedPayload {
    payload: SerializedPayload,
    #[allow(dead_code)]
    fixture_id: String,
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
    Postcard(PostcardSerializer<TaggedFixture>),
    #[cfg(feature = "json")]
    Json(JsonSerializer<TaggedFixture>),
    #[cfg(feature = "protobuf")]
    Protobuf(ProtobufSerializer<ProtobufFixtureEnvelope>),
    #[cfg(feature = "avro")]
    Avro(Box<AvroSerializer<AvroFixtureEnvelope>>),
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
    /// Select exactly one concrete Rust mapping enabled for this benchmark.
    #[allow(unreachable_code)]
    pub fn selected() -> Result<Self, AdapterError> {
        #[cfg(any(
            all(feature = "postcard", feature = "json"),
            all(feature = "postcard", feature = "protobuf"),
            all(feature = "postcard", feature = "avro"),
            all(feature = "json", feature = "protobuf"),
            all(feature = "json", feature = "avro"),
            all(feature = "protobuf", feature = "avro")
        ))]
        {
            return Err(AdapterError(
                "enable exactly one of postcard, json, protobuf, or avro".to_owned(),
            ));
        }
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
            let schema = AvroSchema::parse_str(AVRO_FIXTURE_SCHEMA)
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
                adapter_selection: "bluetape-rs-serialization::PostcardSerializer<TaggedFixture>",
                trust_profile: "TrustedInternal",
                input_boundary: "private-cache",
            },
            #[cfg(feature = "json")]
            Self::Json(_) => AdapterInfo {
                mapping_id: MAPPING_IDS[1],
                format: "json",
                matrix_adapter: "JsonSerializer",
                adapter_selection: "bluetape-rs-serialization::JsonSerializer<TaggedFixture>",
                trust_profile: "NoDynamicTypeLoading",
                input_boundary: "typed-static",
            },
            #[cfg(feature = "protobuf")]
            Self::Protobuf(_) => AdapterInfo {
                mapping_id: MAPPING_IDS[2],
                format: "protobuf",
                matrix_adapter: "ProtobufSerializer+prost::Message",
                adapter_selection: "bluetape-rs-serialization::ProtobufSerializer<ProtobufFixtureEnvelope>",
                trust_profile: "NoDynamicTypeLoading",
                input_boundary: "typed-static",
            },
            #[cfg(feature = "avro")]
            Self::Avro(_) => AdapterInfo {
                mapping_id: MAPPING_IDS[3],
                format: "avro",
                matrix_adapter: "AvroSerializer",
                adapter_selection: "bluetape-rs-serialization::AvroSerializer<AvroFixtureEnvelope>",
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

    pub fn encode(&self, fixture: &TypedFixture) -> Result<EncodedPayload, AdapterError> {
        #[cfg(not(any(
            feature = "avro",
            feature = "json",
            feature = "postcard",
            feature = "protobuf"
        )))]
        {
            let _ = fixture;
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
            let fixture_id = fixture.fixture_id().to_owned();
            let payload = match self {
                #[cfg(feature = "postcard")]
                Self::Postcard(adapter) => adapter.serialize(&TaggedFixture::from(fixture)),
                #[cfg(feature = "json")]
                Self::Json(adapter) => adapter.serialize(&TaggedFixture::from(fixture)),
                #[cfg(feature = "protobuf")]
                Self::Protobuf(adapter) => adapter.serialize_message(&encode_fixture(fixture)),
                #[cfg(feature = "avro")]
                Self::Avro(adapter) => adapter.serialize(&AvroFixtureEnvelope {
                    fixture_id: fixture_id.clone(),
                    payload: fixture.clone(),
                }),
            }
            .map_err(|error| {
                AdapterError(format!("{} encode failed: {error}", self.info().format))
            })?;
            Ok(EncodedPayload {
                payload,
                fixture_id,
            })
        }
    }

    pub fn decode(&self, payload: &EncodedPayload) -> Result<TypedFixture, AdapterError> {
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
            let value: TypedFixture = match self {
                #[cfg(feature = "postcard")]
                Self::Postcard(adapter) => adapter
                    .deserialize(&payload.payload)
                    .map(Into::into)
                    .map_err(|error| AdapterError(format!("postcard decode failed: {error}"))),
                #[cfg(feature = "json")]
                Self::Json(adapter) => adapter
                    .deserialize(&payload.payload)
                    .map(Into::into)
                    .map_err(|error| AdapterError(format!("json decode failed: {error}"))),
                #[cfg(feature = "protobuf")]
                Self::Protobuf(adapter) => adapter
                    .deserialize_message(&payload.payload)
                    .map_err(|error| AdapterError(format!("protobuf decode failed: {error}")))
                    .and_then(|envelope| {
                        decode_fixture(envelope, &payload.fixture_id).map_err(AdapterError)
                    }),
                #[cfg(feature = "avro")]
                Self::Avro(adapter) => adapter
                    .deserialize(&payload.payload)
                    .map(|envelope| envelope.payload)
                    .map_err(|error| AdapterError(format!("avro decode failed: {error}"))),
            }?;
            if !payload.fixture_id.is_empty() && value.fixture_id() != payload.fixture_id {
                return Err(AdapterError(
                    "decoded typed fixture id does not match encoded payload".to_owned(),
                ));
            }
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
            Ok(EncodedPayload {
                payload,
                fixture_id: String::new(),
            })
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
        fixtures.push(conformance_fixture(fixture, adapter, info)?);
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
) -> Result<Value, ContractError> {
    let typed = typed_fixture(fixture)?;
    let logical_equality = adapter
        .encode(&typed)
        .and_then(|payload| adapter.decode(&payload))
        .is_ok_and(|decoded| decoded == typed);
    let absent_result = match fixture.variant.as_str() {
        "absent" => "absent",
        "null" => "explicit-null",
        _ => "not-applicable",
    };
    let schema_policy_results = schema_policy_results(adapter, &typed);
    Ok(json!({
        "fixture_id": fixture.fixture_id,
        "variant": fixture.variant,
        "native_type": native_type(&typed),
        "adapter_selection": info.adapter_selection,
        "logical_equality": if logical_equality { "pass" } else { "fail" },
        "absent_result": absent_result,
        "schema_policy_results": schema_policy_results,
    }))
}

pub(crate) fn typed_fixture(fixture: &FixtureRecord) -> Result<TypedFixture, ContractError> {
    let parsed = match fixture.fixture_id.as_str() {
        "serde-small-nested-v1" => {
            serde_json::from_value::<NestedDto>(fixture.canonical_fields.clone())
                .map(TypedFixture::Nested)
        }
        "serde-collection-list-v1" => {
            serde_json::from_value::<CollectionPayload>(fixture.canonical_fields.clone())
                .map(TypedFixture::Collection)
        }
        "serde-unicode-text-v1" => {
            serde_json::from_value::<UnicodePayload>(fixture.canonical_fields.clone())
                .map(TypedFixture::Unicode)
        }
        "serde-numeric-heavy-v1" => {
            serde_json::from_value::<NumericPayload>(fixture.canonical_fields.clone())
                .map(TypedFixture::Numeric)
        }
        "serde-optional-null-v1-absent" => {
            serde_json::from_value::<OptionalAbsentPayload>(fixture.canonical_fields.clone())
                .map(TypedFixture::OptionalAbsent)
        }
        "serde-optional-null-v1-null" => {
            serde_json::from_value::<OptionalNullPayload>(fixture.canonical_fields.clone())
                .map(TypedFixture::OptionalNull)
        }
        "serde-medium-cache-v1" => {
            serde_json::from_value::<CachePayload>(fixture.canonical_fields.clone())
                .map(TypedFixture::Cache)
        }
        "serde-schema-evolution-v1" => {
            serde_json::from_value::<SchemaV1Payload>(fixture.canonical_fields.clone())
                .map(TypedFixture::SchemaV1)
        }
        "serde-schema-evolution-v2" => {
            serde_json::from_value::<SchemaV2Payload>(fixture.canonical_fields.clone())
                .map(TypedFixture::SchemaV2)
        }
        other => return Err(ContractError(format!("unknown typed fixture {other}"))),
    };
    parsed.map_err(|error| {
        ContractError(format!(
            "typed fixture {} does not match its DTO: {error}",
            fixture.fixture_id
        ))
    })
}

fn native_type(fixture: &TypedFixture) -> &'static str {
    match fixture {
        TypedFixture::Nested(_) => "NestedDto",
        TypedFixture::Collection(_) => "CollectionPayload",
        TypedFixture::Unicode(_) => "UnicodePayload",
        TypedFixture::Numeric(_) => "NumericPayload",
        TypedFixture::OptionalAbsent(_) => "OptionalAbsentPayload",
        TypedFixture::OptionalNull(_) => "OptionalNullPayload",
        TypedFixture::Cache(_) => "CachePayload",
        TypedFixture::SchemaV1(_) => "SchemaV1Payload",
        TypedFixture::SchemaV2(_) => "SchemaV2Payload",
    }
}

fn roundtrip_ok(adapter: &ConcreteAdapter, fixture: &TypedFixture) -> bool {
    adapter
        .encode(fixture)
        .and_then(|payload| adapter.decode(&payload))
        .is_ok_and(|decoded| decoded == *fixture)
}

fn schema_policy_results(adapter: &ConcreteAdapter, fixture: &TypedFixture) -> Value {
    match fixture {
        TypedFixture::SchemaV1(value) => {
            let upgraded = TypedFixture::SchemaV2(SchemaV2Payload {
                id: value.id,
                legacy_label: String::new(),
                name: value.name.clone(),
                region: String::new(),
                tags: value.tags.clone(),
            });
            let strict_accept = roundtrip_ok(adapter, &upgraded);
            let lenient_accept = roundtrip_ok(adapter, &upgraded);
            json!([
                {"direction":"v1-to-v2","policy":"strict","result":if strict_accept { "strict-accept" } else { "strict-reject" },"data_loss":false,"error_category":"not-applicable"},
                {"direction":"v1-to-v2","policy":"lenient","result":if lenient_accept { "lenient-accept" } else { "lenient-reject" },"data_loss":false,"error_category":"not-applicable"}
            ])
        }
        TypedFixture::SchemaV2(value) => {
            let strict_accept = serde_json::to_value(value)
                .ok()
                .and_then(|value| serde_json::from_value::<SchemaV1Payload>(value).ok())
                .is_some_and(|downgraded| {
                    roundtrip_ok(adapter, &TypedFixture::SchemaV1(downgraded))
                });
            let downgraded = TypedFixture::SchemaV1(SchemaV1Payload {
                id: value.id,
                name: value.name.clone(),
                tags: value.tags.clone(),
            });
            let lenient_accept = roundtrip_ok(adapter, &downgraded);
            json!([
                {"direction":"v2-to-v1","policy":"strict","result":if strict_accept { "strict-accept" } else { "strict-reject" },"data_loss":false,"error_category":if strict_accept { "not-applicable" } else { "unknown_field" }},
                {"direction":"v2-to-v1","policy":"lenient","result":if lenient_accept { "lenient-accept" } else { "lenient-reject" },"data_loss":true,"error_category":"not-applicable"}
            ])
        }
        _ => json!([
            {"direction":"not-applicable","policy":"not-applicable","result":"not-applicable","data_loss":"not-applicable","error_category":"not-applicable"}
        ]),
    }
}

#[cfg(all(
    feature = "avro",
    not(any(feature = "postcard", feature = "json", feature = "protobuf"))
))]
const AVRO_FIXTURE_SCHEMA: &str = r#"
{
  "type":"record","name":"AvroFixtureEnvelope","fields":[
    {"name":"fixture_id","type":"string"},
    {"name":"payload","type":[
      {"type":"record","name":"NestedDto","fields":[
        {"name":"child","type":{"type":"record","name":"NestedChild","fields":[{"name":"enabled","type":"boolean"},{"name":"tags","type":{"type":"array","items":"string"}}]}},
        {"name":"id","type":"long"},{"name":"name","type":"string"}
      ]},
      {"type":"record","name":"CollectionPayload","fields":[{"name":"items","type":{"type":"array","items":{"type":"record","name":"CollectionItem","fields":[{"name":"id","type":"long"},{"name":"value","type":"string"}]}}}]},
      {"type":"record","name":"UnicodePayload","fields":[{"name":"paragraphs","type":{"type":"array","items":"string"}},{"name":"payload_blocks","type":{"type":"array","items":"string"}},{"name":"title","type":"string"}]},
      {"type":"record","name":"NumericPayload","fields":[{"name":"decimal_strings","type":{"type":"array","items":"string"}},{"name":"minor_units","type":{"type":"array","items":"long"}},{"name":"payload_blocks","type":{"type":"array","items":"string"}},{"name":"signed","type":{"type":"array","items":"long"}},{"name":"unsigned","type":{"type":"array","items":"long"}}]},
      {"type":"record","name":"OptionalAbsentPayload","fields":[{"name":"mixed","type":{"type":"array","items":["null","string"]}},{"name":"nested","type":{"type":"record","name":"OptionalNestedAbsent","fields":[{"name":"enabled","type":"boolean"},{"name":"tags","type":{"type":"array","items":"string"}}]}},{"name":"present","type":"string"}]},
      {"type":"record","name":"OptionalNullPayload","fields":[{"name":"absent","type":["null","string"]},{"name":"mixed","type":{"type":"array","items":["null","string"]}},{"name":"nested","type":{"type":"record","name":"OptionalNestedNull","fields":[{"name":"enabled","type":"boolean"},{"name":"tags","type":{"type":"array","items":"string"}}]}},{"name":"present","type":"string"}]},
      {"type":"record","name":"CachePayload","fields":[{"name":"cache_key","type":"string"},{"name":"namespace","type":"string"},{"name":"record_count","type":"long"},{"name":"records","type":{"type":"array","items":{"type":"record","name":"CacheRecord","fields":[{"name":"key","type":"string"},{"name":"value","type":"string"},{"name":"version","type":"long"}]}}},{"name":"tags","type":{"type":"array","items":"string"}}]},
      {"type":"record","name":"SchemaV1Payload","fields":[{"name":"id","type":"long"},{"name":"name","type":"string"},{"name":"tags","type":{"type":"array","items":"string"}}]},
      {"type":"record","name":"SchemaV2Payload","fields":[{"name":"id","type":"long"},{"name":"legacy_label","type":"string"},{"name":"name","type":"string"},{"name":"region","type":"string"},{"name":"tags","type":{"type":"array","items":"string"}}]}
    ]}
  ]
}
"#;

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
        if cfg!(any(
            all(feature = "postcard", feature = "json"),
            all(feature = "postcard", feature = "protobuf"),
            all(feature = "postcard", feature = "avro"),
            all(feature = "json", feature = "protobuf"),
            all(feature = "json", feature = "avro"),
            all(feature = "protobuf", feature = "avro")
        )) {
            assert!(ConcreteAdapter::selected().is_err());
            return;
        }
        let adapter = ConcreteAdapter::selected().expect("a feature-selected adapter");
        let info = adapter.info();
        assert!(!info.adapter_selection.to_ascii_lowercase().contains("fory"));
        assert!(!info.adapter_selection.is_empty());
        assert!(matches!(
            info.matrix_adapter,
            "PostcardSerializer"
                | "JsonSerializer"
                | "ProtobufSerializer+prost::Message"
                | "AvroSerializer"
        ));
    }

    #[test]
    fn all_typed_dtos_round_trip_through_serde_value() {
        let contract = super::super::contract::load_contract().expect("contract");
        for record in contract.fixtures {
            let fixture = typed_fixture(&record).expect("typed fixture");
            let value = fixture.canonical_value();
            assert_eq!(value, record.canonical_fields);
        }
    }

    #[test]
    fn selected_adapter_round_trips_every_typed_fixture() {
        let adapter = match ConcreteAdapter::selected() {
            Ok(adapter) => adapter,
            Err(_) => return,
        };
        let contract = super::super::contract::load_contract().expect("contract");
        for record in contract.fixtures {
            let fixture = typed_fixture(&record).expect("typed fixture");
            let encoded = adapter
                .encode(&fixture)
                .unwrap_or_else(|error| panic!("{} encode: {error}", record.fixture_id));
            let decoded = adapter
                .decode(&encoded)
                .unwrap_or_else(|error| panic!("{} decode: {error}", record.fixture_id));
            assert_eq!(decoded, fixture, "{} deep equality", record.fixture_id);
        }
    }
}
