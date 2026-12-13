#![cfg(feature = "avro")]

use apache_avro::{Codec, Writer};
use bluetape_rs_serialization::{
    AvroCodec, AvroSchema, AvroSerializer, ContentType, Deserializer, PayloadMetadata,
    SerializationErrorKind, SerializationFormat, Serializer,
};
use serde::{Deserialize, Serialize};

const V1_SCHEMA: &str = r#"
{
  "type": "record",
  "name": "CacheAccount",
  "namespace": "bluetape.tests",
  "fields": [
    {"name": "id", "type": "long"},
    {"name": "name", "type": "string"}
  ]
}
"#;

const V2_SCHEMA: &str = r#"
{
  "type": "record",
  "name": "CacheAccount",
  "namespace": "bluetape.tests",
  "fields": [
    {"name": "id", "type": "long"},
    {"name": "name", "type": "string"},
    {"name": "region", "type": "string", "default": "unknown"}
  ]
}
"#;

const INCOMPATIBLE_SCHEMA: &str = r#"
{
  "type": "record",
  "name": "CacheAccount",
  "namespace": "bluetape.tests",
  "fields": [
    {"name": "id", "type": "string"},
    {"name": "name", "type": "string"}
  ]
}
"#;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct AccountV1 {
    id: i64,
    name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct AccountV2 {
    id: i64,
    name: String,
    region: String,
}

fn schema(raw: &str) -> AvroSchema {
    AvroSchema::parse_str(raw).unwrap()
}

fn v1_value() -> AccountV1 {
    AccountV1 {
        id: 42,
        name: "cache-entry".to_owned(),
    }
}

fn v2_value() -> AccountV2 {
    AccountV2 {
        id: 42,
        name: "cache-entry".to_owned(),
        region: "ap-northeast-2".to_owned(),
    }
}

#[test]
fn round_trip_uses_schema_bound_ocf_payload() {
    let serializer = AvroSerializer::<AccountV1>::new(schema(V1_SCHEMA)).unwrap();
    let payload = serializer.serialize(&v1_value()).unwrap();

    assert_eq!(serializer.deserialize(&payload).unwrap(), v1_value());
    assert_eq!(serializer.config().format().as_str(), "avro");
    assert_eq!(
        serializer.config().content_type().as_str(),
        "application/avro"
    );
    assert_eq!(serializer.config().adapter_id().as_str(), "apache_avro");
    assert_eq!(serializer.codec(), AvroCodec::Null);
    assert!(!payload.bytes().is_empty());
}

#[test]
fn deflate_codec_round_trips_without_changing_schema_contract() {
    let serializer = AvroSerializer::<AccountV1>::new(schema(V1_SCHEMA))
        .unwrap()
        .with_codec(AvroCodec::Deflate);
    let payload = serializer.serialize(&v1_value()).unwrap();

    assert_eq!(serializer.deserialize(&payload).unwrap(), v1_value());
    assert_eq!(serializer.codec(), AvroCodec::Deflate);
}

#[test]
fn v1_writer_resolves_to_v2_reader_default() {
    let writer = AvroSerializer::<AccountV1>::new(schema(V1_SCHEMA)).unwrap();
    let payload = writer.serialize(&v1_value()).unwrap();
    let reader =
        AvroSerializer::<AccountV1, AccountV2>::with_schemas(schema(V1_SCHEMA), schema(V2_SCHEMA))
            .unwrap();

    assert_eq!(
        reader.deserialize(&payload).unwrap(),
        AccountV2 {
            region: "unknown".to_owned(),
            ..v2_value()
        }
    );
}

#[test]
fn v2_writer_resolves_to_v1_reader_by_dropping_new_field() {
    let writer = AvroSerializer::<AccountV2>::new(schema(V2_SCHEMA)).unwrap();
    let payload = writer.serialize(&v2_value()).unwrap();
    let reader =
        AvroSerializer::<AccountV2, AccountV1>::with_schemas(schema(V2_SCHEMA), schema(V1_SCHEMA))
            .unwrap();

    assert_eq!(reader.deserialize(&payload).unwrap(), v1_value());
}

#[test]
fn incompatible_reader_schema_is_rejected_as_invalid_config() {
    let error = AvroSerializer::<AccountV1, AccountV1>::with_schemas(
        schema(V1_SCHEMA),
        schema(INCOMPATIBLE_SCHEMA),
    )
    .unwrap_err();

    assert_eq!(error.kind(), SerializationErrorKind::InvalidConfig);
    assert_eq!(error.operation(), None);
    assert!(!error.to_string().contains("cache-entry"));
}

#[test]
fn payload_with_unexpected_writer_schema_is_rejected() {
    let writer = AvroSerializer::<AccountV2>::new(schema(V2_SCHEMA)).unwrap();
    let payload = writer.serialize(&v2_value()).unwrap();
    let reader = AvroSerializer::<AccountV1>::new(schema(V1_SCHEMA)).unwrap();
    let error = reader.deserialize(&payload).unwrap_err();

    assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
    assert_eq!(error.operation().unwrap().to_string(), "deserialize");
    assert!(!error.to_string().contains("cache-entry"));
}

#[test]
fn corrupted_and_truncated_payloads_are_payload_free() {
    let serializer = AvroSerializer::<AccountV1>::new(schema(V1_SCHEMA)).unwrap();
    let payload = serializer.serialize(&v1_value()).unwrap();

    let mut corrupted = payload.bytes().to_vec();
    corrupted[0] ^= 0xff;
    let corrupted_payload = payload_with_bytes(&payload, corrupted);
    let corrupted_error = serializer.deserialize(&corrupted_payload).unwrap_err();
    assert_eq!(
        corrupted_error.kind(),
        SerializationErrorKind::MalformedInput
    );

    let truncated_payload = payload_with_bytes(&payload, payload.bytes()[..8].to_vec());
    let truncated_error = serializer.deserialize(&truncated_payload).unwrap_err();
    assert_eq!(
        truncated_error.kind(),
        SerializationErrorKind::MalformedInput
    );
    assert!(!format!("{corrupted_error:?}\n{truncated_error:?}").contains("cache-entry"));
}

#[test]
fn empty_and_multiple_datum_containers_are_rejected() {
    let serializer = AvroSerializer::<AccountV1>::new(schema(V1_SCHEMA)).unwrap();
    let writer_schema = serializer.writer_schema().clone();
    let baseline = serializer.serialize(&v1_value()).unwrap();

    let empty_bytes = Writer::with_codec(&writer_schema, Vec::new(), Codec::Null)
        .into_inner()
        .unwrap();
    let empty_error = serializer
        .deserialize(&payload_with_bytes(&baseline, empty_bytes))
        .unwrap_err();
    assert_eq!(empty_error.kind(), SerializationErrorKind::MalformedInput);

    let mut writer = Writer::with_codec(&writer_schema, Vec::new(), Codec::Null);
    writer.append_ser(v1_value()).unwrap();
    writer.append_ser(v1_value()).unwrap();
    let multiple_bytes = writer.into_inner().unwrap();
    let multiple_error = serializer
        .deserialize(&payload_with_bytes(&baseline, multiple_bytes))
        .unwrap_err();
    assert_eq!(
        multiple_error.kind(),
        SerializationErrorKind::MalformedInput
    );
}

#[test]
fn metadata_and_size_limits_are_checked_before_decode() {
    let serializer = AvroSerializer::<AccountV1>::new(schema(V1_SCHEMA)).unwrap();
    let payload = serializer.serialize(&v1_value()).unwrap();
    let wrong_format = PayloadMetadata::new(
        SerializationFormat::new("binary").unwrap(),
        payload.metadata().content_type().clone(),
        payload.metadata().version(),
        payload.metadata().trust_profile(),
        payload.metadata().adapter_id().clone(),
        payload.metadata().payload_size(),
    );
    let wrong_payload =
        bluetape_rs_serialization::SerializedPayload::new(payload.bytes().to_vec(), wrong_format)
            .unwrap();
    assert_eq!(
        serializer.deserialize(&wrong_payload).unwrap_err().kind(),
        SerializationErrorKind::FormatMismatch
    );

    let config = AvroSerializer::<AccountV1>::default_config()
        .unwrap()
        .with_max_payload_size(1)
        .unwrap();
    let limited =
        AvroSerializer::<AccountV1>::with_config(config, schema(V1_SCHEMA), schema(V1_SCHEMA))
            .unwrap();
    assert_eq!(
        limited.serialize(&v1_value()).unwrap_err().kind(),
        SerializationErrorKind::PayloadSizeLimitExceeded
    );
}

#[test]
fn unsafe_legacy_profile_is_rejected() {
    let config = AvroSerializer::<AccountV1>::default_config()
        .unwrap()
        .with_unsafe_legacy_compatibility_for_migration();
    let error =
        AvroSerializer::<AccountV1>::with_config(config, schema(V1_SCHEMA), schema(V1_SCHEMA))
            .unwrap_err();

    assert_eq!(error.kind(), SerializationErrorKind::InvalidConfig);
}

fn payload_with_bytes(
    payload: &bluetape_rs_serialization::SerializedPayload,
    bytes: Vec<u8>,
) -> bluetape_rs_serialization::SerializedPayload {
    let metadata = PayloadMetadata::new(
        payload.metadata().format().clone(),
        ContentType::new("application/avro").unwrap(),
        payload.metadata().version(),
        payload.metadata().trust_profile(),
        payload.metadata().adapter_id().clone(),
        bytes.len(),
    );
    bluetape_rs_serialization::SerializedPayload::new(bytes, metadata).unwrap()
}
