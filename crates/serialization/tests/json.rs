#![cfg(feature = "json")]

use bluetape_rs_serialization::{
    AdapterId, ContentType, DEFAULT_MAX_PAYLOAD_SIZE, Deserializer, JsonSerializer,
    PayloadMetadata, PayloadVersion, SerializationConfig, SerializationError,
    SerializationErrorKind, SerializationFormat, SerializationOperation, SerializationTrustProfile,
    SerializedPayload, Serializer,
};
use serde::{Deserialize, Serialize, Serializer as SerdeSerializer, ser::Error as _};
use std::{error::Error as StdError, fmt::Debug};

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

struct NotSerde;

#[derive(Debug)]
struct FailsToSerialize;

impl Serialize for FailsToSerialize {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
        S: SerdeSerializer,
    {
        Err(S::Error::custom("payload-secret-110"))
    }
}

fn config_with_tokens(format: &str, adapter_id: &str) -> SerializationConfig {
    SerializationConfig::new(
        SerializationFormat::new(format).unwrap(),
        AdapterId::new(adapter_id).unwrap(),
    )
    .unwrap()
    .with_content_type(ContentType::new("application/json").unwrap())
}

fn payload_for<T>(serializer: &JsonSerializer<T>, bytes: Vec<u8>) -> SerializedPayload {
    let config = serializer.config();
    let metadata = PayloadMetadata::new(
        config.format().clone(),
        config.content_type().clone(),
        config.version(),
        config.trust_profile(),
        config.adapter_id().clone(),
        bytes.len(),
    );
    SerializedPayload::new(bytes, metadata).unwrap()
}

fn assert_decode_error<T>(serializer: &JsonSerializer<T>, bytes: Vec<u8>, expected_reason: &str)
where
    T: serde::de::DeserializeOwned + Debug,
{
    let error = serializer
        .deserialize(&payload_for(serializer, bytes))
        .unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
    assert_eq!(error.operation(), Some(SerializationOperation::Deserialize));
    assert!(error.to_string().contains(expected_reason), "{error}");
}

fn assert_payload_redacted(error: &SerializationError, sentinel: &str) {
    let rendered = format!("{error}\n{error:?}");
    let source = StdError::source(error)
        .map(|source| format!("{source}\n{source:?}"))
        .unwrap_or_default();
    assert!(!rendered.contains(sentinel));
    assert!(!source.contains(sentinel));
}

#[test]
fn new_default_uses_json_v1_safe_defaults() {
    let serializer = JsonSerializer::<Account>::new_default().unwrap();

    assert_eq!(serializer.config().format().as_str(), "json");
    assert_eq!(
        serializer.config().content_type().as_str(),
        "application/json"
    );
    assert_eq!(serializer.config().adapter_id().as_str(), "serde_json");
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
fn constructor_does_not_require_serde_traits() {
    let _: JsonSerializer<NotSerde> = JsonSerializer::new_default().unwrap();
}

#[test]
fn default_config_is_json_and_custom_size_and_trust_profiles_are_allowed() {
    let config = JsonSerializer::<Account>::default_config().unwrap();
    assert_eq!(config.format().as_str(), "json");
    assert_eq!(config.content_type().as_str(), "application/json");
    assert_eq!(config.adapter_id().as_str(), "serde_json");
    assert_eq!(config.version().get(), 1);

    for trust_profile in [
        SerializationTrustProfile::TrustedInternal,
        SerializationTrustProfile::StaticallyTyped,
    ] {
        let config = config
            .clone()
            .with_max_payload_size(128)
            .unwrap()
            .with_trust_profile(trust_profile)
            .unwrap();
        let serializer = JsonSerializer::<Account>::new(config).unwrap();
        assert_eq!(serializer.config().max_payload_size(), 128);
        assert_eq!(serializer.config().trust_profile(), trust_profile);
    }
}

#[test]
fn new_rejects_noncanonical_format_adapter_version_and_content_type() {
    let invalid_configs = [
        SerializationConfig::new(
            SerializationFormat::new("json").unwrap(),
            AdapterId::new("serde_json").unwrap(),
        )
        .unwrap(),
        config_with_tokens("binary", "serde_json"),
        config_with_tokens("json", "serde_json.other"),
        JsonSerializer::<Account>::default_config()
            .unwrap()
            .with_version(PayloadVersion::new(2).unwrap()),
        JsonSerializer::<Account>::default_config()
            .unwrap()
            .with_content_type(ContentType::octet_stream()),
    ];

    for config in invalid_configs {
        let error = JsonSerializer::<Account>::new(config).unwrap_err();
        assert_eq!(error.kind(), SerializationErrorKind::InvalidConfig);
    }
}

#[test]
fn new_rejects_unsupported_trust_profiles() {
    for trust_profile in [
        SerializationTrustProfile::AllowListedTypes,
        SerializationTrustProfile::UnsafeLegacyCompatibility,
    ] {
        let config = if trust_profile == SerializationTrustProfile::UnsafeLegacyCompatibility {
            JsonSerializer::<Account>::default_config()
                .unwrap()
                .with_unsafe_legacy_compatibility_for_migration()
        } else {
            JsonSerializer::<Account>::default_config()
                .unwrap()
                .with_trust_profile(trust_profile)
                .unwrap()
        };
        let error = JsonSerializer::<Account>::new(config).unwrap_err();
        assert_eq!(error.kind(), SerializationErrorKind::InvalidConfig);
    }
}

#[test]
fn round_trips_struct_enum_bytes_unit_and_unicode_string() {
    let account = Account {
        id: "acct-110".to_owned(),
        flags: vec![0, 1, 255],
    };
    let account_serializer = JsonSerializer::<Account>::new_default().unwrap();
    let account_payload = account_serializer.serialize(&account).unwrap();
    assert_eq!(
        account_payload.metadata().payload_size(),
        account_payload.bytes().len()
    );
    assert_eq!(
        account_serializer.deserialize(&account_payload).unwrap(),
        account
    );

    let status_serializer = JsonSerializer::<Status>::new_default().unwrap();
    for status in [Status::Ready, Status::Failed { code: 503 }] {
        let payload = status_serializer.serialize(&status).unwrap();
        assert_eq!(status_serializer.deserialize(&payload).unwrap(), status);
    }

    let bytes_serializer = JsonSerializer::<Vec<u8>>::new_default().unwrap();
    let bytes = vec![0, 1, 2, 255];
    let payload = bytes_serializer.serialize(&bytes).unwrap();
    assert_eq!(bytes_serializer.deserialize(&payload).unwrap(), bytes);

    let unit_serializer = JsonSerializer::<()>::new_default().unwrap();
    let payload = unit_serializer.serialize(&()).unwrap();
    assert_eq!(unit_serializer.deserialize(&payload).unwrap(), ());

    let text_serializer = JsonSerializer::<String>::new_default().unwrap();
    let text = "캐시 값 🌱".to_owned();
    let payload = text_serializer.serialize(&text).unwrap();
    assert_eq!(text_serializer.deserialize(&payload).unwrap(), text);
}

#[test]
fn decode_classifies_syntax_eof_data_and_invalid_utf8() {
    let serializer = JsonSerializer::<Account>::new_default().unwrap();
    assert_decode_error(&serializer, b"{,".to_vec(), "json syntax is invalid");
    assert_decode_error(&serializer, b"{".to_vec(), "json input is truncated");
    assert_decode_error(&serializer, b"null".to_vec(), "json data is invalid");

    let string_serializer = JsonSerializer::<String>::new_default().unwrap();
    assert_decode_error(&string_serializer, vec![b'"', 0xff, b'"'], "invalid UTF-8");
}

#[test]
fn decode_allows_trailing_whitespace_and_rejects_other_trailing_input() {
    let serializer = JsonSerializer::<u32>::new_default().unwrap();
    let payload = payload_for(&serializer, b"42 \n\t".to_vec());
    assert_eq!(serializer.deserialize(&payload).unwrap(), 42);

    assert_decode_error(&serializer, b"42 true".to_vec(), "json syntax is invalid");
}

#[test]
fn decode_checks_metadata_before_parsing_malformed_bytes() {
    let serializer = JsonSerializer::<u32>::new_default().unwrap();
    let config = serializer.config();
    let metadata = PayloadMetadata::new(
        SerializationFormat::new("binary").unwrap(),
        config.content_type().clone(),
        config.version(),
        config.trust_profile(),
        config.adapter_id().clone(),
        2,
    );
    let payload = SerializedPayload::new(b"{,".to_vec(), metadata).unwrap();

    let error = serializer.deserialize(&payload).unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::FormatMismatch);
    assert_eq!(error.operation(), Some(SerializationOperation::Deserialize));
}

#[test]
fn byte_payload_size_limit_applies_to_encoded_and_decoded_bytes() {
    let exact_encoder = JsonSerializer::<String>::new(
        JsonSerializer::<String>::default_config()
            .unwrap()
            .with_max_payload_size(3)
            .unwrap(),
    )
    .unwrap();
    let payload = exact_encoder.serialize(&"a".to_owned()).unwrap();
    assert_eq!(payload.bytes(), b"\"a\"");
    assert_eq!(payload.metadata().payload_size(), 3);

    let encode_error = exact_encoder.serialize(&"ab".to_owned()).unwrap_err();
    assert_eq!(
        encode_error.kind(),
        SerializationErrorKind::PayloadSizeLimitExceeded
    );
    assert_eq!(
        encode_error.operation(),
        Some(SerializationOperation::Serialize)
    );

    let exact_decoder = JsonSerializer::<u32>::new(
        JsonSerializer::<u32>::default_config()
            .unwrap()
            .with_max_payload_size(2)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        exact_decoder
            .deserialize(&payload_for(&exact_decoder, b"42".to_vec()))
            .unwrap(),
        42
    );

    let limited_decoder = JsonSerializer::<u32>::new(
        JsonSerializer::<u32>::default_config()
            .unwrap()
            .with_max_payload_size(2)
            .unwrap(),
    )
    .unwrap();
    let decode_error = limited_decoder
        .deserialize(&payload_for(&limited_decoder, b"{,x".to_vec()))
        .unwrap_err();
    assert_eq!(
        decode_error.kind(),
        SerializationErrorKind::PayloadSizeLimitExceeded
    );
    assert_eq!(
        decode_error.operation(),
        Some(SerializationOperation::Deserialize)
    );
}

#[test]
fn adapter_errors_do_not_expose_payload_or_source_details() {
    const SENTINEL: &str = "payload-secret-110";
    let serializer = JsonSerializer::<u32>::new_default().unwrap();
    let error = serializer
        .deserialize(&payload_for(
            &serializer,
            format!("{SENTINEL} @").into_bytes(),
        ))
        .unwrap_err();
    assert_payload_redacted(&error, SENTINEL);

    let error = JsonSerializer::<FailsToSerialize>::new_default()
        .unwrap()
        .serialize(&FailsToSerialize)
        .unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::AdapterFailure);
    assert_eq!(error.operation(), Some(SerializationOperation::Serialize));
    assert_payload_redacted(&error, SENTINEL);

    let error = JsonSerializer::<FailsToSerialize>::new_default()
        .unwrap()
        .serialize_to_string(&FailsToSerialize)
        .unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::AdapterFailure);
    assert_eq!(error.operation(), Some(SerializationOperation::Serialize));
    assert_payload_redacted(&error, SENTINEL);
}

#[test]
fn deep_json_nesting_returns_a_typed_error_without_panicking() {
    let depth = 256;
    let input = format!("{}null{}", "[".repeat(depth), "]".repeat(depth));
    let serializer = JsonSerializer::<serde_json::Value>::new_default().unwrap();
    let error = serializer
        .deserialize(&payload_for(&serializer, input.into_bytes()))
        .unwrap_err();

    assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
    assert_eq!(error.operation(), Some(SerializationOperation::Deserialize));
}

#[test]
fn string_helpers_use_compact_json_without_envelope_metadata() {
    let serializer = JsonSerializer::<Account>::new_default().unwrap();
    let account = Account {
        id: "acct-110".to_owned(),
        flags: vec![1, 2],
    };
    let json = serializer.serialize_to_string(&account).unwrap();

    assert_eq!(json, r#"{"id":"acct-110","flags":[1,2]}"#);
    assert_eq!(
        serializer.deserialize_unenveloped_from_str(&json).unwrap(),
        account
    );

    let unicode = "캐시 값 🌱".to_owned();
    let json = JsonSerializer::<String>::new_default()
        .unwrap()
        .serialize_to_string(&unicode)
        .unwrap();
    assert_eq!(
        JsonSerializer::<String>::new_default()
            .unwrap()
            .deserialize_unenveloped_from_str(&json)
            .unwrap(),
        unicode
    );
}

#[test]
fn string_helpers_check_exact_and_over_limit_utf8_bytes() {
    let config = JsonSerializer::<String>::default_config()
        .unwrap()
        .with_max_payload_size(3)
        .unwrap();
    let serializer = JsonSerializer::<String>::new(config).unwrap();

    assert_eq!(
        serializer.serialize_to_string(&"a".to_owned()).unwrap(),
        "\"a\""
    );
    let serialize_error = serializer
        .serialize_to_string(&"ab".to_owned())
        .unwrap_err();
    assert_eq!(
        serialize_error.kind(),
        SerializationErrorKind::PayloadSizeLimitExceeded
    );
    assert_eq!(
        serialize_error.operation(),
        Some(SerializationOperation::Serialize)
    );

    assert_eq!(
        serializer
            .deserialize_unenveloped_from_str("\"a\"")
            .unwrap(),
        "a"
    );
    for oversized in [
        "\"ab\"",
        "\"unterminated",
        r#""\u0061\u0062\u0063""#,
        r#""\u0061\u0062\u0063"#,
    ] {
        let error = serializer
            .deserialize_unenveloped_from_str(oversized)
            .unwrap_err();
        assert_eq!(
            error.kind(),
            SerializationErrorKind::PayloadSizeLimitExceeded
        );
        assert_eq!(error.operation(), Some(SerializationOperation::Deserialize));
    }
}

#[test]
fn byte_payload_limit_counts_multibyte_json_as_utf8_bytes() {
    let serializer = JsonSerializer::<String>::new(
        JsonSerializer::<String>::default_config()
            .unwrap()
            .with_max_payload_size(4)
            .unwrap(),
    )
    .unwrap();

    let exact = serializer.serialize(&"é".to_owned()).unwrap();
    assert_eq!(exact.bytes(), "\"é\"".as_bytes());
    assert_eq!(serializer.deserialize(&exact).unwrap(), "é");

    let encode_error = serializer.serialize(&"éé".to_owned()).unwrap_err();
    assert_eq!(
        encode_error.kind(),
        SerializationErrorKind::PayloadSizeLimitExceeded
    );
    assert_eq!(
        encode_error.operation(),
        Some(SerializationOperation::Serialize)
    );

    let oversized = payload_for(&serializer, "\"éé\"".as_bytes().to_vec());
    let decode_error = serializer.deserialize(&oversized).unwrap_err();
    assert_eq!(
        decode_error.kind(),
        SerializationErrorKind::PayloadSizeLimitExceeded
    );
    assert_eq!(
        decode_error.operation(),
        Some(SerializationOperation::Deserialize)
    );
}

#[test]
fn string_decode_maps_errors_without_exposing_payload() {
    const SENTINEL: &str = "string-payload-secret";
    let serializer = JsonSerializer::<u32>::new_default().unwrap();
    let error = serializer
        .deserialize_unenveloped_from_str(&format!("{SENTINEL} @"))
        .unwrap_err();

    assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
    assert_eq!(error.operation(), Some(SerializationOperation::Deserialize));
    assert_payload_redacted(&error, SENTINEL);
}

#[test]
fn caller_action_table_tracks_error_kind_and_operation() {
    let serializer = JsonSerializer::<u32>::new_default().unwrap();
    let decode_error = serializer
        .deserialize(&payload_for(&serializer, b"{,".to_vec()))
        .unwrap_err();
    let encode_error = JsonSerializer::<FailsToSerialize>::new_default()
        .unwrap()
        .serialize(&FailsToSerialize)
        .unwrap_err();
    let inspect_error = serializer
        .deserialize_unenveloped_from_str("not-json")
        .unwrap_err();

    let observed = [
        (
            "envelope decode",
            "cache miss candidate",
            decode_error.kind(),
            decode_error.operation(),
        ),
        (
            "envelope encode",
            "preserve existing entry",
            encode_error.kind(),
            encode_error.operation(),
        ),
        (
            "unenveloped inspection",
            "no cache action",
            inspect_error.kind(),
            inspect_error.operation(),
        ),
    ];
    let expected = [
        (
            "envelope decode",
            "cache miss candidate",
            SerializationErrorKind::MalformedInput,
            Some(SerializationOperation::Deserialize),
        ),
        (
            "envelope encode",
            "preserve existing entry",
            SerializationErrorKind::AdapterFailure,
            Some(SerializationOperation::Serialize),
        ),
        (
            "unenveloped inspection",
            "no cache action",
            SerializationErrorKind::MalformedInput,
            Some(SerializationOperation::Deserialize),
        ),
    ];
    assert_eq!(observed, expected);
}
