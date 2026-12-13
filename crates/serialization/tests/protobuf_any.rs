#![cfg(feature = "protobuf-any")]

use bluetape_rs_serialization::{ProtobufAnySerializer, SerializationErrorKind, SerializedPayload};
use prost::{Message, Name};

#[derive(Clone, PartialEq, Message)]
struct AccountProfile {
    #[prost(uint64, tag = "1")]
    id: u64,
    #[prost(string, tag = "2")]
    name: String,
}

impl Name for AccountProfile {
    const NAME: &'static str = "bluetape.cache.AccountProfile";
    const PACKAGE: &'static str = "bluetape.cache";

    fn type_url() -> String {
        "type.googleapis.com/bluetape.cache.AccountProfile".to_owned()
    }
}

#[derive(Clone, PartialEq, Message)]
struct OtherNamedTarget {
    #[prost(uint64, tag = "1")]
    id: u64,
}

impl Name for OtherNamedTarget {
    const NAME: &'static str = "bluetape.cache.OtherNamedTarget";
    const PACKAGE: &'static str = "bluetape.cache";

    fn type_url() -> String {
        "type.googleapis.com/bluetape.cache.OtherNamedTarget".to_owned()
    }
}

fn payload_for_any<T>(serializer: &ProtobufAnySerializer<T>, bytes: Vec<u8>) -> SerializedPayload {
    let metadata = serializer.config().metadata_for_size(bytes.len()).unwrap();
    SerializedPayload::new(bytes, metadata).unwrap()
}

#[test]
fn any_round_trip_checks_exact_target_url() {
    let serializer = ProtobufAnySerializer::<AccountProfile>::new_default().unwrap();
    let value = AccountProfile {
        id: 42,
        name: "cache-entry".to_owned(),
    };
    let payload = serializer.serialize_message(&value).unwrap();
    assert_eq!(serializer.deserialize_message(&payload).unwrap(), value);
    assert_eq!(
        AccountProfile::type_url(),
        "type.googleapis.com/bluetape.cache.AccountProfile"
    );
}

#[test]
fn any_rejects_wrong_type_url_without_payload_or_url_leak() {
    let serializer = ProtobufAnySerializer::<AccountProfile>::new_default().unwrap();
    let wrong = prost_types::Any {
        type_url: "type.googleapis.com/other.Type".to_owned(),
        value: vec![0x08, 0x2a],
    };
    let payload = payload_for_any(&serializer, wrong.encode_to_vec());
    let error = serializer.deserialize_message(&payload).unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
    assert!(error.to_string().contains("protobuf Any type URL mismatch"));
    assert!(!format!("{error:?}").contains("other.Type"));
}

#[test]
fn any_rejects_other_name_target_even_when_wire_bytes_decode() {
    let serializer = ProtobufAnySerializer::<AccountProfile>::new_default().unwrap();
    let other = prost_types::Any {
        type_url: OtherNamedTarget::type_url(),
        value: vec![0x08, 0x2a],
    };
    let error = serializer
        .deserialize_message(&payload_for_any(&serializer, other.encode_to_vec()))
        .unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
}

#[test]
fn any_constructor_uses_distinct_prost_any_adapter_id() {
    let serializer = ProtobufAnySerializer::<AccountProfile>::new_default().unwrap();
    assert_eq!(serializer.config().adapter_id().as_str(), "prost-any");
}
