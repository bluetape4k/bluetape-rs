# `serde_json` JSON serialization adapter 설계

날짜: 2026-12-10
상태: 승인됨 — Step 2-R PASS 및 사용자 승인 (2026-12-10)
범위: 이슈 #110, GitHub milestone `0.5.1`, `crates/serialization`

## 결정 요약

`bluetape-rs-serialization`에 `serde_json` 기반 `JsonSerializer<T>`를 추가한다.
기존 `Serializer<T>`/`Deserializer<T>`와 `SerializedPayload` 경계를 재사용하고,
기본 인코드·디코드 경로는 소유한 JSON UTF-8 bytes를 반환하거나 소비하는
bytes-first API로 고정한다. JSON은 `0.5.0`의 Postcard binary adapter를
대체하지 않으며 root crate의 기본 feature에도 들어가지 않는다.

문자열을 사람이 읽어야 하는 경로에는 `serialize_to_string`과
`deserialize_unenveloped_from_str`를 추가한다. 두 메서드도 `T`를 compile-time에 고정하고
payload 크기 제한과 typed error 계약을 따른다. 다만 문자열 경로는
`SerializedPayload` envelope을 만들지 않으므로 cache 저장 경로가 아니라
inspection·CLI 출력과 같은 명시적인 human-readable 보조 경로다. 반환된
문자열은 성공 경로에서 원문 JSON을 포함할 수 있으므로 caller는 민감정보나
terminal control character를 무조건 로그에 남기지 말고 필요한 redaction을
적용한다.

JSON metadata는 다음 값으로 고정한다.

| 항목 | 값 | 의미 |
| --- | --- | --- |
| format | `json` | payload 형식 식별자 |
| content type | `application/json` | JSON UTF-8 문서의 media type |
| adapter id | `serde_json` | concrete backend 식별자 |
| envelope version | `1` | `serde_json` wire version이 아닌 cache envelope 버전 |
| 기본 trust profile | `StaticallyTyped` | payload가 Rust target type을 선택하지 않음 |

`TrustedInternal`도 명시적 config에서 허용하지만
`AllowListedTypes`와 `UnsafeLegacyCompatibility`는 이 typed adapter에서
허용하지 않는다. JSON의 사람이 읽을 수 있는 표현은 동적 type registry나
안전한 arbitrary object deserialization을 의미하지 않는다.

## 문제와 목표

현재 crate에는 metadata, typed error, serializer/deserializer trait와 Postcard
adapter가 있다. Issue #110은 binary foundation 다음 단계로 다음을 요구한다.

- `serde_json`을 optional dependency와 additive feature로 연결한다.
- struct와 enum을 typed JSON bytes로 왕복한다.
- invalid JSON, 잘린 JSON, invalid UTF-8, target type mismatch를
  payload-free typed error로 반환한다.
- UTF-8 문자열을 사람이 확인할 수 있는 보조 helper와 Rustdoc example을
  제공한다.
- `serde_json::Value` 또는 숨은 global default를 통해 target type을
  동적으로 선택하지 않는다.
- 기존 Postcard/binary contract, cache namespace, root default feature를
  변경하지 않는다.

JSON adapter는 사람이 읽는 payload와 다언어 연동을 위한 후속 기반을
제공하지만, 이번 이슈에서는 JSONB/binary JSON, Jackson/Fastjson parity,
Protobuf/Avro/Fory, schema registry, cross-repository benchmark 결과를
주장하지 않는다. #118의 동일 fixture size/time/readability 비교는 adapter가
병합된 뒤 별도 benchmark 흐름에서 수행한다.

## 현재 저장소 계약

- `crates/serialization/src/traits.rs`의 `Serializer<T>`는 `Serialize`를
  요구하고 `SerializedPayload`를 반환한다.
- `Deserializer<T>`는 `DeserializeOwned`를 요구하며
  `expected_metadata()`를 통해 decode 전에 metadata policy를 적용한다.
- `SerializationConfig::metadata_for_size`는 인코드 결과의 실제 byte 길이를
  16 MiB 기본 한도와 비교한다.
- `PayloadMetadataPolicy::validate`는 format, content type, version, trust
  profile, adapter ID, payload size를 adapter parser보다 먼저 검사한다.
- `SerializationError`에는 `MalformedInput`, `PayloadSizeLimitExceeded`,
  `AdapterFailure`가 있고 adapter source를 redacted로 감쌀 수 있다.
- 직접 crate의 기본 feature는 비어 있고 root `default = ["core"]`는
  serialization을 선택하지 않는다.
- 기존 Postcard adapter는 canonical metadata를 constructor에서 검사하고,
  owned bytes를 만들고, metadata를 먼저 검증한 뒤 decode한다.

따라서 JSON 구현은 새로운 registry나 공통 추상화 계층을 만들지 않고
Postcard가 이미 검증한 adapter 경계를 형식별 metadata와 parser에 적용한다.

## 후보 비교

| 후보 | 장점 | 비용·위험 | 결정 |
| --- | --- | --- | --- |
| `serde_json::to_vec`/`from_slice`를 사용하는 `JsonSerializer<T>` | Issue #110의 backend와 bytes-first 요구를 그대로 만족한다. `serde` typed target, 기존 metadata, 기존 typed error를 재사용한다. `std` 기본 feature에서 string helper도 같은 backend로 제공할 수 있다. | JSON은 Postcard보다 크고 사람이 읽을 수 있으므로 cache 기본값이 될 수 없다. parser 깊이·decoded allocation·최종 payload 크기 외 resource limit은 caller가 관리해야 한다. | **채택** |
| `serde_json::Value`를 먼저 만든 뒤 `T`로 변환 | inspection이 쉬워 보인다. | 동적 중간 표현과 추가 allocation이 생기고, explicit typed decode 경계를 흐린다. 값 단계에서 target type을 지연시키는 API가 issue의 Rust-native contract와 맞지 않는다. | 제외 |
| `to_string`/`from_str`를 canonical로 하고 bytes를 문자열에서 파생 | human-readable 호출이 간단하다. | bytes-first contract가 역전되고 문자열·bytes representation 변환 경계가 늘어날 수 있다. cache payload metadata와 text inspection의 책임이 섞인다. | 제외 |
| `simd-json`, `json5` 등 대체 backend | 특정 workload에서 처리량 또는 확장 문법을 제공할 가능성이 있다. | Issue가 지정한 기본 backend가 아니며 mutable input, 추가 dependency, 안전성·호환성 검토와 benchmark가 필요하다. | 후속 조사 |

이번 선택은 처리량 우위 선언이 아니다. `serde_json` 공식 문서가 제공하는
`to_vec`, `from_slice`, `to_string`, `from_str`, `Error::classify` 계약과
현재 crate의 typed boundary를 기준으로 한 API 선택이다. 실제 size/time
trade-off는 #118의 동일 fixture에서 측정한다.

## Dependency와 feature 경계

workspace root에 다음 optional backend를 추가한다.

```toml
[workspace.dependencies]
serde_json = "1.0"
```

`crates/serialization/Cargo.toml`은 `serde_json = { workspace = true,
optional = true }`를 선언하고 다음 feature만 노출한다.

```toml
[features]
default = []
json = ["dep:serde_json"]
postcard = ["dep:postcard"]
test-support = []
```

root facade는 다음 additive feature를 제공한다.

```toml
serialization-json = ["serialization", "bluetape-rs-serialization?/json"]
```

`serialization`, `json`, `serialization-json`은 모두 기존 default feature에
추가하지 않는다. `serde_json`의 default `std`만 사용하고
`unbounded_depth`, `preserve_order`, `arbitrary_precision`, `raw_value`,
`float_roundtrip`은 이번 adapter에서 활성화하지 않는다. `to_vec`와
`to_string`은 이 저장소의 required string/bytes helper에 `std`가 필요하므로
`default-features = false`로 바꾸지 않는다.

Root default 경계는 다음 matrix로 직접 확인한다.

```text
cargo tree -p bluetape-rs --locked
# root default = ["core"]에서도 serde_json와
# bluetape-rs-serialization이 없어야 한다.

cargo tree -p bluetape-rs --no-default-features --features serialization-json --locked
# bluetape-rs-serialization과 serde_json이 나타나야 한다.

cargo test -p bluetape-rs --locked
cargo test -p bluetape-rs --no-default-features --locked
cargo test -p bluetape-rs --no-default-features --features serialization-json --locked --test serialization_json
```

첫 번째, 세 번째, 네 번째 명령은 실제 root default와 최소 feature 집합이
JSON을 가져오지 않는다는 negative evidence이고, 두 번째와 다섯 번째 명령은
opt-in export만 활성화된다는 positive evidence다.

## 공개 API와 모듈 경계

새 모듈은 `crates/serialization/src/json.rs`로 두고
`#[cfg(feature = "json")]`에서만 module과 re-export를 노출한다.

```rust
pub struct JsonSerializer<T> {
    config: SerializationConfig,
    marker: PhantomData<fn() -> T>,
}
```

구체적인 API 계약은 다음과 같다.

- `JsonSerializer::<T>::default_config() -> Result<SerializationConfig,
  SerializationError>`는 format `json`, adapter ID `serde_json`, content type
  `application/json`, envelope version `1`, `StaticallyTyped`, 기본 16 MiB
  한도를 가진 canonical config를 반환한다. `SerializationConfig::new`의
  `application/octet-stream` 기본값을 직접 조합하지 않도록 custom size/trust
  설정은 이 factory 결과에서 시작한다.
- `JsonSerializer::<T>::new_default()`는 `default_config()`로 만든 canonical
  config를 사용한다. format `json`, adapter ID
  `serde_json`, content type `application/json`, envelope version `1`,
  `StaticallyTyped`, 기본 16 MiB 한도를 사용한다.
- `JsonSerializer::<T>::new(config)`는 format `json`, content type
  `application/json`, adapter ID `serde_json`, envelope version `1`과 trust
  profile을 모두 검증한다. `SerializationConfig::new`의 기본 content type은
  `application/octet-stream`이므로 JSON config에는 반드시
  `with_content_type(ContentType::new("application/json")?)`를 적용해야 한다.
  잘못된 content type을 포함해 canonical 값과 다른 config는
  `InvalidConfig`로 거부한다. `TrustedInternal`과 `StaticallyTyped` 외의
  profile도 같은 방식으로 거부한다.
- `config(&self) -> &SerializationConfig`는 adapter가 사용하는 immutable
  configuration을 반환한다. 기존 Postcard accessor와 같은 reference 반환
  계약을 사용한다.
- `Serializer<T>::serialize`는 `serde_json::to_vec(value)` 결과의 실제
  byte 길이로 metadata를 만들고 `SerializedPayload::new`를 반환한다.
- `Deserializer<T>::deserialize`는 `expected_metadata().validate`를 먼저
  실행하고, raw bytes가 valid UTF-8인지 확인한 뒤
  `serde_json::from_slice::<T>`를 호출한다.
- `serialize_to_string(&self, value: &T) -> Result<String, SerializationError>`
  는 `T: Serialize`에서 `serde_json::to_string` 결과를 반환하고 같은 max
  payload size를 UTF-8 byte 길이에 적용한다. 초과 시 operation은
  `Serialize`다.
- `deserialize_unenveloped_from_str(&self, input: &str) -> Result<T, SerializationError>`
  는 `T: DeserializeOwned`에서 먼저 input의 UTF-8 byte 길이를 같은 한도로
  검사한 뒤 `serde_json::from_str::<T>`를 호출한다. 초과 시 operation은
  `Deserialize`다. 이 순서는 oversized input이 parser와 decoded allocation에
  도달하기 전에 거부되도록 고정한다. 이름의 `unenveloped`는 metadata,
  trust, version 검증을 수행하지 않는 inspection 경계임을 드러낸다. 이
  메서드는 cache envelope decode를 대체하지 않는다.
- trait 구현의 `T`는 compile-time target이다. payload bytes, `Value`,
  type name, registry, fallback adapter가 target을 선택하지 않는다.

`BinarySerializer<T>`는 `Serializer<T> + Deserializer<T>`에 대한 기존 blanket
trait이므로 JSON adapter도 자동으로 이를 구현한다. 여기서 `Binary`는
Postcard 전용이라는 뜻이 아니라 `SerializedPayload`의 owned byte envelope를
양방향으로 처리한다는 기존 trait 이름을 유지한다. JSON이 root 기본 binary
format이 되거나 Postcard를 대체한다는 의미는 아니다.

문자열 helper의 이름은 `to_string`/`from_str`처럼 generic trait와 충돌하는
이름 대신 `serialize_to_string`/`deserialize_unenveloped_from_str`로 고정한다.
`unenveloped`는 문자열 helper가 cache envelope의 대체 경로가 아님을
호출부에서 드러낸다. 이번 이슈의 출력 형식은 compact JSON이며 pretty JSON
출력은 public contract로 추가하지 않는다.

## Encode/decode 순서

```text
T
  -> serde_json::to_vec
  -> config.metadata_for_size(bytes.len())
  -> SerializedPayload::new(bytes, metadata)

SerializedPayload
  -> expected_metadata().validate(metadata)
  -> std::str::from_utf8(payload.bytes())
  -> serde_json::from_slice::<T>
  -> T
```

metadata 검증이 parser보다 먼저 실행되므로 format/content type/version/trust/
adapter ID가 잘못된 payload는 JSON parser에 도달하지 않는다. UTF-8 검증도
JSON parser와 분리해 invalid raw bytes를 명시적인 `MalformedInput` reason으로
분류한다. JSON parser가 허용하는 trailing whitespace는 유효한 JSON 문서로
취급하지만, 두 JSON 문서를 이어 붙이거나 non-whitespace를 추가한 input은
backend 오류로 거부한다.

문자열 helper는 metadata validation을 수행하지 않는다. 이 경계는 의도적이다:
human-readable inspection에는 `SerializedPayload`가 없기 때문이다. cache에
저장하거나 복원할 때는 반드시 trait의 bytes/envelope API를 사용한다.

Envelope version `1`은 JSON parser나 `T`의 schema version을 뜻하지 않는다.
`JsonSerializer<T>`는 metadata에 Rust type name 또는 schema fingerprint를
넣지 않는다. caller는 예를 들어 `json-v1-account`처럼 type/schema 계약을
포함한 cache namespace를 소유하고, `T`의 필드·enum·nullability 계약이
변경되면 namespace를 바꾸거나 명시적인 migration을 실행해야 한다. Adapter는
schema 자동 감지, 이전 namespace fallback, 다른 target type 시도, registry
조회나 silent migration을 수행하지 않는다.

Rollout과 rollback도 caller가 소유한다. 새 writer는 `json-v1-<type-schema>`
namespace에만 쓰고 `postcard-v1` 또는 이전 JSON namespace와 공유하지 않는다.
Reader는 자신이 명시한 namespace만 읽으며 다른 format/version으로 fallback하지
않는다. rollback은 새 writer/feature를 끄고 이전 namespace를 다시 사용하는
방식으로만 수행하고, namespace deletion이나 migration은 별도 승인과
compatibility 검증 뒤에 실행한다.

Metadata mismatch, invalid UTF-8, malformed/truncated JSON, non-whitespace
trailing input, target data error와 **decode input** payload size rejection은
cache miss로 분류한다. caller의 최소 조치는 entry를 evict하거나 quarantine하고
기준 데이터 원본에서 rebuild한 뒤 low-cardinality reason으로 rate-limited
alert를 기록하는 것이다. 동일 payload를 무제한 재시도하거나 다른
adapter/namespace로 조용히 해석해서는 안 된다. 반대로 encode 결과의
`PayloadSizeLimitExceeded`, `serialize_to_string` 결과 초과, decode 전에
검사하는 `deserialize_unenveloped_from_str` input 초과는 아직 cache에 저장되지
않은 write/inspection 오류이므로 기존 entry를 evict하지 않는다. constructor의
`InvalidConfig`와 backend encode 실패도 cache miss가 아니라 호출자 입력 또는
write 오류다.

이 operation별 분류는 다음과 같이 고정한다.

| operation | 오류 | caller action |
| --- | --- | --- |
| `Deserialize` envelope | metadata/malformed/UTF-8/data/trailing/input-size | cache miss → evict/quarantine → source rebuild → rate-limited alert |
| `Serialize` envelope | backend failure/output-size | write 실패 반환; 기존 cache entry 보존 |
| unenveloped string decode | malformed/data/input-size | inspection 실패 반환; cache 조치 없음 |
| unenveloped string encode | backend failure/output-size | inspection/write 실패 반환; cache 조치 없음 |

library는 global subscriber나 자동 log를 설치하지 않는다. caller가 관측성을
추가할 때 허용되는 low-cardinality 필드는 format, adapter, envelope version,
operation, static reason뿐이며 raw JSON, bytes, string output, terminal control
character와 schema/type name을 metric label이나 log field에 넣지 않는다.

## 오류와 신뢰 경계

| 상황 | 결과 |
| --- | --- |
| format/content type/version/trust/adapter ID mismatch | 기존 typed mismatch 또는 `InvalidConfig` |
| encode/decode bytes가 max size 초과 | `PayloadSizeLimitExceeded` |
| raw JSON bytes가 valid UTF-8이 아님 | `MalformedInput` (`deserialize`, `serde_json`, `invalid UTF-8`) |
| 문법 오류 | `MalformedInput` (`deserialize`, `serde_json`, reason `json syntax is invalid`) |
| 잘린 JSON | `MalformedInput` (`deserialize`, `serde_json`, reason `json input is truncated`) |
| JSON data가 `T` 또는 custom `Deserialize` 계약과 맞지 않음 | `MalformedInput` (`deserialize`, `serde_json`, reason `json data is invalid`) |
| `serde_json` encode/string helper 실패 | redacted `AdapterFailure` |
| `serde_json::Error::Io`와 같이 parser가 source를 제공함 | payload를 노출하지 않는 redacted `AdapterFailure` |

`serde_json::Error::classify()`의 `Syntax`, `Data`, `Eof`, `Io` 분류는 다음
고정된 payload-free reason을 선택하는 데만 사용한다: `Syntax`는
`json syntax is invalid`, `Data`는 `json data is invalid`, `Eof`는
`json input is truncated`, `Io`는 redacted `AdapterFailure`다. `Category::Data`는
target type mismatch뿐 아니라 custom `Deserialize`의 semantic validation
실패도 포함하므로 reason을 좁은 type mismatch로 기록하지 않는다. 각 static
reason은 integration test에서 exact string으로 검증한다. `Display`, `Debug`, `source()`에
원본 JSON, invalid byte sequence, line 내용 또는 payload snippet을 넣지 않는다.
오류 reason은 static 문자열로 유지해 backend가 반환하는 입력 내용이 외부로
흘러가지 않게 한다.

`serde_json`의 기본 recursion protection은 유지한다. `unbounded_depth`를
활성화하지 않으며, `to_vec`/`to_string`이 결과를 만든 뒤 적용하는 최종
`SerializedPayload`/text 크기 제한이 parser stack depth, intermediate
allocation, decoded object allocation, serializer stack/CPU, CPU timeout을
제한한다고 주장하지 않는다. untrusted JSON은 caller가 별도의 input budget,
timeout, namespace와 cache miss 정책을 적용해야 한다. bounded writer,
bounded decode, stack budget이 필요한 경우 별도 보안 설계와 benchmark가
필요하다.

`StaticallyTyped`와 `TrustedInternal`은 type selection이나 resource policy를
정하는 metadata vocabulary일 뿐 무결성·인증·변조 방지를 제공하지 않는다.
외부에서 변조될 수 있는 저장소는 caller 또는 transport 계층이 MAC, signature,
암호화와 key rotation을 별도로 적용해야 하며, `TrustedInternal`은 통제된
배포 경계에서만 선택한다.

## 테스트 계약

직접 adapter 테스트는 `crates/serialization/tests/json.rs`에, root facade
smoke test는 `tests/serialization_json.rs`에 둔다. 모든 direct tests는
`#![cfg(feature = "json")]`로 감싸고, feature-off negative probe는
Postcard와 같은 별도 compile fixture로 유지한다.

필수 테스트는 다음과 같다.

- `new_default`의 `json`/`application/json`/`serde_json`/version `1`과
  `serialization-json` feature export
- `default_config()`에서 시작한 custom max-size/trust config가 정상적으로
  생성되고, 직접 `SerializationConfig::new`의 octet-stream config는
  `InvalidConfig`로 거부되는지 확인
- wrong `application/octet-stream` 또는 다른 content type을 `new(config)`가
  `InvalidConfig`로 거부하는지 확인
- struct, enum, `Vec<u8>`, Unicode `String`의 bytes round-trip
- `serialize_to_string`와 `deserialize_unenveloped_from_str`의 compact
  human-readable round-trip 및 알려진 DTO JSON 문자열 assertion
- string helper와 bytes path가 exact/over-limit byte size 및
  `Serialize`/`Deserialize` operation을 구분하는지 확인
- malformed JSON, truncated JSON, invalid UTF-8 raw bytes, target type mismatch
- valid trailing whitespace 허용과 non-whitespace trailing input 거부
- metadata mismatch가 parser보다 먼저 반환되는지 확인
- `deserialize_unenveloped_from_str`의 input size precheck가 parser보다 먼저
  실행되는지 확인하고, `serialize_to_string`와 bytes encode의 output size
  check는 backend 결과를 만든 뒤 수행되는 사후 제한임을 별도 검증
- `Syntax`/`Data`/`Eof`의 exact static reason과 operation을 확인
- default recursion guard를 넘는 깊은 JSON nesting이 panic 없이 typed error로
  거부되는지 확인하고, 큰 escaped string과 oversized valid/malformed string이
  parser보다 먼저 size limit으로 거부되는지 확인
- envelope decode 오류만 cache miss로 분류하고, encode/string inspection
  size/backend 오류는 기존 cache entry를 유지하는 operation matrix를 문서와
  caller-facing test/fixture로 확인
- `Display`, `Debug`, `source()`에 sentinel payload가 나타나지 않는지 확인
- `AllowListedTypes`/`UnsafeLegacyCompatibility` config 거부
- string helper 성공 output을 자동 로그하지 않으며 caller-owned redaction과
  transport integrity/authentication이 별도 책임임을 문서에서 확인

invalid UTF-8 test는 `String` target에 JSON quote와 invalid byte를 포함한
raw bytes를 전달한다. JSON의 byte-oriented `deserialize_bytes` 동작을
일반 target의 UTF-8 계약으로 오해하지 않도록 `String` 경계를 명시한다.

### #118 benchmark 연계

Issue #110은 benchmark harness를 구현하지 않는다. 병합 후 #118의
`docs/benchmark/serialization-fixtures.tsv`와
`serialization-0.5.0-v1` manifest를 canonical source로 재사용한다. JSON 결과는
같은 fixture ID·kind·size·iteration과 encode/decode 방향을 사용하고, 기존
report schema의 `encoded_bytes`, `ns/op`, `throughput_mib_s`와 실행 provenance
(source commit, toolchain, platform, CPU, timestamp, command)를 채운다.

`encoded_bytes`는 adapter가 만든 JSON bytes만 계산하고 metadata/envelope 비용은
Postcard baseline과 같은 방식으로 별도 표기한다. allocation profiler가 없는
짧은 `Instant` 측정으로 allocation 우위를 주장하지 않는다. readability는
representative compact JSON output을 같은 fixture의 semantic field와 함께
report에 보존하고, 하나의 local run으로 global default나 운영 순위를 선언하지
않는다. JSON 측정 전에는 #118의 current fixture/manifest checksum과 report
schema를 다시 읽어 drift를 차단한다.

Rustdoc example은 focused crate의 `json` feature와 root facade의
`serialization-json` feature를 각각 보여 주고, `JsonSerializer::<Account>`의
typed bytes decode와 `serialize_to_string` inspection을 한 번씩 실행한다.
예제는 `{"id":"acct-110","flags":[1,2]}`처럼 알려진 compact JSON
문자열을 확인하고, `deserialize_unenveloped_from_str`가 cache 복원용이
아님을 설명한다.

Feature-off negative probe는 `crates/serialization/tests/feature_off.rs`에
`#[cfg(bluetape_json_feature_off_probe)] use
bluetape_rs_serialization::JsonSerializer;`를 추가한다. 일반
`--no-default-features` test는 custom cfg 없이 통과하고, probe 명령은
`JsonSerializer` unresolved import로 `rc=101`이 되어 feature가 꺼진 public
surface를 직접 증명한다. 기존 Postcard probe와 같은 파일에서 별도의 custom
cfg assertion으로 JSON symbol도 독립적으로 확인한다.

## 문서와 범위 동기화

같은 계약을 다음 reader-facing 문서에 반영한다.

- `crates/serialization/README.md` 및 `README.ko.md`: focused crate 사용법,
  feature mapping, bytes-first/문자열 보조 경계, typed error, non-goal
- root `README.md` 및 `README.ko.md`: `serialization-json` opt-in과
  Postcard 기본값 불변
- root `src/lib.rs`: JSON feature Rustdoc과 facade example
- `crates/serialization/src/lib.rs`/`json.rs`: API Rustdoc
- `crates/serialization/src/traits.rs`: `BinarySerializer<T>`가
  `SerializedPayload` 기반 양방향 byte envelope convenience trait이라는
  의미를 JSON adapter와 함께 설명하는 Rustdoc
- `docs/release/2026-12-10-v0.5.1-json-readiness.md`와
  `benchmark/serialization-benchmark/README.md`,
  `benchmark/serialization-benchmark/README.ko.md`: JSON opt-in, Postcard
  baseline, #118 후속 측정 경계를 같은 문구로 유지한다.
- `CHANGELOG.md`를 수정하는 경우 `추가`/`변경`/`버그 수정` 범주와 JSON
  feature/non-goal을 EN/KR 문서와 대조한다.
- `WIP.md`: `0.5.1` JSON 작업 상태와 benchmark #118 의존성

문서에는 JSON을 추상화 또는 기본 format이라고 쓰지 않는다. `serde_json`
버전과 feature semantics는 implementation 시점의 lockfile과 공식 문서로
다시 확인한다.

## 수용 기준과 DoD

Issue #110의 완료 조건을 다음 증거로 매핑한다.

| 요구 | 증거 |
| --- | --- |
| struct/enum round-trip | direct JSON integration tests PASS |
| invalid JSON/UTF-8/type mismatch typed error | `MalformedInput` kind/operation/reason tests PASS |
| optional dependency feature | direct feature-on, root facade feature-on, feature-off probe 및 `cargo tree` |
| Rustdoc example | `cargo test --doc` 또는 workspace rustdoc PASS |
| human-readable inspection | compact JSON의 알려진 DTO output assertion과 raw/un-enveloped 경계 Rustdoc PASS; pretty output은 범위 밖 |
| no hidden default/global implication | root default/feature matrix와 docs read-back |
| quality bar | `cargo fmt --all`, targeted JSON tests, `cargo test --workspace --locked`, `cargo test --workspace --all-features --locked`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo doc --workspace --all-features --no-deps --locked`, `cargo tree -e features --locked`, `git diff --check` |
| benchmark boundary | #118의 canonical fixture/metric/provenance contract를 재사용한 same-fixture size/time/readability 비교를 후속으로 명시하고 우위 주장을 하지 않음 |

구현 전 Step 2-R 설계 review에서 performance, stability, security, Ops,
developer/API, user/caller 여섯 관점을 수집하고 P0/P1이 0인지 확인한다.
이후 user approval과 Step 3-R plan review가 통과하기 전에는 production code를
수정하지 않는다.

## 근거 원장

### 로컬 근거

- `crates/serialization/src/traits.rs` — typed serializer/deserializer와
  `SerializedPayload` 경계
- `crates/serialization/src/postcard.rs` — canonical feature-gated adapter,
  metadata-first decode, redacted errors의 현재 패턴
- `crates/serialization/src/config.rs` 및 `metadata.rs` — size limit과
  metadata policy
- `crates/serialization/src/error.rs` — `MalformedInput`과
  `redacted_adapter_failure`
- `Cargo.toml`, `crates/serialization/Cargo.toml`, `src/lib.rs` — workspace
  dependency와 root facade feature mapping
- `docs/superpowers/specs/2026-06-13-serde-0-5x-design.md` — `0.5.1` JSON
  범위와 bytes-first 방향
- live Issue [#110](https://github.com/bluetape4k/bluetape-rs/issues/110) —
  acceptance/non-goal 원문

### 공식 외부 근거

- [`serde_json 1.0.157 crate metadata`](https://docs.rs/crate/serde_json/1.0.157)
  — 2026-12-07 release와 Rust 1.71 baseline; 이 저장소의 Rust 1.85와 호환
- [`serde_json Cargo manifest`](https://docs.rs/crate/serde_json/1.0.157/source/Cargo.toml.orig)
  및 [`feature flags`](https://docs.rs/crate/serde_json/1.0.157/features) —
  default `std`, opt-in `alloc`/extra parser features
- [`serde_json::to_vec`](https://docs.rs/serde_json/1.0.157/serde_json/fn.to_vec.html),
  [`from_slice`](https://docs.rs/serde_json/1.0.157/serde_json/fn.from_slice.html),
  [`Error`](https://docs.rs/serde_json/1.0.157/serde_json/struct.Error.html),
  [`Category`](https://docs.rs/serde_json/1.0.157/serde_json/error/enum.Category.html)
  — typed conversion과 `Syntax`/`Data`/`Eof`/`Io` 분류
- [`Deserializer::disable_recursion_limit`](https://docs.rs/serde_json/1.0.157/serde_json/struct.Deserializer.html#method.disable_recursion_limit)
  — `unbounded_depth`가 stack overflow를 유발할 수 있으므로 기본 경로에서 제외

## 설계 게이트 기록

- SPW-01: PASS — Issue #110, 현재 Rust 계약, official `serde_json` source와
  대상 reader/언어를 고정했다.
- SPW-02: PASS — 경계, API, 오류, feature, 테스트, 문서, acceptance와 DoD를
  하나의 spec에 포함했다.
- SPW-03: PASS — 한국어 technical register와 용어를 적용했고 identifiers,
  commands, URLs, versions를 보존했다. Korean naturalness checklist
  `KO-01`~`KO-07`를 read-back에서 확인했다.
- SPW-04: PASS — Postcard adapter와 `0.5.x` design, live Issue #110,
  official docs의 claim-to-source를 대조했다.
- SPW-05: PASS — Step 2-R 여섯 관점 최종 판정(P0=0, P1=0), 사용자 승인,
  통합 Markdown 및 spec 최종 read-back을 확인했다.
