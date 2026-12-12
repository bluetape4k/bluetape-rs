#![cfg(all(feature = "postcard", feature = "test-support"))]

use bluetape_rs_serialization::test_support::{
    assert_cache_payload_boundary, assert_deserialize_error, assert_error_kind, assert_malformed,
    assert_round_trip,
};
use bluetape_rs_serialization::{
    PayloadMetadata, PayloadVersion, PostcardSerializer, SerializationErrorKind,
    SerializationFormat, SerializedPayload, Serializer,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct CacheEntry {
    key: String,
    nested: NestedEntry,
    optional: Option<String>,
    values: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct NestedEntry {
    label: String,
    enabled: bool,
}

fn serializer<T>() -> PostcardSerializer<T> {
    PostcardSerializer::new_default().unwrap()
}

fn payload_for<T>(serializer: &PostcardSerializer<T>, bytes: Vec<u8>) -> SerializedPayload {
    let metadata = serializer.config().metadata_for_size(bytes.len()).unwrap();
    SerializedPayload::new(bytes, metadata).unwrap()
}

#[test]
fn round_trip_helper_covers_plain_serde_nested_unicode_optional_and_large_values() {
    let entry_serializer = serializer::<CacheEntry>();
    let entry = CacheEntry {
        key: "캐시/🦀/entry".to_owned(),
        nested: NestedEntry {
            label: "nested-value".to_owned(),
            enabled: true,
        },
        optional: Some("present".to_owned()),
        values: vec![7; 4096],
    };

    let payload = assert_round_trip(&entry_serializer, &entry);
    assert_cache_payload_boundary(&payload, entry_serializer.config().max_payload_size());

    let empty_serializer = serializer::<Option<String>>();
    let empty_payload = assert_round_trip(&empty_serializer, &None);
    assert_cache_payload_boundary(&empty_payload, empty_serializer.config().max_payload_size());
}

#[test]
fn failure_helpers_cover_malformed_type_and_metadata_mismatch_paths() {
    let malformed_serializer = serializer::<u32>();
    let malformed = payload_for(&malformed_serializer, vec![0x80]);
    let malformed_error = assert_malformed(&malformed_serializer, &malformed);
    assert_eq!(
        malformed_error.kind(),
        SerializationErrorKind::MalformedInput
    );

    let entry_serializer = serializer::<CacheEntry>();
    let other_serializer = serializer::<String>();
    let entry = CacheEntry {
        key: "entry".to_owned(),
        nested: NestedEntry {
            label: "nested".to_owned(),
            enabled: false,
        },
        optional: None,
        values: vec![1, 2, 3],
    };
    let entry_payload = entry_serializer.serialize(&entry).unwrap();
    let type_error = assert_malformed(&other_serializer, &entry_payload);
    assert_eq!(type_error.kind(), SerializationErrorKind::MalformedInput);

    let wrong_format_metadata = PayloadMetadata::new(
        SerializationFormat::new("binary").unwrap(),
        entry_payload.metadata().content_type().clone(),
        entry_payload.metadata().version(),
        entry_payload.metadata().trust_profile(),
        entry_payload.metadata().adapter_id().clone(),
        entry_payload.metadata().payload_size(),
    );
    let wrong_format =
        SerializedPayload::new(entry_payload.bytes().to_vec(), wrong_format_metadata).unwrap();
    let metadata_error = assert_deserialize_error(
        &entry_serializer,
        &wrong_format,
        SerializationErrorKind::FormatMismatch,
    );
    assert_eq!(
        metadata_error.kind(),
        SerializationErrorKind::FormatMismatch
    );

    let wrong_version_metadata = PayloadMetadata::new(
        entry_payload.metadata().format().clone(),
        entry_payload.metadata().content_type().clone(),
        PayloadVersion::new(2).unwrap(),
        entry_payload.metadata().trust_profile(),
        entry_payload.metadata().adapter_id().clone(),
        entry_payload.metadata().payload_size(),
    );
    let wrong_version =
        SerializedPayload::new(entry_payload.bytes().to_vec(), wrong_version_metadata).unwrap();
    let version_error = assert_deserialize_error(
        &entry_serializer,
        &wrong_version,
        SerializationErrorKind::UnsupportedVersion,
    );
    assert_eq!(
        version_error.kind(),
        SerializationErrorKind::UnsupportedVersion
    );

    let invalid_metadata = SerializedPayload::new(
        vec![1],
        entry_serializer.config().metadata_for_size(2).unwrap(),
    );
    let invalid_metadata_error =
        assert_error_kind(invalid_metadata, SerializationErrorKind::InvalidMetadata);
    assert_eq!(
        invalid_metadata_error.kind(),
        SerializationErrorKind::InvalidMetadata
    );
}

#[test]
fn cache_boundary_helper_accepts_empty_payload_and_rejects_oversized_limit() {
    let serializer = serializer::<()>();
    let payload = serializer.serialize(&()).unwrap();
    assert!(payload.bytes().is_empty());
    assert_cache_payload_boundary(&payload, serializer.config().max_payload_size());

    let result = std::panic::catch_unwind(|| assert_cache_payload_boundary(&payload, 0));
    assert!(result.is_err());
}
