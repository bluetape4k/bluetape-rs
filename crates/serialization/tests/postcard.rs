#![cfg(feature = "postcard")]

use bluetape_rs_serialization::{
    AdapterId, DEFAULT_MAX_PAYLOAD_SIZE, Deserializer, PayloadMetadata, PayloadVersion,
    PostcardSerializer, SerializationConfig, SerializationErrorKind, SerializationFormat,
    SerializationOperation, SerializationTrustProfile, SerializedPayload, Serializer,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{error::Error, fmt::Debug};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Account {
    id: String,
    flags: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Status {
    Ready,
    Failed { code: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Empty;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct OtherTarget {
    marker: bool,
}

fn canonical_config() -> SerializationConfig {
    SerializationConfig::new(
        SerializationFormat::new("postcard").unwrap(),
        AdapterId::new("postcard").unwrap(),
    )
    .unwrap()
}

fn payload_for<T>(serializer: &PostcardSerializer<T>, bytes: Vec<u8>) -> SerializedPayload {
    let metadata = serializer.config().metadata_for_size(bytes.len()).unwrap();
    SerializedPayload::new(bytes, metadata).unwrap()
}

fn assert_malformed<T>(bytes: Vec<u8>)
where
    T: DeserializeOwned + Debug,
{
    let serializer = PostcardSerializer::<T>::new_default().unwrap();
    let error = serializer
        .deserialize(&payload_for(&serializer, bytes))
        .unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
    assert_eq!(error.operation(), Some(SerializationOperation::Deserialize));
    assert!(!error.to_string().contains("payload bytes"));
}

#[test]
fn new_default_uses_postcard_v1_safe_defaults() {
    let serializer = PostcardSerializer::<Account>::new_default().unwrap();

    assert_eq!(serializer.config().format().as_str(), "postcard");
    assert_eq!(
        serializer.config().content_type().as_str(),
        "application/octet-stream"
    );
    assert_eq!(serializer.config().version().get(), 1);
    assert_eq!(
        serializer.config().trust_profile(),
        SerializationTrustProfile::StaticallyTyped
    );
    assert_eq!(serializer.config().adapter_id().as_str(), "postcard");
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
        PostcardSerializer::<Account>::new(config).unwrap();
    }
}

#[test]
fn new_rejects_wrong_format_adapter_version_and_trust_profile() {
    let wrong_format = SerializationConfig::new(
        SerializationFormat::new("binary").unwrap(),
        AdapterId::new("postcard").unwrap(),
    )
    .unwrap();
    assert_eq!(
        PostcardSerializer::<Account>::new(wrong_format)
            .unwrap_err()
            .kind(),
        SerializationErrorKind::InvalidConfig
    );

    let wrong_adapter = SerializationConfig::new(
        SerializationFormat::new("postcard").unwrap(),
        AdapterId::new("postcard.other").unwrap(),
    )
    .unwrap();
    assert_eq!(
        PostcardSerializer::<Account>::new(wrong_adapter)
            .unwrap_err()
            .kind(),
        SerializationErrorKind::InvalidConfig
    );

    let wrong_version = canonical_config().with_version(PayloadVersion::new(2).unwrap());
    assert_eq!(
        PostcardSerializer::<Account>::new(wrong_version)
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
            PostcardSerializer::<Account>::new(config)
                .unwrap_err()
                .kind(),
            SerializationErrorKind::InvalidConfig
        );
    }
}

#[test]
fn direct_feature_exposes_postcard_serializer() {
    let _: PostcardSerializer<u32> = PostcardSerializer::new_default().unwrap();
}

#[test]
fn round_trips_struct_enum_and_bytes() {
    let account_serializer = PostcardSerializer::<Account>::new_default().unwrap();
    let account = Account {
        id: "acct-111".to_owned(),
        flags: vec![0, 1, 255],
    };
    let account_payload = account_serializer.serialize(&account).unwrap();
    assert_eq!(
        account_serializer.deserialize(&account_payload).unwrap(),
        account
    );

    let status_serializer = PostcardSerializer::<Status>::new_default().unwrap();
    for status in [Status::Ready, Status::Failed { code: 503 }] {
        let payload = status_serializer.serialize(&status).unwrap();
        assert_eq!(status_serializer.deserialize(&payload).unwrap(), status);
    }

    let bytes_serializer = PostcardSerializer::<Vec<u8>>::new_default().unwrap();
    let bytes = vec![0, 1, 2, 255];
    let payload = bytes_serializer.serialize(&bytes).unwrap();
    assert_eq!(bytes_serializer.deserialize(&payload).unwrap(), bytes);
}

#[test]
fn round_trips_small_medium_and_exact_limit_payloads() {
    let serializer = PostcardSerializer::<Vec<u8>>::new_default().unwrap();
    for value in [vec![], vec![7; 32], vec![9; 4096]] {
        let payload = serializer.serialize(&value).unwrap();
        assert_eq!(serializer.deserialize(&payload).unwrap(), value);
    }

    let value = vec![3; 128];
    let encoded = postcard::to_allocvec(&value).unwrap();
    let config = canonical_config()
        .with_max_payload_size(encoded.len())
        .unwrap();
    let exact_serializer = PostcardSerializer::<Vec<u8>>::new(config).unwrap();
    let payload = exact_serializer.serialize(&value).unwrap();
    assert_eq!(payload.metadata().payload_size(), encoded.len());
    assert_eq!(
        payload.metadata().payload_size(),
        exact_serializer.config().max_payload_size()
    );
}

#[test]
fn decode_rejects_truncated_bad_varint_invalid_utf8_enum_and_option() {
    assert_malformed::<u32>(vec![]);
    assert_malformed::<u32>(vec![0x80]);
    assert_malformed::<u64>(vec![0x80; 10]);
    assert_malformed::<String>(vec![0x01, 0xff]);
    assert_malformed::<Status>(vec![0x02]);
    assert_malformed::<Option<u8>>(vec![0x02]);
}

#[test]
fn decode_rejects_trailing_bytes_fail_closed() {
    let serializer = PostcardSerializer::<u32>::new_default().unwrap();
    let mut bytes = postcard::to_allocvec(&42u32).unwrap();
    bytes.push(0);
    let error = serializer
        .deserialize(&payload_for(&serializer, bytes))
        .unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
    assert!(error.to_string().contains("malformed serialization"));
}

#[test]
fn unit_round_trip_accepts_empty_encoding() {
    let empty_serializer = PostcardSerializer::<Empty>::new_default().unwrap();
    let empty_payload = empty_serializer.serialize(&Empty).unwrap();
    assert!(empty_payload.bytes().is_empty());
    assert_eq!(empty_serializer.deserialize(&empty_payload).unwrap(), Empty);

    let unit_serializer = PostcardSerializer::<()>::new_default().unwrap();
    let unit_payload = unit_serializer.serialize(&()).unwrap();
    assert!(unit_payload.bytes().is_empty());
    assert_eq!(unit_serializer.deserialize(&unit_payload).unwrap(), ());
}

#[test]
fn ordinary_target_rejects_empty_input_as_malformed() {
    assert_malformed::<u32>(vec![]);
}

#[test]
fn decode_validates_metadata_before_postcard() {
    let serializer = PostcardSerializer::<u32>::new_default().unwrap();
    let wrong_format_metadata = PayloadMetadata::new(
        SerializationFormat::new("binary").unwrap(),
        serializer.config().content_type().clone(),
        serializer.config().version(),
        serializer.config().trust_profile(),
        serializer.config().adapter_id().clone(),
        0,
    );
    let wrong_format_payload = SerializedPayload::new(vec![], wrong_format_metadata).unwrap();
    assert_eq!(
        serializer
            .deserialize(&wrong_format_payload)
            .unwrap_err()
            .kind(),
        SerializationErrorKind::FormatMismatch
    );

    let limited_serializer =
        PostcardSerializer::<u32>::new(canonical_config().with_max_payload_size(1).unwrap())
            .unwrap();
    let oversized_metadata = PayloadMetadata::new(
        limited_serializer.config().format().clone(),
        limited_serializer.config().content_type().clone(),
        limited_serializer.config().version(),
        limited_serializer.config().trust_profile(),
        limited_serializer.config().adapter_id().clone(),
        2,
    );
    let oversized_payload = SerializedPayload::new(vec![0x80, 0x80], oversized_metadata).unwrap();
    assert_eq!(
        limited_serializer
            .deserialize(&oversized_payload)
            .unwrap_err()
            .kind(),
        SerializationErrorKind::PayloadSizeLimitExceeded
    );
}

#[test]
fn decode_rejects_version_zero_and_version_two_metadata() {
    assert!(PayloadVersion::new(0).is_err());

    let serializer = PostcardSerializer::<u32>::new_default().unwrap();
    let version_two_metadata = PayloadMetadata::new(
        serializer.config().format().clone(),
        serializer.config().content_type().clone(),
        PayloadVersion::new(2).unwrap(),
        serializer.config().trust_profile(),
        serializer.config().adapter_id().clone(),
        0,
    );
    let version_two_payload = SerializedPayload::new(vec![], version_two_metadata).unwrap();
    assert_eq!(
        serializer
            .deserialize(&version_two_payload)
            .unwrap_err()
            .kind(),
        SerializationErrorKind::UnsupportedVersion
    );
}

#[test]
fn decode_rejects_metadata_size_limit_before_adapter_decode() {
    let serializer =
        PostcardSerializer::<u32>::new(canonical_config().with_max_payload_size(1).unwrap())
            .unwrap();
    let metadata = PayloadMetadata::new(
        serializer.config().format().clone(),
        serializer.config().content_type().clone(),
        serializer.config().version(),
        serializer.config().trust_profile(),
        serializer.config().adapter_id().clone(),
        2,
    );
    let payload = SerializedPayload::new(vec![0x80, 0x80], metadata).unwrap();
    let error = serializer.deserialize(&payload).unwrap_err();
    assert_eq!(
        error.kind(),
        SerializationErrorKind::PayloadSizeLimitExceeded
    );
    assert_eq!(error.operation(), Some(SerializationOperation::Deserialize));
}

#[test]
fn serialized_payload_size_mismatch_is_invalid_metadata() {
    let serializer = PostcardSerializer::<u32>::new_default().unwrap();
    let metadata = serializer.config().metadata_for_size(2).unwrap();
    let error = SerializedPayload::new(vec![0], metadata).unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::InvalidMetadata);
}

#[test]
fn oversized_encode_is_rejected_after_to_allocvec() {
    let serializer =
        PostcardSerializer::<Vec<u8>>::new(canonical_config().with_max_payload_size(1).unwrap())
            .unwrap();
    let error = serializer.serialize(&vec![1, 2, 3]).unwrap_err();
    assert_eq!(
        error.kind(),
        SerializationErrorKind::PayloadSizeLimitExceeded
    );
    assert_eq!(error.operation(), Some(SerializationOperation::Serialize));
}

#[derive(Debug)]
struct SecretSerialize;

impl Serialize for SecretSerialize {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        Err(serde::ser::Error::custom("SECRET_PAYLOAD_MARKER"))
    }
}

#[test]
fn adapter_errors_do_not_expose_payload_bytes() {
    let serializer = PostcardSerializer::<SecretSerialize>::new_default().unwrap();
    let error = serializer.serialize(&SecretSerialize).unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::AdapterFailure);
    assert!(!error.to_string().contains("SECRET_PAYLOAD_MARKER"));
    assert!(!format!("{error:?}").contains("SECRET_PAYLOAD_MARKER"));
    assert_eq!(
        error.source().map(ToString::to_string).unwrap_or_default(),
        "adapter source redacted"
    );
}

#[test]
fn incompatible_target_type_is_malformed_without_dynamic_dispatch() {
    let account_serializer = PostcardSerializer::<Account>::new_default().unwrap();
    let account = Account {
        id: "acct-111".to_owned(),
        flags: vec![1, 2, 3],
    };
    let account_payload = account_serializer.serialize(&account).unwrap();

    let other_serializer = PostcardSerializer::<OtherTarget>::new_default().unwrap();
    let error = other_serializer.deserialize(&account_payload).unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
}

#[test]
fn trusted_internal_and_statically_typed_are_the_only_allowed_profiles() {
    for trust_profile in [
        SerializationTrustProfile::TrustedInternal,
        SerializationTrustProfile::StaticallyTyped,
    ] {
        let config = canonical_config()
            .with_trust_profile(trust_profile)
            .unwrap();
        assert!(PostcardSerializer::<Account>::new(config).is_ok());
    }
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
        assert!(PostcardSerializer::<Account>::new(config).is_err());
    }
}
