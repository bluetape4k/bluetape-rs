# bluetape-rs-serialization

`bluetape-rs`를 위한 Rust-native cache-first serialization contract와 opt-in
Postcard, JSON, Protobuf, schema-first Avro adapter입니다.

## 사용법

의존성 범위를 작게 유지하려면 focused crate를 직접 사용합니다.

```toml
# 0.5.1 publish 전:
bluetape-rs-serialization = { git = "https://github.com/bluetape4k/bluetape-rs", package = "bluetape-rs-serialization", default-features = false, features = ["postcard"] }

# 0.5.1 publish 후:
bluetape-rs-serialization = { version = "0.5.1", default-features = false, features = ["postcard"] }

# DTO에서 Serde derive macro를 사용할 때 함께 선언:
serde = { version = "1.0", features = ["derive"] }
```

Root facade에서는 별도의 `serialization-postcard` feature를 켭니다.

```toml
# 0.5.1 publish 전:
bluetape-rs = { git = "https://github.com/bluetape4k/bluetape-rs", features = ["serialization-postcard"] }

# 0.5.1 publish 후:
bluetape-rs = { version = "0.5.1", features = ["serialization-postcard"] }
```

Feature mapping으로 crate boundary를 명시적으로 유지합니다.

| 범위 | Focused-crate feature | Root-facade feature | 계약 |
|---|---|---|---|
| Serialization contract와 metadata | *(feature 없음)* | `serialization` | Type과 policy만 제공하며 binary adapter는 선택하지 않습니다. |
| Postcard binary adapter | `postcard` | `serialization-postcard` | Cache-first `postcard` format을 명시적으로 선택합니다. |
| JSON adapter | `json` | `serialization-json` | Typed `json` format을 명시적으로 선택하며 `0.5.1` release에 포함합니다. |
| Protobuf adapter | `protobuf` | `serialization-protobuf` | Canonical `protobuf` metadata와 typed `prost::Message` target을 사용합니다. |
| Protobuf Any adapter | `protobuf-any` | `serialization-protobuf-any` | Exact `prost::Name::type_url()`을 검사하는 opt-in `google.protobuf.Any` envelope입니다. |
| Avro adapter | `avro` | `serialization-avro` | 명시적 writer/reader schema, Avro Object Container File payload, schema resolution을 사용합니다. |
| Framework-free test assertion | `test-support` | `serialization-test-support` | Test helper만 제공하며 format이나 cache policy를 선택하지 않습니다. |

JSON feature는 opt-in이며 기본으로 활성화되지 않습니다. Issue #110의
`0.5.1` adapter는 이번 stable release 범위에 포함합니다.
아래 dependency 선언은 `0.5.1` 버전이 publish된 뒤 사용할 수 있습니다.

```toml
# Focused crate
[dependencies]
bluetape-rs-serialization = { version = "0.5.1", default-features = false, features = ["json"] }
serde = { version = "1.0", features = ["derive"] }

# Root facade
bluetape-rs = { version = "0.5.1", default-features = false, features = ["serialization-json"] }
```

`0.5.0` line에서 cache-first binary payload를 사용할 때는 `postcard`를
명시적으로 선택합니다. Adapter는 format 자동 감지, runtime type 선택, 다른
version으로 fallback, cross-language compatibility 주장을 제공하지 않습니다.

```rust
use bluetape_rs_serialization::{Deserializer, PostcardSerializer, Serializer};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Account {
    id: String,
    flags: Vec<u8>,
}

fn main() -> Result<(), bluetape_rs_serialization::SerializationError> {
    let serializer = PostcardSerializer::<Account>::new_default()?;
    let value = Account { id: "acct-111".to_owned(), flags: vec![1, 2] };
    let payload = serializer.serialize(&value)?;
    assert_eq!(serializer.deserialize(&payload)?, value);
    Ok(())
}
```

## Protobuf adapter

Focused crate에서 `protobuf` feature를 켭니다. Application DTO는
`prost::Message`를 derive하며, 이 adapter 자체에는 Serde derive가 필요하지
않습니다.

```toml
[dependencies]
bluetape-rs-serialization = { version = "0.5.1", default-features = false, features = ["protobuf"] }
prost = { version = "0.14.6", features = ["derive"] }
```

```rust
use bluetape_rs_serialization::ProtobufSerializer;

#[derive(Clone, PartialEq, prost::Message)]
struct AccountProfile {
    #[prost(uint64, tag = "1")]
    id: u64,
    #[prost(string, tag = "2")]
    name: String,
}

fn main() -> Result<(), bluetape_rs_serialization::SerializationError> {
    let adapter = ProtobufSerializer::<AccountProfile>::new_default()?;
    let value = AccountProfile { id: 42, name: "cache-entry".to_owned() };
    let payload = adapter.serialize_message(&value)?;
    assert_eq!(adapter.deserialize_message(&payload)?, value);
    Ok(())
}
```

Focused crate의 canonical format은 `protobuf`, content type은
`application/protobuf`, adapter ID는 `prost`, envelope version은 `1`입니다.
`deserialize_message`는 `prost` parser를 호출하기 전에 metadata와 payload
size를 검증합니다. Malformed wire payload는 payload-free typed error가 되며
raw bytes는 오류 문구에 포함하지 않습니다.

`google.protobuf.Any` envelope가 필요하면 `protobuf-any` feature를 켭니다.
이 feature는 `protobuf`도 함께 활성화하며 target에 `prost::Name` 구현이
필요합니다. `ProtobufAnySerializer`는 `prost-any` adapter ID를 사용하고
target의 exact `T::type_url()`만 허용합니다. Registry lookup이나 dynamic
dispatch는 수행하지 않습니다.

```toml
[dependencies]
bluetape-rs-serialization = { version = "0.5.1", default-features = false, features = ["protobuf-any"] }
prost = { version = "0.14.6", features = ["derive"] }
```

`protobuf-v1-<type-schema>` 또는 `protobuf-any-v1-<type-schema>` namespace
격리, migration, rollback, eviction, source of truth에서 재구축하는 정책은
caller가 소유합니다. 기본 16 MiB 제한은 parser 호출 전 payload byte cap일 뿐
intermediate allocation, decoded object 크기, CPU/시간, recursion depth를
제한하지 않습니다. Trust metadata는 payload 인증이나 변조 탐지를 제공하지
않습니다. gRPC/tonic transport, dynamic type registry, Fory adapter,
compression, encryption, automatic fallback은 이 adapter 범위가 아닙니다.

## Avro adapter

Focused crate의 `avro` feature를 켜고 writer schema를 명시합니다. 이
dependency와 adapter는 기본으로 활성화되지 않습니다.

```toml
[dependencies]
bluetape-rs-serialization = { git = "https://github.com/bluetape4k/bluetape-rs", package = "bluetape-rs-serialization", default-features = false, features = ["avro"] }
serde = { version = "1.0", features = ["derive"] }
```

```rust
use bluetape_rs_serialization::{AvroSchema, AvroSerializer, Deserializer, Serializer};

fn main() -> Result<(), bluetape_rs_serialization::SerializationError> {
    let schema = AvroSchema::parse_str(r#"{"type":"long"}"#).map_err(|_| {
        bluetape_rs_serialization::SerializationError::invalid_config(
            "schema",
            "invalid Avro schema",
        )
    })?;
    let serializer = AvroSerializer::<i64>::new(schema)?;
    let payload = serializer.serialize(&42)?;
    assert_eq!(serializer.deserialize(&payload)?, 42);
    Ok(())
}
```

`AvroSerializer::with_schemas`는 독립적인 writer/reader schema를 고정하고
반환 전에 Apache Avro schema compatibility를 확인합니다. Payload는 명시적
writer-schema header가 있는 Avro Object Container File입니다. Adapter는
`AvroCodec::Null`과 `AvroCodec::Deflate`를 지원하지만 registry lookup,
dynamic type discovery, format fallback, 자동 schema 선택은 수행하지
않습니다. `avro-v1-<type-schema>` namespace, schema migration, rollback,
eviction, outer size/time/integrity policy는 caller가 소유합니다.

## JSON adapter

`JsonSerializer<T>`는 compile-time에 target type을 고정하고 기존 serialization
metadata contract와 함께 JSON bytes를 감쌉니다. Canonical metadata는 format
`json`, content type `application/json`, adapter ID `serde_json`, envelope
version `1`입니다. `serialize_to_string`과
`deserialize_unenveloped_from_str`는 metadata envelope가 없는 compact JSON
inspection helper이며 cache payload encode/decode를 대체하지 않습니다.

```rust
use bluetape_rs_serialization::{Deserializer, JsonSerializer, Serializer};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Account {
    id: String,
}

fn main() -> Result<(), bluetape_rs_serialization::SerializationError> {
    let serializer = JsonSerializer::<Account>::new_default()?;
    let value = Account { id: "acct-110".to_owned() };
    let payload = serializer.serialize(&value)?;
    assert_eq!(serializer.deserialize(&payload)?, value);

    let compact = serializer.serialize_to_string(&value)?;
    assert_eq!(serializer.deserialize_unenveloped_from_str(&compact)?, value);
    Ok(())
}
```

Caller가 `json-v1-<type-schema>` namespace를 소유하고 schema 또는 envelope
contract가 바뀔 때 namespace를 변경합니다. Namespace 격리, rollback, migration,
eviction, source of truth에서 재구축하는 정책도 caller 책임입니다. Adapter는
다른 format이나 type으로 fallback하지 않습니다.

16 MiB 제한은 최종 직렬화 bytes와 입력 JSON의 byte 길이만 검사합니다. 중간
할당, decode된 값, CPU/시간, parser depth를 제한하지 않으므로
`serde_json` 기본 recursion guard를 유지하세요. Trust metadata는 payload를
인증하거나 변조를 탐지하지 않습니다. Untrusted data를 처리하는 caller가 별도
입력 크기/시간 제한과 transport 무결성/인증을 담당합니다.

## JSON 오류 처리와 관측성

| 작업과 결과 | Caller 조치 |
|---|---|
| Envelope decode 실패 | Cache owner 정책을 적용합니다. 실패한 항목을 cache miss로 간주하고 source of truth에서 재구축할 수 있습니다. |
| Envelope encode 실패 | 기존 cache 항목을 유지하고 실패한 쓰기로 유효한 값을 덮어쓰지 않습니다. |
| Envelope 없는 문자열 inspection 실패 | 검사 결과를 거부합니다. Cache에는 영향을 주지 않습니다. |

반환된 JSON 문자열이나 payload에는 민감한 값과 terminal control character가
포함될 수 있습니다. Log 또는 terminal 출력 전에 redaction이나 escaping을
적용하세요. Library는 자동으로 log를 남기지 않습니다. Caller가 telemetry를
추가한다면 format, adapter, envelope version, operation, 고정된 reason만 field나
label로 허용합니다. Raw payload/string은 log에 남기지 말고 schema/type 이름을
log field나 metric label에 사용하지 마세요.

## Serialization test-support

plain `serde` DTO와 framework 없이 assertion을 재사용하려면 test dependency에
additive `test-support` feature를 켭니다.

```toml
[dev-dependencies]
bluetape-rs-serialization = { version = "0.5", default-features = false, features = ["postcard", "test-support"] }
```

Root facade를 사용하면 `bluetape-rs`에서 `serialization-postcard`와
`serialization-test-support`를 함께 활성화합니다.

```rust
use bluetape_rs_serialization::{
    PostcardSerializer, SerializedPayload, SerializationError,
    test_support::{assert_cache_payload_boundary, assert_malformed, assert_round_trip},
};

fn main() -> Result<(), SerializationError> {
    let serializer = PostcardSerializer::<Option<String>>::new_default()?;
    let value = Some("캐시 값".to_owned());
    let payload = assert_round_trip(&serializer, &value);
    assert_cache_payload_boundary(&payload, serializer.config().max_payload_size());

    let bytes = vec![0x80];
    let metadata = serializer.config().metadata_for_size(bytes.len())?;
    let malformed = SerializedPayload::new(bytes, metadata)?;
    assert_malformed(&serializer, &malformed);
    Ok(())
}
```

`assert_error_kind`는 invalid metadata와 typed mismatch 실패를 모두 검증하고,
`assert_deserialize_error`는 format, version, target type에 대한 기대 실패를
명시하게 합니다. `assert_cache_payload_boundary`는 bytes/metadata 크기와
caller가 준 limit만 검사합니다. Cache, eviction, migration, schema-drift
정책은 구현하지 않습니다. Empty bytes는 adapter가 정한 경계이므로 unit-like
값은 허용될 수 있지만 ordinary value는 `MalformedInput`을 반환해야 합니다.
Payload 부재는 serialization 성공이 아니라 cache owner의 정책입니다.

## Contract와 adapter 경계

- `SerializationFormat`, `ContentType`, `AdapterId`, `PayloadVersion`가 stable metadata token을 검증합니다.
- `SerializationConfig`는 `StaticallyTyped`, `application/octet-stream`, envelope version `1`, 16 MiB 결과 크기 제한을 safe default로 유지합니다.
- `PostcardSerializer<T>`는 `postcard` feature에서만 제공되며 `T`는 compile-time에 고정됩니다. payload bytes가 Rust type을 선택하지 않습니다.
- canonical format과 adapter ID는 모두 `postcard`입니다. envelope version `1`은 Postcard wire-version marker가 아닙니다.
- decode 전에 metadata를 검증하고 malformed input과 trailing bytes를 거부하며 payload-free typed error를 반환합니다.
- unit-like 값(`()` 및 unit struct)의 empty encoding은 허용하지만 ordinary value의 empty input은 malformed입니다.

Postcard는 schema-driven이며 self-describing하지 않습니다. caller가 `postcard-v1` cache namespace 또는 key prefix를 소유하고, Rust schema나 envelope contract가 바뀌면 namespace도 바꿔야 합니다. Mixed-version reader, rollback, migration은 명시적인 caller 책임입니다. 이 adapter에는 automatic fallback, dynamic registry, payload가 선택하는 Rust type, cross-language compatibility 주장이 없습니다. Cross-language와 `serde` format 비교는 별도 review issue에서 수행합니다.

16 MiB 제한은 `postcard::to_allocvec`가 최종 byte vector를 만든 뒤 검사합니다. 중간 allocation, custom `Serialize`의 CPU/메모리 사용, decoded object allocation, nesting depth를 제한하는 hard bound가 아닙니다. Untrusted payload는 `TrustedInternal` 경계 밖에서 다루고, caller-supplied target에는 `StaticallyTyped`와 별도 outer resource policy를 사용합니다.

## Cache 실패와 rollout 정책

Metadata mismatch, malformed bytes, Any type URL mismatch, oversized payload는
cache miss로 처리합니다. Cache owner는 entry를 evict하고 source of truth에서
rebuild하며 운영 정책에 따라 alert해야 합니다. Adapter는 다른 format이나
version으로 조용히 재시도하지 않습니다.

새 namespace는 다음 순서로 rollout합니다.

1. 새 writer를 `protobuf-v1-*` 또는 `protobuf-any-v1-*` namespace로 전환합니다.
2. 검증된 reader를 같은 namespace로 전환합니다.
3. 의도적인 cache miss를 관찰하고 typed payload를 rebuild합니다.
4. Metadata, type URL, fixture checksum 근거가 불일치하면 정해진 rollback
   trigger를 실행합니다.

Cache owner는 writer/reader owner, namespace, observation command, rollback
trigger, rebuild result를 기록해야 합니다. 한쪽 변경만으로 writer와 reader가
동시에 rollout되었다고 추론하지 않습니다. Raw payload bytes, Any value, type
URL, schema name은 log에 남기지 않습니다.

`UnsafeLegacyCompatibility`는 migration-only vocabulary로 남아 있으며 이 adapter가 거부합니다. Postcard가 runtime type을 선택하지 않으므로 `AllowListedTypes`도 거부합니다.

## 검증과 범위

Postcard, JSON, Protobuf, Avro adapter에는 round-trip, malformed input, exact limit,
metadata ordering, feature boundary, payload redaction을 위한 집중형 test가
있습니다. Protobuf benchmark harness는 checked-in six-fixture source와
checksum manifest를 재사용하고 선택한 feature command를 기록하며 `0.5.0`
baseline artifact를 변경하지 않습니다. Local CSV/Markdown/raw output은
재현 가능한 비교 baseline일 뿐 성능 우위나 cross-language compatibility를
주장하지 않습니다. Protobuf Any는 다른 wire shape이므로 비교 표에서
제외합니다.

Apache Fory와 cross-repository benchmark 결과는 별도 `0.5.x` 작업입니다.
Testcontainers, SQL/SQLx integration, resilience policy, cache coordination은
이후 milestone에서 다룹니다.
