use crate::{
    AdapterId, ContentType, Deserializer, PayloadMetadataPolicy, SerializationConfig,
    SerializationError, SerializationFormat, SerializationOperation, SerializationTrustProfile,
    SerializedPayload, Serializer,
};
use serde::{Serialize, de::DeserializeOwned};
use std::marker::PhantomData;

const FORMAT_ID: &str = "json";
const CONTENT_TYPE: &str = "application/json";
const ADAPTER_ID: &str = "serde_json";
const ENVELOPE_VERSION: u16 = 1;

/// Cache payload를 위한 typed JSON serializer와 deserializer입니다.
///
/// `json` feature에서만 제공되며 Serde type `T`는 컴파일 시점에 고정됩니다.
/// JSON bytes는 [`SerializedPayload`]에 metadata와 함께 저장됩니다. 이
/// adapter는 cache, namespace, migration, eviction, fallback을 관리하지
/// 않습니다. Caller는 type schema별 `json-v1-<type-schema>` namespace를
/// 선택하고 schema 또는 envelope 계약이 달라질 때 namespace와 rollback을
/// 관리해야 합니다.
///
/// `new_default`는 `json`, `application/json`, `serde_json`, envelope version
/// `1`, [`SerializationTrustProfile::StaticallyTyped`], 16 MiB 결과 제한을
/// 사용합니다. 이 크기 제한은 최종 bytes/string 결과에 적용되며 intermediate
/// allocation, decode된 object 크기, CPU, parser depth의 hard bound가 아닙니다.
/// `TrustedInternal`도 명시적으로 선택할 수 있지만 변조 방지나 인증을 제공하지
/// 않습니다.
///
/// # Examples
///
/// ```
/// use bluetape_rs_serialization::{Deserializer, JsonSerializer, Serializer};
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Debug, PartialEq, Serialize, Deserialize)]
/// struct Account {
///     id: String,
/// }
///
/// let serializer = JsonSerializer::<Account>::new_default()?;
/// let account = Account { id: "acct-110".to_owned() };
/// let payload = serializer.serialize(&account)?;
/// assert_eq!(serializer.deserialize(&payload)?, account);
///
/// let compact = serializer.serialize_to_string(&account)?;
/// assert_eq!(compact, r#"{"id":"acct-110"}"#);
/// assert_eq!(serializer.deserialize_unenveloped_from_str(&compact)?, account);
/// # Ok::<(), bluetape_rs_serialization::SerializationError>(())
/// ```
///
/// ```rust,compile_fail
/// use bluetape_rs_serialization::{Deserializer, JsonSerializer};
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Serialize, Deserialize)]
/// struct Source;
/// #[derive(Serialize, Deserialize)]
/// struct Other;
///
/// fn requires_other<D: Deserializer<Other>>(_: &D) {}
///
/// let serializer = JsonSerializer::<Source>::new_default().unwrap();
/// requires_other(&serializer);
/// ```
#[derive(Debug, Clone)]
pub struct JsonSerializer<T> {
    config: SerializationConfig,
    marker: PhantomData<fn() -> T>,
}

impl<T> JsonSerializer<T> {
    /// Canonical JSON adapter 설정을 반환합니다.
    ///
    /// Format은 `json`, content type은 `application/json`, adapter ID는
    /// `serde_json`, envelope version은 `1`, trust profile은
    /// `StaticallyTyped`, 결과 제한은 16 MiB입니다. Custom size 또는 trust
    /// profile은 이 설정에서 시작합니다.
    ///
    /// # Errors
    ///
    /// Canonical metadata token을 만들 수 없으면 [`SerializationError`]를
    /// 반환합니다. 이 token은 유효한 상수입니다.
    pub fn default_config() -> Result<SerializationConfig, SerializationError> {
        Ok(SerializationConfig::new(
            SerializationFormat::new(FORMAT_ID)?,
            AdapterId::new(ADAPTER_ID)?,
        )?
        .with_content_type(ContentType::new(CONTENT_TYPE)?))
    }

    /// Canonical JSON 설정으로 adapter를 생성합니다.
    ///
    /// # Errors
    ///
    /// Canonical 설정을 만들 수 없으면 [`SerializationError`]를 반환합니다.
    pub fn new_default() -> Result<Self, SerializationError> {
        Self::new(Self::default_config()?)
    }

    /// 명시한 설정에서 JSON adapter를 생성합니다.
    ///
    /// Format `json`, content type `application/json`, adapter ID `serde_json`,
    /// envelope version `1`과 `TrustedInternal` 또는 `StaticallyTyped` trust
    /// profile만 허용합니다. [`SerializationConfig::new`]의 기본 content type은
    /// `application/octet-stream`이므로 [`Self::default_config`]에서 시작해
    /// size 또는 trust profile만 바꾸는 방법을 권장합니다.
    ///
    /// # Errors
    ///
    /// Canonical 값과 다르거나 지원하지 않는 설정이면
    /// [`SerializationError::InvalidConfig`]를 반환합니다.
    pub fn new(config: SerializationConfig) -> Result<Self, SerializationError> {
        if config.format().as_str() != FORMAT_ID {
            return Err(SerializationError::invalid_config(
                "format",
                "JSON adapter requires format json",
            ));
        }
        if config.content_type().as_str() != CONTENT_TYPE {
            return Err(SerializationError::invalid_config(
                "content_type",
                "JSON adapter requires content type application/json",
            ));
        }
        if config.adapter_id().as_str() != ADAPTER_ID {
            return Err(SerializationError::invalid_config(
                "adapter_id",
                "JSON adapter requires adapter id serde_json",
            ));
        }
        if config.version().get() != ENVELOPE_VERSION {
            return Err(SerializationError::invalid_config(
                "version",
                "JSON adapter supports envelope version 1",
            ));
        }
        if !matches!(
            config.trust_profile(),
            SerializationTrustProfile::TrustedInternal | SerializationTrustProfile::StaticallyTyped
        ) {
            return Err(SerializationError::invalid_config(
                "trust_profile",
                "JSON adapter requires trusted_internal or statically_typed",
            ));
        }
        Ok(Self {
            config,
            marker: PhantomData,
        })
    }

    /// `T`를 compact JSON 문자열로 직렬화합니다.
    ///
    /// 반환값은 metadata envelope가 없는 inspection용 문자열입니다. UTF-8 byte
    /// 길이는 직렬화 후 결과 제한과 비교합니다. 제한 초과는 `Serialize`
    /// operation의 [`crate::SerializationErrorKind::PayloadSizeLimitExceeded`]입니다.
    /// 이 사후 제한은 serializer의 intermediate allocation이나 실행 시간을
    /// 제한하지 않습니다. 반환 문자열에는 민감한 값이나 terminal control
    /// character가 포함될 수 있습니다. Log에 남기거나 terminal에 표시하기 전
    /// caller가 redaction 또는 escaping을 적용해야 하며 이 library는 자동으로
    /// log를 남기지 않습니다.
    ///
    /// # Errors
    ///
    /// Serde 직렬화 실패는 payload를 감춘
    /// [`crate::SerializationErrorKind::AdapterFailure`], 결과 제한 초과는
    /// [`crate::SerializationErrorKind::PayloadSizeLimitExceeded`]로 반환합니다.
    pub fn serialize_to_string(&self, value: &T) -> Result<String, SerializationError>
    where
        T: Serialize,
    {
        let json = serde_json::to_string(value).map_err(|error| {
            SerializationError::redacted_adapter_failure(
                self.config.adapter_id().clone(),
                SerializationOperation::Serialize,
                error,
            )
        })?;
        let size = json.len();
        if size > self.config.max_payload_size() {
            return Err(SerializationError::payload_size_limit_exceeded(
                SerializationOperation::Serialize,
                self.config.max_payload_size(),
                size,
            ));
        }
        Ok(json)
    }

    /// Metadata envelope가 없는 JSON 문자열을 `T`로 역직렬화합니다.
    ///
    /// Parser보다 먼저 입력의 UTF-8 byte 길이를 결과 제한과 비교합니다. 이
    /// helper는 cache envelope 검증, metadata 확인, namespace 선택을 수행하지
    /// 않습니다. 입력 또는 parser 실패를 cache hit/miss 정책으로 해석하지
    /// 않습니다. 입력에는 민감한 값이나 terminal control character가 포함될 수
    /// 있으므로 log 또는 terminal 출력 전에 caller가 redaction 또는 escaping을
    /// 적용해야 합니다. 이 library는 자동으로 log를 남기지 않습니다.
    ///
    /// # Errors
    ///
    /// 입력 제한 초과는 `Deserialize` operation의
    /// [`crate::SerializationErrorKind::PayloadSizeLimitExceeded`]입니다. JSON syntax,
    /// data, EOF 오류는 payload-free [`crate::SerializationErrorKind::MalformedInput`]
    /// 또는 redacted [`crate::SerializationErrorKind::AdapterFailure`]로 반환합니다.
    pub fn deserialize_unenveloped_from_str(&self, input: &str) -> Result<T, SerializationError>
    where
        T: DeserializeOwned,
    {
        let size = input.len();
        if size > self.config.max_payload_size() {
            return Err(SerializationError::payload_size_limit_exceeded(
                SerializationOperation::Deserialize,
                self.config.max_payload_size(),
                size,
            ));
        }
        serde_json::from_str(input).map_err(|error| self.decode_error(error))
    }

    /// Adapter가 사용하는 immutable 설정을 반환합니다.
    #[must_use]
    pub fn config(&self) -> &SerializationConfig {
        &self.config
    }

    fn decode_error(&self, error: serde_json::Error) -> SerializationError {
        let reason = match error.classify() {
            serde_json::error::Category::Syntax => "json syntax is invalid",
            serde_json::error::Category::Data => "json data is invalid",
            serde_json::error::Category::Eof => "json input is truncated",
            serde_json::error::Category::Io => {
                return SerializationError::redacted_adapter_failure(
                    self.config.adapter_id().clone(),
                    SerializationOperation::Deserialize,
                    error,
                );
            }
        };
        SerializationError::malformed_input(
            SerializationOperation::Deserialize,
            self.config.adapter_id().clone(),
            reason,
        )
    }
}

impl<T> Serializer<T> for JsonSerializer<T>
where
    T: Serialize,
{
    fn serialize(&self, value: &T) -> Result<SerializedPayload, SerializationError> {
        let bytes = serde_json::to_vec(value).map_err(|error| {
            SerializationError::redacted_adapter_failure(
                self.config.adapter_id().clone(),
                SerializationOperation::Serialize,
                error,
            )
        })?;
        let metadata = self.config.metadata_for_size(bytes.len())?;
        SerializedPayload::new(bytes, metadata)
    }
}

impl<T> Deserializer<T> for JsonSerializer<T>
where
    T: DeserializeOwned,
{
    fn deserialize(&self, payload: &SerializedPayload) -> Result<T, SerializationError> {
        self.expected_metadata().validate(payload.metadata())?;
        std::str::from_utf8(payload.bytes()).map_err(|_| {
            SerializationError::malformed_input(
                SerializationOperation::Deserialize,
                self.config.adapter_id().clone(),
                "invalid UTF-8",
            )
        })?;
        serde_json::from_slice(payload.bytes()).map_err(|error| self.decode_error(error))
    }

    fn expected_metadata(&self) -> PayloadMetadataPolicy {
        self.config.metadata_policy()
    }
}
