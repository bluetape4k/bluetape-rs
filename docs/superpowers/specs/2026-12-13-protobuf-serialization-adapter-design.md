# typed Protobuf serialization adapter 설계

날짜: 2026-12-13
상태: Step 2-R 영향 관점 재검토 완료, main integration read-back 대기
범위: 이슈 #116, 마일스톤 `0.5.2`, `crates/serialization`, #118 benchmark 연계

## 결정 요약

`prost`를 Rust 내부 cache와 typed backend payload를 위한 기본 Protobuf
adapter로 채택한다. `ProtobufSerializer<T>`는 caller가 컴파일 시점에 지정한
`T: prost::Message`만 encode/decode하며, payload bytes가 Rust type을 선택하거나
동적 registry를 호출하지 않는다. adapter는 기존 `SerializedPayload`,
`SerializationConfig`, `PayloadMetadataPolicy`, `SerializationError` 계약을
재사용한다.

`google.protobuf.Any`는 별도 `protobuf-any` opt-in feature와
`ProtobufAnySerializer<T>`로 분리한다. 이 경로는 `T: prost::Name`을 요구하고,
`prost_types::Any::to_msg`의 type URL 검사를 통과해야 decode한다. 허용 타입
registry, payload-selected dynamic loading, fallback type inference는 추가하지
않는다.

현재 공통 `Serializer<T>`/`Deserializer<T>`/`BinarySerializer<T>` trait의 Serde
bound는 기존 generic caller가 의존하는 public contract이므로 0.5.2에서
변경하지 않는다. Protobuf generated message에 불필요한 `Serialize`/
`Deserialize` derive를 요구하지 않기 위해 `ProtobufSerializer<T>`와
`ProtobufAnySerializer<T>`는 기존 Serde trait를 구현하지 않고
`serialize_message`/`deserialize_message` adapter-specific inherent method를
제공한다. `SerializedPayload`, metadata policy, `SerializationError`는 그대로
공유한다. 따라서 기존 caller에는 source break가 없고, Protobuf caller는
`prost::Message`/`prost::Name`만 준비하면 된다.

`0.5.0` Postcard benchmark baseline은 덮어쓰지 않는다. #118은 동일 fixture
manifest와 metric schema를 사용해 별도 `0.5.2` report에서 Postcard, JSON,
Protobuf를 비교하고 dependency/setup cost를 별도 표로 기록한다. benchmark는
성능 우위를 선언하는 근거가 아니라 재현 가능한 관측값이다.

## 문제와 목표

Issue #116은 serialized bytes가 임의 Rust type을 기본 선택하지 않는 typed
Protobuf serialization을 요구한다. 현재 crate에는 metadata, trust profile,
typed error와 Serde 기반 Postcard/JSON adapter가 있지만 Protobuf wire message와
`Any` type URL을 다루는 경계가 없다.

### 목표

- `prost` 기반 typed message round-trip을 feature-gated public API로 제공한다.
- 호출자가 지정한 `T`를 static target으로 고정하고 payload에서 type을 선택하지
  않는다.
- format, content type, envelope version, trust profile, adapter ID, payload
  size를 decode 전에 검증한다.
- malformed wire, structurally truncated input, wrong target, type URL mismatch를
  payload-free `SerializationError`로 반환한다.
- `Any`/type URL 경계를 opt-in으로 분리하고 allowlist 의미를 명시한다.
- representative generated-style message, known wire fixture, Rustdoc example과
  #118의 동일 fixture 비교를 제공한다.
- gRPC service/client, schema registry, dynamic message loading, Avro/Fory를
  이번 issue에서 제외한다.

## 저장소 기준선과 조사 근거

### 현재 코드 계약

- `crates/serialization/src/metadata.rs`의 `SerializedPayload`는 실제 `Vec<u8>`
  길이와 metadata `payload_size` 일치를 보장한다.
- `SerializationConfig` 기본값은 `application/octet-stream`, envelope version
  `1`, `StaticallyTyped`, 16 MiB이다. `metadata_for_size`가 encode 결과의
  최종 크기를 검사한다.
- `PayloadMetadataPolicy::validate`는 format, content type, version, trust
  profile, adapter ID, payload size를 adapter decode 전에 검사한다.
- `SerializationError`는 mismatch, size limit, malformed input, adapter failure를
  구분하고 adapter source를 safe/redacted 형태로 감싼다. 원시 payload bytes를
  error에 복사하지 않는다.
- Postcard와 JSON은 `Serializer<T>`/`Deserializer<T>`를 구현하며 각 adapter의
  Rustdoc은 intermediate allocation, decoded size, cache namespace 책임을
  명시한다.
- root facade는 `serialization-*` additive feature를 통해 focused crate 기능을
  재노출하고 default feature에는 serialization adapter를 넣지 않는다.

### 조사 source ledger

| 근거 | 관찰값 | 설계 영향 |
| --- | --- | --- |
| [Issue #116](https://github.com/bluetape4k/bluetape-rs/issues/116) | typed target, opt-in Any/type URL, static decode security boundary, #118 benchmark가 완료 조건 | API와 검증 범위를 고정 |
| [Issue #118](https://github.com/bluetape4k/bluetape-rs/issues/118) | 기존 Postcard fixture와 report schema를 보존하고 후속 형식을 같은 matrix에 추가 | 0.5.0 baseline 보존, 0.5.2 별도 artifact |
| `cargo info --registry crates-io prost` | 0.14.6, Apache-2.0, Rust 1.85, `derive`/`std` default | optional `prost` dependency, MSRV 확인 |
| `cargo info --registry crates-io prost-types` | 0.14.6, Apache-2.0, `std`가 `prost/std`에 의존 | `protobuf-any`에만 optional 연결 |
| `prost::Message` source | `encode_to_vec`와 typed `decode` 제공, bytes 전체를 읽는 wire contract | 전체 input 검증과 target-bound decode |
| `prost::Name`/`prost_types::Any` source | `Name::type_url`, `Any::from_msg`, `Any::to_msg`가 type URL을 비교 | Any는 Name bound와 explicit feature가 필요 |
| `prost-build::Config::enable_type_names` | generated code가 `Name` impl을 선택적으로 생성 | fixture와 사용자 build 안내에 반영 |

Registry metadata와 upstream 문서는 구현 시 다시 확인한다. 이 문서의 버전은
현재 조사 시점의 dependency pin 제안이며, lockfile 갱신 없이 임의로 올리지
않는다.

## 후보 비교

| 후보 | typed Rust backend 적합성 | 의존성·유지보수 | type identity 경계 | 결정 |
| --- | --- | --- | --- | --- |
| `prost` 0.14.6 | Rust generated message, `Message`/`Name`, gRPC 생태계와 같은 wire model | Apache-2.0, Tokio upstream, `std`/derive를 feature로 분리 | 기본 message는 wire-compatible decode일 뿐 identity를 증명하지 않음. `Any`는 `Name`/type URL로 명시적 검증 가능 | **채택** |
| `protobuf` 계열 runtime | generated code와 reflection 선택지가 있음 | build/runtime surface가 넓고 현재 crate 경계에 새 codegen 정책이 필요 | reflection을 넣으면 dynamic registry 범위가 커짐 | 제외 |
| `prost` + 전역 dynamic registry | 여러 message를 runtime에 수용 가능 | registry lifecycle, plugin 입력, allowlist 관리가 추가됨 | payload가 registry key를 선택할 위험 | 보안 경계상 제외 |
| gRPC/tonic service adapter | transport와 generated client/server 통합 | service lifecycle, network/runtime 의존성 증가 | serialization과 RPC 경계가 섞임 | 비목표 |

`prost`가 benchmark에서 항상 가장 작거나 빠르다고 주장하지 않는다. wire size,
encode/decode time과 setup cost는 #118의 동일 조건 결과로만 보고한다.

## API와 모듈 경계

### feature와 dependency layout

workspace dependency는 다음 원칙으로 고정한다.

```toml
[workspace.dependencies]
prost = { version = "0.14.6", default-features = false, features = ["std"] }
prost-types = { version = "0.14.6", default-features = false, features = ["std"] }
```

`crates/serialization`에는 `protobuf = ["dep:prost"]`와
`protobuf-any = ["protobuf", "dep:prost-types"]`를 추가한다. production
library는 `prost-derive`를 기본으로 끌어오지 않는다. generated fixture에서
derive macro가 필요하면 test-only dependency 또는 fixture build surface에서
명시적으로 `derive`를 활성화한다. `prost-build`는 runtime adapter의
dependency가 아니며, generated code를 사용하는 application의 build-time
책임이다.

root `bluetape-rs`에는 다음 additive facade feature를 추가한다.

```toml
serialization-protobuf = ["serialization", "bluetape-rs-serialization?/protobuf"]
serialization-protobuf-any = [
  "serialization-protobuf",
  "bluetape-rs-serialization?/protobuf-any",
]
```

기존 `default`, `serialization`, `serialization-postcard`,
`serialization-json`의 의미는 변경하지 않는다. 직접 crate 사용자는
`features = ["protobuf"]`, Any caller는 `features = ["protobuf-any"]`, root
facade 사용자는 해당 `serialization-protobuf*` feature를 명시한다.

caller는 `prost` derive를 자신의 crate에서 명시한다. runtime adapter가
`prost-derive`를 normal dependency로 끌어오지는 않는다.

```toml
[dependencies]
bluetape-rs-serialization = { version = "0.5.2", features = ["protobuf"] }
prost = { version = "0.14.6", default-features = false, features = ["std", "derive"] }
```

```rust
#[derive(Clone, PartialEq, prost::Message)]
pub struct AccountProfile {
    #[prost(uint64, tag = "1")]
    pub id: u64,
    #[prost(string, tag = "2")]
    pub name: String,
}
```

Rustdoc의 최소 호출 예시는 다음처럼 adapter-specific method를 직접 사용한다.

```rust
use bluetape_rs_serialization::{ProtobufSerializer, SerializationError};

# fn main() -> Result<(), SerializationError> {
let adapter = ProtobufSerializer::<AccountProfile>::new_default()?;
let payload = adapter.serialize_message(&AccountProfile {
    id: 42,
    name: "cache-entry".to_owned(),
})?;
let decoded = adapter.deserialize_message(&payload)?;
assert_eq!(decoded.id, 42);
assert_eq!(decoded.name, "cache-entry");
# Ok(())
# }
```

Any caller는 generated code에서 `prost-build::Config::enable_type_names()`을
활성화하거나, 위 message에 대해 정확한 `prost::Name` 구현을 직접 제공해야
한다. 이 setup은 Rustdoc compile test에 그대로 사용한다.

### 공통 trait contract와 Protobuf 경계

기존 `Serializer<T>`, `Deserializer<T>`, `BinarySerializer<T>` 선언과 Serde
super-bound는 유지한다. Postcard/JSON adapter와 기존 generic caller의 계약을
완화하거나 재해석하지 않는다. Protobuf는 다음 adapter-specific method를
통해 같은 metadata/error contract를 사용한다.

```rust
impl<T: prost::Message> ProtobufSerializer<T> {
    pub fn serialize_message(
        &self,
        value: &T,
    ) -> Result<SerializedPayload, SerializationError>;
}

impl<T: prost::Message + Default> ProtobufSerializer<T> {
    pub fn deserialize_message(
        &self,
        payload: &SerializedPayload,
    ) -> Result<T, SerializationError>;
}
```

`ProtobufAnySerializer<T>`도 같은 method 이름을 사용하되 `T: prost::Name`을
추가로 요구한다.

```rust
impl<T: prost::Message + prost::Name> ProtobufAnySerializer<T> {
    pub fn serialize_message(
        &self,
        value: &T,
    ) -> Result<SerializedPayload, SerializationError>;
}

impl<T: prost::Message + prost::Name + Default> ProtobufAnySerializer<T> {
    pub fn deserialize_message(
        &self,
        payload: &SerializedPayload,
    ) -> Result<T, SerializationError>;
}
```

이 issue에서는 공통 trait에 새 super-bound를 도입하거나
`BinarySerializer<T>` blanket을 Protobuf까지 확장하지 않는다. 향후
format-neutral message trait가 필요하면 별도 semver 설계로 다룬다.

### `ProtobufSerializer<T>`

```rust
#[cfg(feature = "protobuf")]
pub struct ProtobufSerializer<T> {
    config: SerializationConfig,
    marker: PhantomData<fn() -> T>,
}
```

canonical 설정은 다음과 같다.

| 항목 | 값 | 이유 |
| --- | --- | --- |
| format | `protobuf` | wire format family를 식별 |
| content type | `application/protobuf` | Protobuf bytes의 표준 MIME 경계 |
| adapter ID | `prost` | runtime 구현을 명시 |
| envelope version | `1` | `PayloadMetadata` version이며 wire schema version과 별개 |
| trust profile | `StaticallyTyped` | caller가 target type을 고정 |
| max payload | 16 MiB pre-parser byte cap | 기존 metadata policy와 동일한 수치지만 decoded resource hard bound가 아님 |

공개 constructor와 method 계약:

- `new_default() -> Result<Self, SerializationError>`는 위 canonical config를
  생성한다. `new(config) -> Result<Self, SerializationError>`는 허용된 format,
  content type, adapter ID, version, trust profile을 검증한다.
- `new(config)`는 format, content type, adapter ID, version `1`,
  `TrustedInternal` 또는 `StaticallyTyped`만 허용한다. `AllowListedTypes`는
  payload가 type을 고르지 않는 기본 adapter와 의미가 다르므로 허용하지
  않는다. migration-only `UnsafeLegacyCompatibility`도 명시적 별도 설계
  없이 허용하지 않는다.
- `config()`는 immutable config를 반환한다.
- `serialize_message`는 `T: prost::Message`일 때
  `Message::encode_to_vec`를 호출하고, 실제 byte 길이로 metadata를 생성한 뒤
  `SerializedPayload::new`를 반환한다.
- `deserialize_message`는 `T: prost::Message + Default`일 때 metadata를
  먼저 검증한 다음 `T::decode`를 호출한다. `Message::decode`가 전체 input을
  읽는 wire contract를 사용하므로 남은 bytes가 있는 별도 framing은 허용하지
  않는다.
- encode 결과가 16 MiB를 넘으면 `serialize_message` 방향
  `PayloadSizeLimitExceeded`를 반환한다. 최종 vector 사후 제한은 intermediate
  allocation, decoded object size, CPU, nesting depth의 hard bound가 아니다.

`ProtobufSerializer<T>`는 `BinarySerializer<T>`를 구현하지 않는다. 양방향
contract는 위 두 method로 제공하며 `T`는 `PhantomData<fn() -> T>`로 보존하고
payload에서 추론하지 않는다.

### `ProtobufAnySerializer<T>`

`protobuf-any` feature에서만 공개하며 metadata는 format
`protobuf`, content type `application/protobuf`, adapter ID `prost-any`,
version `1`을 사용한다. adapter ID를 분리해 일반 message bytes와 Any envelope가
서로 decode되지 않도록 한다.

- encode: `T: prost::Message + prost::Name`에 대해
  `prost_types::Any::from_msg(value)`를 만들고 `Any::encode_to_vec`를 수행한다.
- decode: `Any::decode` 후 먼저 `any.type_url == T::type_url()`을 exact
  비교한다. 일치할 때만 `T: prost::Message + prost::Name + Default`의
  `Any::to_msg::<T>()`를 호출한다. 불일치는 항상 payload-free
  `SerializationError::MalformedInput`과 static reason
  `protobuf Any type URL mismatch`로 매핑하며 raw Any bytes, URL, 원시
  `DecodeError` source를 error에 포함하지 않는다.
- `Name`은 generated code에서 `prost-build::Config::enable_type_names()`을
  사용했거나 caller가 명시적으로 올바른 `Name` impl을 제공해야 한다.
- 여러 타입을 하나의 payload에서 선택하는 registry, unknown type을 generic
  message로 반환하는 fallback, user-supplied URL만으로 decode하는 경로는
  제공하지 않는다.

Any는 편의 wrapper이지 인증이나 변조 방지가 아니다. type URL은 target
identity 확인을 돕지만 payload provenance, authorization, schema evolution
정책을 대신하지 않는다. `prost_types::Any::to_msg` 자체는 fully-qualified
name 중심으로 비교할 수 있으므로 adapter의 exact raw URL 비교를 별도
allowlist로 유지한다.

## encode/decode와 metadata 순서

```text
caller T
  -> prost::Message::encode_to_vec
  -> config.metadata_for_size(bytes.len())
  -> SerializedPayload::new(bytes, metadata)

SerializedPayload
  -> expected_metadata().validate(metadata)
  -> payload.bytes() size is already consistent
  -> T::decode(bytes)
  -> T

Any mode
  -> Any::decode(bytes)
  -> any.type_url == T::type_url()  // exact target allowlist
  -> Any::to_msg::<T>()              // prost defense-in-depth check
  -> T
```

decode는 wire parser 전에 metadata policy를 적용하므로 format mismatch, wrong
adapter, oversized input이 Protobuf parser에 도달하지 않는다. `SerializedPayload`
가 이미 실제 길이 일치를 보장하므로 adapter는 duplicate envelope를 만들지
않는다.

## 오류와 신뢰 경계

| 상황 | 결과 |
| --- | --- |
| format/content type/version/trust/adapter ID mismatch | 기존 mismatch `SerializationError` |
| metadata 또는 실제 bytes가 max size 초과 | `PayloadSizeLimitExceeded` |
| `Message::encode_to_vec` 실패 또는 adapter 내부 오류 | redacted `AdapterFailure` |
| truncated/invalid wire, invalid field encoding | `MalformedInput` (`prost`) |
| 일반 message가 wire-compatible한 다른 message로 읽힘 | runtime identity를 주장하지 않음. static `T`와 caller schema/namespace가 책임 |
| Any exact type URL mismatch | payload-free `MalformedInput` with static reason `protobuf Any type URL mismatch` |
| `prost::DecodeError` 또는 adapter source inspection | payload bytes, field snippet, URL, serialized value를 포함하지 않음 |

기본 `StaticallyTyped` 경계는 “decode target이 코드에 고정된다”는 뜻이지
암호학적 신뢰·무결성 검증이나 untrusted input 안전 보장을 뜻하지 않는다.
이 adapter의 intended scope는 trusted internal/cache payload 또는 caller가
outer framing에서 authentication, byte/object/CPU/time/depth budget을 먼저
적용한 bounded input이다. 16 MiB는 parser 전에 검사하는 payload byte cap일
뿐 decoded allocation, field amplification, CPU, nesting depth의 hard bound가
아니다. caller가 이 경계를 보장할 수 없는 hostile input에는 이 API를 직접
노출하지 않는다.

`prost`의 기본 recursion limit은 유지하고 `no-recursion-limit` feature는
활성화하지 않는다. #116 adapter는 configurable depth budget을 노출하지
않으므로 untrusted caller의 outer depth/time/resource enforcement가
필수다. `TrustedInternal`도 private transport hint일 뿐 변조 방지를
제공하지 않는다. `prost::DecodeError`의 Display/Debug/source는 URL이나
입력 조각을 포함할 수 있으므로 adapter는 static `MalformedInput` 또는
redacted `AdapterFailure`만 반환한다.

특히 Protobuf wire format은 field number와 wire type이 호환되면 서로 다른
Rust message가 일부 bytes를 성공적으로 읽을 수 있다. 따라서 일반
`ProtobufSerializer<T>`는 type identity를 증명한다고 말하지 않는다. identity가
필요한 경로는 `ProtobufAnySerializer<T>`의 `Name`/type URL과 caller-owned
namespace를 함께 사용한다.

## 호환성, schema 변경, 롤백

- envelope version `1`은 metadata contract version이며 `.proto` schema version과
  동일하지 않다.
- field 추가는 Protobuf의 unknown-field 규칙과 application schema policy를
  따른다. `prost` 기본 decode는 알 수 없는 field를 skip하고, 이 fixture의
  re-encode는 unknown field를 보존하지 않는 것으로 고정한다. 따라서 required
  의미를 새로 만들거나 field number를 재사용하지 않으며, unknown-field
  preservation이 필요한 rollout은 이번 adapter 밖의 별도 policy로 둔다.
- incompatible schema, message rename/package 변경, `Name::type_url` 변경은
  새 cache namespace 또는 새 adapter ID를 사용하고 automatic fallback을
  추가하지 않는다.
- `postcard-v1`, `json-v1-*`, `protobuf-v1-*`, `protobuf-any-v1-*`처럼 caller가
  namespace를 분리한다. library는 cache eviction, migration, rollback,
  encryption, compression을 관리하지 않는다.
- rollout은 새 writer를 별도 namespace에 쓰고 reader가 검증된 old/new
  namespace를 명시적으로 읽는 방식으로 한다. 실패 시 cache miss/rebuild 또는
  caller-owned rollback을 선택하며 payload bytes를 log에 남기지 않는다.
- Step 3 rollout runbook은 다음 순서를 그대로 기록하고 각 단계의 read-back을
  남긴다: (1) 새 writer를 새 namespace로 전환, (2) 검증된 reader를 해당
  namespace로 전환, (3) cache miss를 의도적으로 관찰하고 typed payload를
  rebuild, (4) metadata/type URL/fixture checksum 불일치가 발견되면 정해진
  rollback trigger를 실행한다. writer와 reader가 동시에 전환된 것으로
  추정하지 않으며, 각 단계의 owner와 관찰 명령을 기록한다.
- gRPC/tonic transport는 이 adapter의 API에 포함하지 않는다. gRPC generated
  message를 같은 `prost::Message` target으로 사용할 수는 있지만 channel,
  service, status, retry lifecycle은 별도 crate/issue 경계다.

### 기존 trait 사용자와 Protobuf caller

기존 Serde 기반 generic caller는 migration이 필요 없다. 공통
`Serializer<T>`/`Deserializer<T>`/`BinarySerializer<T>` 선언과 Postcard/JSON
behavior를 그대로 유지하므로 trait-implied bound의 source compatibility도
보존된다. Protobuf caller는 `ProtobufSerializer<T>::serialize_message`/
`deserialize_message`를 호출하고 `prost::Message`만 제공한다. Any caller는
여기에 `prost::Name`을 추가한다. 이 경계는 public Rustdoc compile test와
기존 Serde contract test, Protobuf no-Serde fixture test로 확인한다.

## representative fixture와 benchmark 경계

### compatibility fixture

test-only compatibility fixture는 generated-style `AccountProfile` message와
#118의 여섯 canonical fixture message를 사용한다. 모든 message는 checked-in
Rust definition과 `prost::Message` derive로 구성하며 `protoc`/`prost-build`를
benchmark 실행 경로에 요구하지 않는다. #118 TSV의 canonical payload와
checksum은 source of truth로 유지하고 다음 매핑을 고정한다.

| fixture ID | Protobuf message | field/value/presence mapping |
|---|---|---|
| `small_nested_dto` | `SmallNestedDto` | `id=42`, `name=cache-entry`, `child.enabled=true`, `child.tags=[cache,v0.5]` |
| `collection_list` | `CollectionPayload` | `items` repeated 16개; `(id,value)=(0,item-00)`부터 `(15,item-15)`까지 TSV 순서 유지 |
| `unicode_text_heavy` | `UnicodePayload` | `title=직렬화 기준선 — cache-first`; 동일 paragraph를 index `0..11` prefix와 함께 12개 repeated field에 저장; TSV의 Korean/Japanese/Chinese/emoji/accent 문자 보존 |
| `numeric_heavy` | `NumericPayload` | `signed=[-1,0,1,-2147483648,2147483647,-9876543210]`, `unsigned=[0,1,127,128,255,256,4294967295,9876543210]`, `ratios=[0.0,0.5,1.0,1.5,10.25,1000.125]` |
| `optional_null_like` | `OptionalPayload` | `present=present-value`, `absent` omitted, `mixed=[first,None,third,None]`, `nested.enabled=false`, `nested.tags=[]`; absent field는 wire에서 생략 |
| `medium_cache_payload` | `MediumCachePayload` | `namespace=postcard-v1`, `cache_key=account:42:profile`, `tags=[cache,internal,0.5.0]`, records 128개, `key=field-{index:03}`, `value=value-{index:03}-deterministic-payload`, `version=1` |

각 message의 field number, scalar width, optional/repeated 표현, canonical
wire bytes와 FNV checksum은 구현 단계에서 `serialization-fixtures.tsv`와
생성 report에 read-back한다. 이 표에 없는 fixture를 추가하거나 값을 바꿀
때는 #118 artifact version을 올린다.

fixture는 다음을 증명한다.

- `ProtobufSerializer<AccountProfile>`의 typed round-trip과
  `serialize_message`/`deserialize_message` 호출;
- known wire bytes를 decode하고 다시 encode하는 compatibility check;
- unknown field가 prost 기본 동작대로 skip되고 re-encode에서 drop되는지의
  명시적 assertion;
- `ProtobufAnySerializer<AccountProfile>`의 expected type URL round-trip;
- 다른 `Name` target에 대한 type URL 거부;
- gRPC service/client 없이 generated message boundary만 사용한다는 문서.

fixture가 실제 `.proto` code generation을 사용하는 별도 Rustdoc test가 있으면
test/build scope에서 `prost-build`와 `enable_type_names()`을 명시한다. 기본
fixture와 benchmark는 checked-in derive definition 또는 명시적 `Name` impl로
결정성을 보장한다. production adapter가 build script나 protoc 설치를
요구해서는 안 된다.

### #118 benchmark

기존 `docs/benchmark/serialization-0.5.0-*` artifact와
`serialization-0.5.0-v1` fixture manifest는 보존한다. 새 실행은 다음 별도
artifact를 만든다.

- `docs/benchmark/serialization-0.5.2-rust.csv`
- `docs/benchmark/serialization-0.5.2-rust.md`
- `docs/benchmark/raw/serialization-0.5.2-rust.txt`

동일 fixture ID, 위 매핑의 message/value/presence, payload provenance,
iteration policy와 CSV schema에서 `postcard`, `serde_json`, `prost` 행을
비교한다. 각 adapter의 encode/decode bytes, total ns, ns/op, throughput,
allocation instrumentation 여부와 timing provenance를 함께 기록한다.
`prost-any`는 inner/outer envelope와 type URL allocation 비용이 추가되므로
기본 comparable table에서 제외하고, 필요할 때만 별도 diagnostic section에
측정한다. 0.5.0 Postcard 결과를 새 실행으로 덮어쓰거나 서로 다른 fixture를
“동일 조건”으로 부르지 않는다.

adapter benchmark는 metadata envelope 생성·검증 비용을 포함한다. raw
`prost::Message::encode_to_vec`/`decode`만의 comparator는 이번 issue 범위가
아니다. 성능 결론은 현재 small/medium 여섯 fixture matrix에만 한정하며
16 MiB boundary는 negative policy test로만 기록한다. allocation
instrumentation이 없으면 CSV와 report에 `allocations-not-instrumented`를
그대로 남긴다.

setup-cost 표는 production latency와 분리해 다음을 기록한다.

- feature 조합별 clean target의 `cargo build --workspace --release --locked`
  또는 focused build 명령;
- `cargo tree`에서 새 normal dependency와 optional edge;
- cold build 3회와 warm build 3회를 각각 clean target reset 규칙과 함께
  관측하고 median 및 raw 값을 기록한다. `--release`, focused package,
  Rust/Cargo/toolchain, platform/CPU를 report에 고정한다;
- benchmark binary가 checked-in derive fixture를 사용하고 `prost` runtime만
  포함한다는 provenance를 기록한다. `prost-build`/protoc는 기본 benchmark에
  포함하지 않는다;
- allocation measurement를 하지 않았으면 그 사실.

재현 명령은 다음 계약을 따른다. cold 관측은 각 반복마다 새로운 bounded
`CARGO_TARGET_DIR=target/issue-116-bench-cold-N`을 사용하고, warm 관측은
동일 target directory에서 같은 명령을 두 번째 실행한다. `postcard`, `json`,
`protobuf`, `protobuf-any` feature 조합은 각각 별도 관측 집합으로 실행하며,
지원하지 않는 조합은 report에 `not-supported`로 기록한다.

```text
CARGO_TARGET_DIR=target/issue-116-bench-cold-1 cargo build -p serialization-benchmark --release --locked --features protobuf
CARGO_TARGET_DIR=target/issue-116-bench-warm cargo build -p serialization-benchmark --release --locked --features protobuf
cargo tree -p serialization-benchmark --all-features
```

실제 benchmark 실행은 기존 harness command와 `serialization-0.5.2-*`
artifact 경로를 사용하며, 각 cold/warm 관측의 raw wall time과 median을
report에 함께 기록한다.

Step 3 artifact manifest에는 담당 owner, 구현 source commit, 생성 명령,
각 report/raw/checksum 파일 경로와 SHA-256을 기록한다. PR 전에는 canonical
branch에서 source commit과 checksum을 다시 읽어 manifest·report·receipt의
값이 일치하는지 확인하고, 해당 파일을 같은 변경 집합에 commit한다.

이는 dependency 선택 비용을 추적하는 운영 지표이며 wire throughput의 대체
값이 아니다.

## failure mode와 대응

| failure mode | 감지 시점 | 안전한 결과 | caller 대응 |
| --- | --- | --- | --- |
| protobuf metadata를 Postcard adapter에 전달 | decode 전 metadata validation | `AdapterIdMismatch`/`FormatMismatch`, payload-free | cache miss 또는 namespace 오류 수정 |
| structurally truncated/oversized bytes | size validation 또는 `Message::decode` | `PayloadSizeLimitExceeded`/`MalformedInput` | trusted/internal cache miss 또는 caller-bounded drop/rebuild; raw bytes log 금지 |
| wire-compatible wrong target | parser 성공 가능 | 일반 mode는 성공을 identity 증명으로 해석하지 않음 | schema fingerprint/namespace 또는 Any mode 사용 |
| Any exact type URL mismatch | exact URL check before `Any::to_msg` | static `MalformedInput` (`protobuf Any type URL mismatch`) | 해당 namespace를 miss 처리하고 writer/reader 배포 정렬 |
| schema/package rename으로 URL 변경 | compatibility test 또는 rollout | automatic fallback 없음 | 새 namespace와 명시적 migration |
| `prost-build`/protoc 환경 불일치 | fixture build/CI | production crate는 영향 없음; fixture job 실패 | pinned toolchain 또는 pre-generated fixture 사용 |

## 검증 matrix와 acceptance criteria

### 필수 검증

- `cargo fmt --all --check`
- `cargo test -p bluetape-rs-serialization --features protobuf --locked`
- `cargo test -p bluetape-rs-serialization --features protobuf-any --locked`
- `cargo test --workspace --all-features --locked`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo doc --workspace --all-features --no-deps`
- `git diff --check`
- #118의 0.5.2 benchmark 실행과 report/raw/checksum provenance read-back

### acceptance criteria

- [ ] typed message encode/decode round-trip이 representative fixture와 Rustdoc
  example에서 통과한다.
- [ ] corrupted, structurally truncated, oversized, wrong metadata input이 typed,
  payload-free error로 구분된다. wrong-target fixture는 incompatible wire
  target 또는 Any type URL mismatch를 사용하고, wire-compatible한 다른
  message는 정적으로 판별할 수 없다는 제한을 별도 assertion으로 고정한다.
  Any mismatch는 항상 static `MalformedInput`이며 error Display/Debug/source에
  payload·URL·field snippet이 없다.
- [ ] 일반 mode는 caller-supplied static target만 사용하고 dynamic registry나
  payload-selected type loading을 제공하지 않는다.
- [ ] `protobuf-any`를 끄면 Any API와 `prost-types`가 compile surface에
  나타나지 않는다.
- [ ] Any mode는 `Name`/type URL mismatch를 거부하고 known target만 decode한다.
- [ ] 기존 Postcard/JSON contract test와 trait source-compatibility test가
  통과하고, Protobuf adapter method는 Serde derive 없이 compile된다.
- [ ] root facade feature, focused crate feature, README/Rustdoc feature naming이
  일치한다.
- [ ] 0.5.0 benchmark baseline을 보존하고 0.5.2 binary/JSON/Protobuf 비교와
  setup cost를 재현 가능한 artifact로 남긴다.
- [ ] Step 3 rollout runbook이 writer 전환 → 검증된 reader 전환 → cache
  miss/rebuild → rollback trigger 순서, owner, 관찰 명령, artifact source
  commit/checksum read-back을 포함한다.
- [ ] 구현 PR은 README/README.ko.md, crate README 또는 Rustdoc, `WIP.md`,
  `CHANGELOG.md`의 변경 여부를 파일 단위로 판정하고, 필요한 파일만 한국어
  public contract에 맞춰 갱신한 뒤 `git diff --check`와 locale parity를
  검증한다.
- [ ] gRPC service/client, Avro/Fory, dynamic registry가 diff와 문서 범위를
  벗어나지 않는다.

## DoD 초안

1. `prost`/`prost-types` optional dependency와 root facade feature가 additive로
   연결되고 기존 공통 trait contract는 변하지 않는다.
2. `ProtobufSerializer<T>`와 opt-in `ProtobufAnySerializer<T>`가
   adapter-specific method로 metadata 선검증, typed decode, payload-free error를
   구현한다.
3. representative six-fixture compatibility mapping, negative/security tests,
   compile-ready Rustdoc example이 추가된다.
4. README, crate docs, `WIP.md`, CHANGELOG가 한국어 public contract를
   반영하고 gRPC/non-goals를 분리한다.
5. #118 benchmark artifact와 setup-cost evidence가 0.5.0 baseline을 보존한 채
   생성된다.
6. Step 6-R/7-R, `P0=0 P1=0`, exact-head CI와 PR DoD evidence가 workflow
   receipt에 기록된다.

## 거부한 대안

### 하나의 mode-configurable serializer

`ProtobufSerializer<T>`에 Any 여부와 dynamic target registry를 runtime config로
넣는 안은 caller가 같은 타입에서 서로 다른 trust boundary를 혼용하게 한다.
일반 message와 Any envelope의 metadata identity도 흐려지므로 두 feature/API를
분리한다.

### 전역 dynamic message registry

type URL 또는 payload field로 registry를 조회하면 static target decode라는
Issue #116의 보안 목표를 약화한다. registry lifecycle, allowlist, plugin code와
unknown type 처리까지 별도 제품 범위가 되므로 채택하지 않는다.

### 기존 Serde bound 유지와 adapter-specific method

공통 trait의 Serde bound를 제거하면 generic caller의 source compatibility가
깨진다. 0.5.2에서는 기존 trait를 유지하고 Protobuf adapter-specific method를
통해 common metadata/error를 공유한다. `BinarySerializer`/test support와
Rustdoc 호출법이 둘로 나뉘는 비용은 의도적인 semver 안전장치이며, 향후
format-neutral message trait는 별도 설계로 분리한다.

### gRPC/tonic을 dependency로 포함

Issue는 wire serialization과 type identity 경계다. transport, channel,
retry, status, generated service lifecycle을 함께 묶으면 dependency와 운영
범위가 불필요하게 커지므로 별도 issue로 남긴다.

## 설계 문서 자체 점검

| SPW gate | 상태 | evidence |
| --- | --- | --- |
| SPW-01 문제·사용자·범위가 명확함 | 완료 | Issue #116 목표/비목표와 acceptance criteria |
| SPW-02 저장소 기준선과 source ledger가 있음 | 완료 | 현재 trait/config/error와 live issue/registry/prost source |
| SPW-03 선택지·trade-off·거부안이 있음 | 완료 | 후보 비교와 3개 이상의 rejected alternatives |
| SPW-04 API·보안·호환성·실패 모드가 실행 가능함 | 영향 관점 검토 완료 | 기존 trait 보존, adapter-specific API, bounded trust contract, exact Any error |
| SPW-05 테스트·benchmark·DoD가 검증 가능함 | 영향 관점 검토 완료 | six-fixture mapping, feature별 cold/warm commands, artifact/read-back, #118 tasks |

이 문서는 수정된 영향 관점 2-R 결과를 반영했으며, main integration의
exact-head read-back과 `integrated-2r` receipt check가 끝나야 최종 승인 문서로
간주한다. 구현 단계에서는 기존 trait source compatibility, `prost`
feature/derive dependency, Any exact URL/error mapping, bounded trust contract,
six-fixture benchmark setup-cost 재현성을 그대로 검증한다.

