#![cfg(feature = "protobuf")]

use bluetape_rs_serialization::{
    AdapterId, ContentType, DEFAULT_MAX_PAYLOAD_SIZE, PayloadMetadata, ProtobufSerializer,
    SerializationConfig, SerializationErrorKind, SerializationFormat, SerializationOperation,
    SerializationTrustProfile, SerializedPayload,
};
use prost::Message;
use std::error::Error;

#[derive(Clone, PartialEq, Message)]
struct AccountProfile {
    #[prost(uint64, tag = "1")]
    id: u64,
    #[prost(string, tag = "2")]
    name: String,
}

#[derive(Clone, PartialEq, Message)]
struct OtherTarget {
    #[prost(string, tag = "1")]
    marker: String,
}

fn canonical_config() -> SerializationConfig {
    SerializationConfig::new(
        SerializationFormat::new("protobuf").unwrap(),
        AdapterId::new("prost").unwrap(),
    )
    .unwrap()
    .with_content_type(ContentType::new("application/protobuf").unwrap())
}

fn payload_for<T>(serializer: &ProtobufSerializer<T>, bytes: Vec<u8>) -> SerializedPayload {
    let metadata = serializer.config().metadata_for_size(bytes.len()).unwrap();
    SerializedPayload::new(bytes, metadata).unwrap()
}

fn metadata_with_format<T>(
    serializer: &ProtobufSerializer<T>,
    format: &str,
    payload_size: usize,
) -> PayloadMetadata {
    PayloadMetadata::new(
        SerializationFormat::new(format).unwrap(),
        serializer.config().content_type().clone(),
        serializer.config().version(),
        serializer.config().trust_profile(),
        serializer.config().adapter_id().clone(),
        payload_size,
    )
}

#[test]
fn new_default_uses_protobuf_v1_safe_defaults() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();

    assert_eq!(serializer.config().format().as_str(), "protobuf");
    assert_eq!(
        serializer.config().content_type().as_str(),
        "application/protobuf"
    );
    assert_eq!(serializer.config().adapter_id().as_str(), "prost");
    assert_eq!(serializer.config().version().get(), 1);
    assert_eq!(
        serializer.config().trust_profile(),
        SerializationTrustProfile::StaticallyTyped
    );
    assert_eq!(
        serializer.config().max_payload_size(),
        DEFAULT_MAX_PAYLOAD_SIZE
    );
}

#[test]
fn new_accepts_trusted_internal_and_statically_typed() {
    for trust_profile in [
        SerializationTrustProfile::TrustedInternal,
        SerializationTrustProfile::StaticallyTyped,
    ] {
        let config = canonical_config()
            .with_trust_profile(trust_profile)
            .unwrap();
        assert!(ProtobufSerializer::<AccountProfile>::new(config).is_ok());
    }
}

#[test]
fn new_rejects_wrong_format_content_adapter_version_and_trust_profile() {
    let wrong_format = SerializationConfig::new(
        SerializationFormat::new("binary").unwrap(),
        AdapterId::new("prost").unwrap(),
    )
    .unwrap()
    .with_content_type(ContentType::new("application/protobuf").unwrap());
    assert_eq!(
        ProtobufSerializer::<AccountProfile>::new(wrong_format)
            .unwrap_err()
            .kind(),
        SerializationErrorKind::InvalidConfig
    );

    let wrong_content = canonical_config().with_content_type(ContentType::octet_stream());
    assert_eq!(
        ProtobufSerializer::<AccountProfile>::new(wrong_content)
            .unwrap_err()
            .kind(),
        SerializationErrorKind::InvalidConfig
    );

    let wrong_adapter = SerializationConfig::new(
        SerializationFormat::new("protobuf").unwrap(),
        AdapterId::new("prost.other").unwrap(),
    )
    .unwrap()
    .with_content_type(ContentType::new("application/protobuf").unwrap());
    assert_eq!(
        ProtobufSerializer::<AccountProfile>::new(wrong_adapter)
            .unwrap_err()
            .kind(),
        SerializationErrorKind::InvalidConfig
    );

    let wrong_version =
        canonical_config().with_version(bluetape_rs_serialization::PayloadVersion::new(2).unwrap());
    assert_eq!(
        ProtobufSerializer::<AccountProfile>::new(wrong_version)
            .unwrap_err()
            .kind(),
        SerializationErrorKind::InvalidConfig
    );

    for trust_profile in [
        SerializationTrustProfile::AllowListedTypes,
        SerializationTrustProfile::UnsafeLegacyCompatibility,
    ] {
        let config = if trust_profile == SerializationTrustProfile::UnsafeLegacyCompatibility {
            canonical_config().with_unsafe_legacy_compatibility_for_migration()
        } else {
            canonical_config()
                .with_trust_profile(trust_profile)
                .unwrap()
        };
        assert_eq!(
            ProtobufSerializer::<AccountProfile>::new(config)
                .unwrap_err()
                .kind(),
            SerializationErrorKind::InvalidConfig
        );
    }
}

#[test]
fn constructor_does_not_require_serde_traits() {
    let _: ProtobufSerializer<AccountProfile> = ProtobufSerializer::new_default().unwrap();
}

#[test]
fn round_trips_account_profile_without_serde() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let value = AccountProfile {
        id: 42,
        name: "cache-entry".to_owned(),
    };
    let payload = serializer.serialize_message(&value).unwrap();
    assert_eq!(serializer.deserialize_message(&payload).unwrap(), value);
}

#[test]
fn decodes_known_wire_fixture_and_reencodes_without_unknown_fields() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let bytes = vec![
        0x08, 0x2a, 0x12, 0x0b, b'c', b'a', b'c', b'h', b'e', b'-', b'e', b'n', b't', b'r', b'y',
    ];
    let payload = payload_for(&serializer, bytes);
    let decoded = serializer.deserialize_message(&payload).unwrap();
    assert_eq!(decoded.name, "cache-entry");
    assert_eq!(
        serializer.serialize_message(&decoded).unwrap().bytes(),
        payload.bytes()
    );
}

#[test]
fn unknown_fields_are_skipped_and_dropped_on_reencode() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let mut bytes = serializer
        .serialize_message(&AccountProfile {
            id: 42,
            name: "cache-entry".to_owned(),
        })
        .unwrap()
        .bytes()
        .to_vec();
    bytes.extend_from_slice(&[0x18, 0x01]);
    let decoded = serializer
        .deserialize_message(&payload_for(&serializer, bytes))
        .unwrap();
    assert_eq!(decoded.id, 42);
    assert_eq!(decoded.name, "cache-entry");
    let reencoded = serializer.serialize_message(&decoded).unwrap();
    assert_eq!(
        reencoded.bytes(),
        &[
            0x08, 0x2a, 0x12, 0x0b, b'c', b'a', b'c', b'h', b'e', b'-', b'e', b'n', b't', b'r',
            b'y',
        ]
    );
}

#[test]
fn incompatible_target_is_static_and_never_dynamic_dispatch() {
    let source = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let payload = source
        .serialize_message(&AccountProfile {
            id: 42,
            name: "cache-entry".to_owned(),
        })
        .unwrap();
    let target = ProtobufSerializer::<OtherTarget>::new_default().unwrap();
    assert_eq!(
        target.deserialize_message(&payload).unwrap_err().kind(),
        SerializationErrorKind::MalformedInput
    );
}

#[test]
fn decode_rejects_truncated_and_invalid_wire_as_payload_free_malformed_input() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    for bytes in [vec![0x08], vec![0xff], vec![0x12, 0x05, b'x']] {
        let error = serializer
            .deserialize_message(&payload_for(&serializer, bytes))
            .unwrap_err();
        assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
        assert_eq!(error.operation(), Some(SerializationOperation::Deserialize));
        assert!(!error.to_string().contains("payload"));
    }
}

#[test]
fn decode_validates_metadata_and_size_before_prost_parser() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let wrong_metadata = metadata_with_format(&serializer, "binary", 1);
    let wrong_payload = SerializedPayload::new(vec![0xff], wrong_metadata).unwrap();
    assert_eq!(
        serializer
            .deserialize_message(&wrong_payload)
            .unwrap_err()
            .kind(),
        SerializationErrorKind::FormatMismatch
    );

    let limited = ProtobufSerializer::<AccountProfile>::new(
        canonical_config().with_max_payload_size(1).unwrap(),
    )
    .unwrap();
    let oversized_metadata = metadata_with_format(&limited, "protobuf", 2);
    let oversized = SerializedPayload::new(vec![0xff, 0xff], oversized_metadata).unwrap();
    assert_eq!(
        limited.deserialize_message(&oversized).unwrap_err().kind(),
        SerializationErrorKind::PayloadSizeLimitExceeded
    );
}

#[test]
fn oversized_encode_is_rejected_after_message_encoding() {
    let serializer = ProtobufSerializer::<AccountProfile>::new(
        canonical_config().with_max_payload_size(1).unwrap(),
    )
    .unwrap();
    let error = serializer
        .serialize_message(&AccountProfile {
            id: 42,
            name: "cache-entry".to_owned(),
        })
        .unwrap_err();
    assert_eq!(
        error.kind(),
        SerializationErrorKind::PayloadSizeLimitExceeded
    );
    assert_eq!(error.operation(), Some(SerializationOperation::Serialize));
}

#[test]
fn adapter_errors_do_not_expose_payload_or_decode_source() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let error = serializer
        .deserialize_message(&payload_for(
            &serializer,
            b"SECRET_PROTOBUF_PAYLOAD".to_vec(),
        ))
        .unwrap_err();
    let rendered = format!("{error}\n{error:?}");
    assert!(!rendered.contains("SECRET_PROTOBUF_PAYLOAD"));
    assert!(
        !error
            .source()
            .map(ToString::to_string)
            .unwrap_or_default()
            .contains("SECRET_PROTOBUF_PAYLOAD")
    );
}
