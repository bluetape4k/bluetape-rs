# typed Protobuf serialization adapter 설계

날짜: 2026-12-13
상태: 설계 승인 반영, spec 사용자 검토 대기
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

현재 공통 `Serializer<T>`/`Deserializer<T>` trait가 Serde bound를 갖고 있어
Protobuf generated message에 불필요한 `Serialize`/`Deserialize` derive를
강제한다. 구현 단계에서 이 두 trait와 `BinarySerializer<T>`의 선언부를
format-neutral하게 완화하고, 기존 Postcard/JSON 구현의 Serde bound는 각
adapter impl에 유지한다. 이 변경은 기존 호출 코드를 제거하지 않는 additive
contract 확장이며, compile-fail와 기존 contract test로 회귀를 검증한다.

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
- malformed wire, truncated input, wrong target, type URL mismatch를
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

### 공통 trait contract 확장

현재 trait 선언의 Serde super-bound를 다음처럼 format-neutral하게 완화한다.

```rust
pub trait Serializer<T> {
    fn serialize(&self, value: &T) -> Result<SerializedPayload, SerializationError>;
}

pub trait Deserializer<T> {
    fn deserialize(&self, payload: &SerializedPayload) -> Result<T, SerializationError>;
    fn expected_metadata(&self) -> PayloadMetadataPolicy;
}

pub trait BinarySerializer<T>: Serializer<T> + Deserializer<T> {}
```

Serde bound는 Postcard/JSON impl에 각각 유지한다. 예를 들어
`impl<T: Serialize> Serializer<T> for PostcardSerializer<T>`와
`impl<T: Message> Serializer<T> for ProtobufSerializer<T>`가 공존한다.
기존 serde caller의 API와 behavior는 유지하고, Protobuf caller는 불필요한
Serde derive를 요구받지 않는다. 이 trait 변경이 generic caller에 미치는
영향은 migration notes와 compile/test matrix에서 다룬다.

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
| max payload | 16 MiB | 기존 safe default 재사용 |

공개 constructor와 method 계약:

- `new_default()`는 위 canonical config를 생성한다.
- `new(config)`는 format, content type, adapter ID, version `1`,
  `TrustedInternal` 또는 `StaticallyTyped`만 허용한다. `AllowListedTypes`는
  payload가 type을 고르지 않는 기본 adapter와 의미가 다르므로 허용하지
  않는다. migration-only `UnsafeLegacyCompatibility`도 명시적 별도 설계
  없이 허용하지 않는다.
- `config()`는 immutable config를 반환한다.
- `Serializer<T>` impl은 `T: prost::Message`일 때
  `Message::encode_to_vec`를 호출하고, 실제 byte 길이로 metadata를 생성한 뒤
  `SerializedPayload::new`를 반환한다.
- `Deserializer<T>` impl은 `T: prost::Message + Default`일 때 metadata를
  먼저 검증한 다음 `T::decode`를 호출한다. `Message::decode`가 전체 input을
  읽는 wire contract를 사용하므로 남은 bytes가 있는 별도 framing은 허용하지
  않는다.
- encode 결과가 16 MiB를 넘으면 `Serialize` 방향
  `PayloadSizeLimitExceeded`를 반환한다. 최종 vector 사후 제한은 intermediate
  allocation, decoded object size, CPU, nesting depth의 hard bound가 아니다.

`ProtobufSerializer<T>`는 `BinarySerializer<T>` blanket impl을 통해 양방향
계약을 얻는다. `T`는 `PhantomData<fn() -> T>`로 보존하고 payload에서 추론하지
않는다.

### `ProtobufAnySerializer<T>`

`protobuf-any` feature에서만 공개하며 metadata는 format
`protobuf`, content type `application/protobuf`, adapter ID `prost-any`,
version `1`을 사용한다. adapter ID를 분리해 일반 message bytes와 Any envelope가
서로 decode되지 않도록 한다.

- encode: `T: prost::Message + prost::Name`에 대해
  `prost_types::Any::from_msg(value)`를 만들고 `Any::encode_to_vec`를 수행한다.
- decode: `Any::decode` 후 `T: prost::Message + prost::Name + Default`의
  `Any::to_msg::<T>()`를 호출한다. type URL이 다르면
  `MalformedInput` 또는 typed adapter failure로 매핑하며 raw Any bytes를
  error에 포함하지 않는다.
- `Name`은 generated code에서 `prost-build::Config::enable_type_names()`을
  사용했거나 caller가 명시적으로 올바른 `Name` impl을 제공해야 한다.
- 여러 타입을 하나의 payload에서 선택하는 registry, unknown type을 generic
  message로 반환하는 fallback, user-supplied URL만으로 decode하는 경로는
  제공하지 않는다.

Any는 편의 wrapper이지 인증이나 변조 방지가 아니다. type URL은 target
identity 확인을 돕지만 payload provenance, authorization, schema evolution
정책을 대신하지 않는다.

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
  -> Any::to_msg::<T>()  // Name/type_url check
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
| Any type URL mismatch | payload-free `MalformedInput` 또는 redacted adapter failure |
| error formatting/source inspection | payload bytes, field snippet, serialized value를 포함하지 않음 |

기본 `StaticallyTyped` 경계는 “decode target이 코드에 고정된다”는 뜻이지
암호학적 신뢰·무결성 검증을 뜻하지 않는다. untrusted bytes에는 outer
authentication, size/depth/time budget, source authorization을 caller가
추가해야 한다. `TrustedInternal`도 private transport hint일 뿐 변조 방지를
제공하지 않는다.

특히 Protobuf wire format은 field number와 wire type이 호환되면 서로 다른
Rust message가 일부 bytes를 성공적으로 읽을 수 있다. 따라서 일반
`ProtobufSerializer<T>`는 type identity를 증명한다고 말하지 않는다. identity가
필요한 경로는 `ProtobufAnySerializer<T>`의 `Name`/type URL과 caller-owned
namespace를 함께 사용한다.

## 호환성, schema 변경, 롤백

- envelope version `1`은 metadata contract version이며 `.proto` schema version과
  동일하지 않다.
- field 추가는 Protobuf의 unknown-field 규칙과 application schema policy를
  따른다. required 의미를 새로 만들거나 field number를 재사용하지 않는다.
- incompatible schema, message rename/package 변경, `Name::type_url` 변경은
  새 cache namespace 또는 새 adapter ID를 사용하고 automatic fallback을
  추가하지 않는다.
- `postcard-v1`, `json-v1-*`, `protobuf-v1-*`, `protobuf-any-v1-*`처럼 caller가
  namespace를 분리한다. library는 cache eviction, migration, rollback,
  encryption, compression을 관리하지 않는다.
- rollout은 새 writer를 별도 namespace에 쓰고 reader가 검증된 old/new
  namespace를 명시적으로 읽는 방식으로 한다. 실패 시 cache miss/rebuild 또는
  caller-owned rollback을 선택하며 payload bytes를 log에 남기지 않는다.
- gRPC/tonic transport는 이 adapter의 API에 포함하지 않는다. gRPC generated
  message를 같은 `prost::Message` target으로 사용할 수는 있지만 channel,
  service, status, retry lifecycle은 별도 crate/issue 경계다.

### 기존 trait 사용자 migration

Serde 기반 generic caller가 trait bound를 암묵적으로 사용했다면 자신의 함수
signature에 필요한 `Serialize`/`DeserializeOwned`를 명시한다. 기존
Postcard/JSON impl에는 bound가 남으므로 behavior 변화는 없다. Protobuf caller는
Serde derive 없이 `Message` bound만 제공한다. 이 migration은 public trait
Rustdoc, compile-fail example, workspace test로 확인한다.

## representative fixture와 benchmark 경계

### compatibility fixture

test-only fixture는 generated-style `AccountProfile` message를 사용한다. 최소
필드는 stable field number를 갖는 scalar, repeated string, nested message와
optional-like presence를 포함한다. fixture는 다음을 증명한다.

- `ProtobufSerializer<AccountProfile>`의 typed round-trip;
- known wire bytes를 decode하고 다시 encode하는 compatibility check;
- unknown field가 application policy에 따라 보존/무시되는지의 명시적 결정;
- `ProtobufAnySerializer<AccountProfile>`의 expected type URL round-trip;
- 다른 `Name` target에 대한 type URL 거부;
- gRPC service/client 없이 generated message boundary만 사용한다는 문서.

fixture가 실제 `.proto` code generation을 사용하면 test/build scope에서
`prost-build`와 `enable_type_names()`을 명시하고, 그렇지 않으면 수동 `Name`
impl을 fixture에만 둔다. production adapter가 build script나 protoc 설치를
요구해서는 안 된다.

### #118 benchmark

기존 `docs/benchmark/serialization-0.5.0-*` artifact와
`serialization-0.5.0-v1` fixture manifest는 보존한다. 새 실행은 다음 별도
artifact를 만든다.

- `docs/benchmark/serialization-0.5.2-rust.csv`
- `docs/benchmark/serialization-0.5.2-rust.md`
- `docs/benchmark/raw/serialization-0.5.2-rust.txt`

동일 fixture ID, payload provenance, iteration policy와 CSV schema에서
`postcard`, `serde_json`, `prost` 행을 비교한다. 각 adapter의 encode/decode
bytes, total ns, ns/op, throughput, allocation instrumentation 여부와 timing
provenance를 함께 기록한다. 0.5.0 Postcard 결과를 새 실행으로 덮어쓰거나
서로 다른 fixture를 “동일 조건”으로 부르지 않는다.

setup-cost 표는 production latency와 분리해 다음을 기록한다.

- feature 조합별 `cargo build --workspace --locked` 또는 focused build 명령;
- `cargo tree`에서 새 normal dependency와 optional edge;
- cold/warm build wall time, Rust/Cargo/toolchain 정보;
- `prost`/`prost-types`의 codegen 또는 runtime surface가 benchmark binary에
  포함되는지;
- allocation measurement를 하지 않았으면 그 사실.

이는 dependency 선택 비용을 추적하는 운영 지표이며 wire throughput의 대체
값이 아니다.

## failure mode와 대응

| failure mode | 감지 시점 | 안전한 결과 | caller 대응 |
| --- | --- | --- | --- |
| protobuf metadata를 Postcard adapter에 전달 | decode 전 metadata validation | `AdapterIdMismatch`/`FormatMismatch`, payload-free | cache miss 또는 namespace 오류 수정 |
| truncated/oversized untrusted bytes | size validation 또는 `Message::decode` | `PayloadSizeLimitExceeded`/`MalformedInput` | drop, metric, bounded rebuild; raw bytes log 금지 |
| wire-compatible wrong target | parser 성공 가능 | 일반 mode는 성공을 identity 증명으로 해석하지 않음 | schema fingerprint/namespace 또는 Any mode 사용 |
| Any type URL mismatch | `Any::to_msg` | typed malformed/adapter error | 해당 namespace를 miss 처리하고 writer/reader 배포 정렬 |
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
- [ ] corrupted, truncated, oversized, wrong metadata input이 typed,
  payload-free error로 구분된다. wrong-target fixture는 incompatible wire
  target 또는 Any type URL mismatch를 사용하고, wire-compatible한 다른
  message는 정적으로 판별할 수 없다는 제한을 별도 assertion으로 고정한다.
- [ ] 일반 mode는 caller-supplied static target만 사용하고 dynamic registry나
  payload-selected type loading을 제공하지 않는다.
- [ ] `protobuf-any`를 끄면 Any API와 `prost-types`가 compile surface에
  나타나지 않는다.
- [ ] Any mode는 `Name`/type URL mismatch를 거부하고 known target만 decode한다.
- [ ] 기존 Postcard/JSON contract test와 format-neutral trait migration test가
  통과한다.
- [ ] root facade feature, focused crate feature, README/Rustdoc feature naming이
  일치한다.
- [ ] 0.5.0 benchmark baseline을 보존하고 0.5.2 binary/JSON/Protobuf 비교와
  setup cost를 재현 가능한 artifact로 남긴다.
- [ ] gRPC service/client, Avro/Fory, dynamic registry가 diff와 문서 범위를
  벗어나지 않는다.

## DoD 초안

1. `prost`/`prost-types` optional dependency와 root facade feature가 additive로
   연결된다.
2. format-neutral serialization traits와 기존 Serde adapter의 bound가
   문서·테스트와 함께 정리된다.
3. `ProtobufSerializer<T>`와 opt-in `ProtobufAnySerializer<T>`가 metadata 선검증,
   typed decode, payload-free error를 구현한다.
4. representative compatibility fixture, negative/security tests,
   compile-fail/Rustdoc example이 추가된다.
5. README, crate docs, `WIP.md`, CHANGELOG가 한국어 public contract를
   반영하고 gRPC/non-goals를 분리한다.
6. #118 benchmark artifact와 setup-cost evidence가 0.5.0 baseline을 보존한 채
   생성된다.
7. Step 6-R/7-R, `P0=0 P1=0`, exact-head CI와 PR DoD evidence가 workflow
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

### 기존 Serde bound 유지와 Protobuf 전용 trait 복제

`ProtobufSerializer<T>`만을 위한 별도 trait를 만들면 common metadata/error는
공유해도 `BinarySerializer`/test support/Rustdoc 사용법이 둘로 갈라진다.
기존 trait 선언의 Serde bound를 제거하고 adapter impl에 bound를 내리는 편이
호출자에게 additive하며, 변경 폭은 contract test와 migration note로 통제한다.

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
| SPW-04 API·보안·호환성·실패 모드가 실행 가능함 | 완료 | feature layout, static/Any 경계, failure table, migration |
| SPW-05 테스트·benchmark·DoD가 검증 가능함 | 완료 | command matrix, fixture, #118 artifacts, workflow gate |

이 문서는 사용자 검토 및 2-R 결과 전에는 최종 승인 문서로 간주하지 않는다.
2-R에서 trait 완화의 semver 영향, `prost` feature/derive dependency, Any error
mapping, benchmark setup-cost 재현성을 우선 검증한다.

