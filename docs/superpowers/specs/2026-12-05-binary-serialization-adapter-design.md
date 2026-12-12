# 내부 cache용 binary serialization adapter 설계

날짜: 2026-12-05
상태: 승인됨, Step 2-R 검토 및 사용자 승인 완료
범위: 이슈 #111, 마일스톤 `0.5.0`, `crates/serialization`

## 결정 요약

첫 binary adapter는 Rust 내부 cache를 우선하는 `postcard` adapter로 정한다.
구현은 안정 버전 `postcard` 1.1 계열(`~1.1.3`)을 사용하고, `postcard`의 기본
feature를 끄고 `alloc`만 명시한다. 현재 registry에는 `postcard` 2.0.0-rc.2도
보이지만 `0.5.0`은 release candidate를 안정된 기본선으로 채택하지 않는다.

adapter는 기존 `Serializer<T>`, `Deserializer<T>`, `BinarySerializer<T>`와
`SerializationConfig`/`PayloadMetadataPolicy`를 연결한다. payload 안에 Rust
타입 이름이나 동적 registry를 넣지 않고 `PostcardSerializer<T>`의 타입 매개변수로
대상 타입을 고정한다. 따라서 이 adapter의 type mismatch 계약은 다음 두 층으로
나뉜다.

- 호환되지 않는 대상 타입은 `postcard` decode 실패를 typed malformed input으로
  반환한다.
- 컴파일 시점 adapter 타입이 `T`를 고정하므로, `PostcardSerializer<A>`를
  `Deserializer<B>`로 사용하는 경로는 성립하지 않는다.

Postcard는 schema-driven 형식이므로 구조적으로 우연히 읽히는 다른 타입까지
runtime type identity로 구분한다고 주장하지 않는다. 정확한 type fingerprint가
필요한 저장소는 별도 metadata 확장 이슈로 분리한다.

## 문제와 목표

`crates/serialization`에는 현재 형식 ID, payload metadata, trust profile, typed
error, serializer/deserializer trait가 있지만 concrete binary adapter가 없다.
이슈 #111은 다음을 제공해야 한다.

- 내부 cache에 적합한 작은 binary payload adapter를 하나 선택한다.
- adapter 의존성을 명시적 opt-in feature로 둔다. root crate와
  `bluetape-rs-serialization`의 기본 feature 집합은 바꾸지 않는다.
- 실제 바이트 크기와 metadata의 `payload_size`를 일치시킨다.
- decode 전에 format, content type, version, trust profile, adapter ID, payload
  size를 기존 정책으로 검증한다.
- 잘못된 입력, 잘린 입력, 후행 바이트, 빈 입력, 한도 초과를 payload 바이트를
  오류 메시지에 넣지 않고 typed error로 처리한다.
- Rustdoc과 테스트로 사용법, 신뢰 경계, cross-language 비목표를 설명한다.

## 저장소 기준선

현재 구현과 계약은 다음과 같다.

- `crates/serialization/src/traits.rs`는 `Serializer<T>`와
  `Deserializer<T>`를 호출자가 제공한 Rust 타입에 연결한다.
- `SerializationConfig` 기본값은 `application/octet-stream`, payload version
  `1`, `StaticallyTyped`, 16 MiB payload 한도다.
- `SerializedPayload::new`는 metadata의 `payload_size`와 실제 `Vec<u8>` 길이를
  검증한다.
- `PayloadMetadataPolicy::validate`는 format, content type, version, trust
  profile, adapter ID, payload size를 decode 전에 검사한다.
- `crates/serialization`의 기본 feature는 비어 있고 root의 `serialization`
  feature도 기본 집합에 포함되지 않는다.
- 기존 계약 테스트와 workspace 기준선은 이 adapter 변경 없이 통과한다.

이 문서는 위 계약을 확장하지만, metadata envelope의 의미나 root 기본 feature
정책을 다시 정의하지 않는다.

## 후보 비교

버전과 유지보수 상태는 2026-12-05에 `cargo info`와 공식 문서에서 확인한
관찰값이다. registry와 upstream 상태는 이후 바뀔 수 있으므로 구현 시
`Cargo.lock`과 live 문서를 다시 확인한다.

| 후보 | 내부 cache 적합성 | 유지보수/의존성 | 오류·호환성 경계 | 결정 |
| --- | --- | --- | --- | --- |
| `postcard` 1.1.3 | Serde 기반, varint 중심의 작은 schema-driven payload, `alloc` opt-in | `postcard`와 `serde`만으로 좁은 선택 가능. 안정 1.1.x line(`~1.1.3`)을 사용하고 2.0.0-rc.2는 보류 | self-describing하지 않으므로 타입 계약을 호출자가 가져야 함. `from_bytes`는 잔여 바이트를 버리므로 `take_from_bytes` 후행 검사 필요 | **채택** |
| `bincode` 2.0.1 / 3.0.0 | compact하고 config가 명시적이면 cache에 맞음 | 2.x는 `serde`가 선택적이고 config 일치가 필요하지만, 현재 latest 3.0.0 문서는 개발 중단·최종 release 상태를 명시함 | metadata/versioning이 형식에 내장되지 않음. 유지보수 리스크가 내부 기본선보다 큼 | 제외 |
| `rmp-serde` 1.3.1 | MessagePack 상호운용성과 map/struct 모드 제공 | `rmp`와 `serde` 의존성. 최근 안정 release이며 upstream 활동이 있음 | 다언어·self-describing 이점이 있지만 내부 cache의 최소 바이트 목표에는 wire/type metadata와 설정 선택지가 더 큼 | 후속 후보 |
| `ciborium` 0.2.2 | CBOR의 다언어 상호운용, lossless numeric encoding | `ciborium-io`, `ciborium-ll`, `serde`로 구성되지만 마지막 stable release가 오래됨 | 범용 CBOR semantics와 map 표현은 유용하나 Rust 내부 cache의 최소 계약보다 넓음 | 후속 후보 |

### 선택 기준

이번 선택은 절대적인 처리량 순위가 아니다. #118이 동일한 fixture와 실행
조건으로 후보별 size/encode/decode를 측정하기 전까지 benchmark 우위를
주장하지 않는다.

- **compactness:** 내부 cache에서 envelope metadata와 실제 payload를 함께
  저장할 때 바이트를 줄인다.
- **maintenance:** 안정 release와 명확한 upstream 상태를 우선한다. 현재
  bincode latest의 유지보수 중단 공지는 기본 adapter 후보에서 제외할 충분한
  이유다.
- **dependency cost:** `serde`에 작은 adapter 의존성만 추가하고, 기본 feature
  또는 무거운 runtime/backend 의존성을 늘리지 않는다.
- **error quality:** decode 실패, metadata mismatch, size limit을 기존 typed
  `SerializationError`로 분리한다.
- **compatibility scope:** 0.5.0은 Rust 내부 cache다. MessagePack/CBOR의
  cross-language 장점은 후속 이슈에서 별도 schema와 fixture로 검증한다.

## 제안 API와 모듈 경계

### feature와 의존성

`crates/serialization/Cargo.toml`에 다음 경계를 추가한다.

```toml
[features]
default = []
postcard = ["dep:postcard"]

[dependencies]
postcard = { workspace = true, optional = true, default-features = false, features = ["alloc"] }
```

workspace root의 `[workspace.dependencies]`에도
`postcard = { version = "~1.1.3", default-features = false }`를 추가한다.
crate-local dependency만 별도로 버전을 선언하지 않고, `Cargo.lock` 갱신과
`--locked` 검증이 같은 dependency source를 사용하게 한다.

root `bluetape-rs`에는 `serialization-postcard` feature를 추가한다.
이 feature는 `serialization`과 `bluetape-rs-serialization?/postcard`만
활성화하며, root `default`는 변경하지 않는다. 직접 crate 사용자는
`features = ["postcard"]`, root facade 사용자는
`features = ["serialization-postcard"]`를 명시해야 한다.

직접 crate의 Rustdoc 정상 경로는 다음 형태로 고정한다.

```rust
use bluetape_rs_serialization::PostcardSerializer;

let serializer = PostcardSerializer::<u32>::new_default()?;
# Ok::<(), bluetape_rs_serialization::SerializationError>(())
```

root facade 사용자는 같은 타입을
`bluetape_rs::serialization::PostcardSerializer`에서 가져온다. 두 예제 모두
각각 `postcard` 또는 `serialization-postcard` feature를 켠 경우에만 컴파일한다.

### adapter 타입

새 모듈은 `crates/serialization/src/postcard.rs`로 둔다.

공개 경계는 `#[cfg(feature = "postcard")] mod postcard;`와
`#[cfg(feature = "postcard")] pub use postcard::PostcardSerializer;`로
고정한다. feature가 꺼진 직접 crate에는 이 symbol이 없고, root facade의
`serialization-postcard`를 켠 caller는 `bluetape_rs::serialization::PostcardSerializer`
경로를 사용한다.

```rust
pub struct PostcardSerializer<T> {
    config: SerializationConfig,
    marker: PhantomData<fn() -> T>,
}
```

구체적인 공개 메서드는 다음 계약을 따른다.

- `PostcardSerializer::<T>::new_default() -> Result<Self, SerializationError>`는
  format/adapter ID `postcard`, content type `application/octet-stream`,
  envelope version `1`, `StaticallyTyped`, 기본 16 MiB 한도를 사용하는
  canonical 정상 경로다. `T`에는 constructor 단계의 추가 bound가 없고,
  `Serializer<T>`/`Deserializer<T>` 구현에서 각각 `Serialize`/
  `DeserializeOwned` bound를 적용한다.
- `PostcardSerializer::<T>::new(config)`은 config의 format과 adapter ID가
  `postcard`인지, payload version이 현재 지원하는 `1`인지, trust profile이
  `TrustedInternal` 또는 `StaticallyTyped`인지 검증하고, 아니면
  `InvalidConfig`를 반환한다. `AllowListedTypes`는 payload가 runtime type을
  선택하지 않는 이 adapter와 의미가 맞지 않으며,
  `UnsafeLegacyCompatibility`는 migration-only이므로 둘 다 별도 설계 없이
  허용하지 않는다.
- `config()`는 adapter가 사용하는 불변 설정을 반환한다.
- `Serializer<T>` 구현은 `postcard::to_allocvec`로 소유된 bytes를 만들고,
  `SerializationConfig::metadata_for_size`로 metadata를 만든 뒤
  `SerializedPayload::new`를 반환한다.
- `Deserializer<T>` 구현은 먼저 `expected_metadata().validate`를 호출하고,
  그 다음 `postcard::take_from_bytes`를 사용한다.
- `take_from_bytes`가 반환한 remainder가 비어 있지 않으면 decode를 실패시킨다.
  한 payload에 여러 postcard 값을 이어 붙이는 framing은 이 adapter의 계약이
  아니다.
- `BinarySerializer<T>`는 기존 blanket implementation을 통해 제공한다.

adapter의 format ID와 adapter ID는 모두 `postcard`로 한다. content type은
기존 기본값 `application/octet-stream`을 사용한다. metadata version은 Postcard
wire version이 아니라 cache envelope version이다. 이 첫 adapter는 envelope
version `1`만 지원한다. `PayloadMetadataPolicy`의 하위 버전 허용 의미론과
혼동하지 않도록 constructor가 version `1` 이외의 config를 거부하고, version
`1`보다 낮거나 높은 payload는 각각 현재 계약에서 유효하지 않거나 지원하지
않는 것으로 테스트한다. 이후 schema가 바뀌면 새 adapter ID 또는 새 cache
namespace와 별도 설계 검토를 거친다.

`SerializationConfig`에는 concrete adapter가 자신의 ID를 검증할 수 있도록
`adapter_id()` read-only accessor를 추가한다. 이 accessor는 새 registry나
동적 dispatch를 만들지 않는다.

### encode/decode 순서

```text
caller value
  -> postcard::to_allocvec
  -> config.metadata_for_size(bytes.len())
  -> SerializedPayload::new(bytes, metadata)

SerializedPayload
  -> metadata_policy().validate(metadata)
  -> payload.bytes().len() is already consistent with metadata
  -> postcard::take_from_bytes
  -> remainder == empty
  -> T
```

decode는 metadata 정책을 먼저 적용하므로 한도 초과 payload가 deserializer에
도달하지 않는다. encode는 `postcard::to_allocvec`가 완료된 뒤 결과 바이트 길이를
검사하여 16 MiB를 초과하면 거부한다. 이 검사는 허용되는 payload 크기 계약이지
직렬화 중간 allocation이나 사용자 정의 `Serialize`의 CPU/메모리 사용량을
제한하는 hard resource bound가 아니다. bounded writer/preflight는 별도 보안
설계로 남기며, oversized encode 회귀 테스트와 Rustdoc에 이 한계를 명시한다.
Postcard의 schema-driven 길이 값은 실제 input slice에서 읽을 수 있어야 하며,
input 자체는 config 한도로 제한한다. 별도 arbitrary-depth/type registry/압축
해제 경로는 이번 adapter에 추가하지 않는다.

## 오류 매핑과 신뢰 경계

| 상황 | 결과 |
| --- | --- |
| format/content type/version/trust/adapter ID mismatch | 기존 `SerializationError` mismatch 변형 |
| metadata 또는 실제 bytes가 max payload size 초과 | `PayloadSizeLimitExceeded` |
| postcard encode 실패 | `redacted_adapter_failure`를 사용한 `AdapterFailure` |
| 잘린 bytes, 잘못된 varint/UTF-8, 잘못된 enum/option | `MalformedInput` (`deserialize`, `postcard`) |
| 유효한 값 뒤의 후행 bytes | `MalformedInput` (`trailing bytes`) |
| 빈 input | 대상 `T`에 따라 postcard가 판단한다. unit-like `T`의 빈 encoding은
  허용할 수 있고, 일반 값은 `UnexpectedEnd`를 `MalformedInput`으로 반환한다. |
| 구조적으로 우연히 읽히는 다른 Rust type | wire-level type identity를
  주장하지 않는다. compile-time `PostcardSerializer<T>` 경계와 호출자
  metadata policy가 책임진다. |

모든 오류의 `Display`, `Debug`, `source()`에는 원시 payload bytes나 snippet을
포함하지 않는다. postcard source error는 payload 안전성을 별도로 증명하기
전까지 redacted source로 감싼다. 이 adapter의 기본 신뢰 경계는 caller가
정적으로 제공한 Rust target인 `StaticallyTyped`이며, private cache 용도의
`TrustedInternal`도 runtime type selection 없이 같은 경계를 따른다. `AllowListedTypes`
와 `UnsafeLegacyCompatibility`는 이 adapter에서 허용하지 않는다. untrusted input을
안전한 객체 역직렬화로 승격하지 않는다.

## 운영·혼합 버전·롤백 계약

- adapter를 활성화하는 caller는 기존 cache와 분리된 versioned namespace 또는
  key prefix를 소유해야 한다. 예를 들어 `postcard-v1`을 format/adapter/trust/
  envelope version이 바뀔 때마다 새로 만든다. Rust 타입이 구조적으로 우연히
  호환되더라도 type/schema version을 namespace에 포함하지 않으면 안 된다.
- mixed-version 배포에서는 기존 binary와 새 `postcard` binary가 같은 namespace를
  읽거나 쓰지 않는다. 이 adapter는 이전 namespace로 fallback하거나 다른
  adapter의 payload를 조용히 해석하지 않는다.
- metadata mismatch, malformed input, trailing bytes, 또는 corruption은
  adapter의 typed error로 반환한다. adapter에는 cache eviction 정책이 없으며,
  caller의 최소 통합 계약은 이를 payload-free diagnostic과 함께 cache miss로
  분류하는 것이다. evict/rebuild/alert는 caller 정책에 따라 추가할 수 있지만,
  원시 바이트를 로그나 오류에 넣지 않는다.
- rollout은 opt-in feature를 켠 새 binary가 새 namespace에만 쓰는 방식으로
  시작한다. rollback은 feature를 끄고 이전 namespace를 사용하는 방식이며,
  자동 migration이나 삭제는 수행하지 않는다. namespace eviction과 migration은
  caller-owned 후속 작업이고 이 adapter 구현 범위에는 없다.

## 테스트 계약

이슈 #111의 adapter 테스트는 `crates/serialization/tests/postcard.rs`에 둔다.

- `PostcardSerializer<T>`의 struct/enum/bytes round-trip.
- 소형, 중형, max-size 경계 payload의 encode/decode.
- malformed/truncated bytes, bad varint, invalid UTF-8, invalid enum/option.
- valid value 뒤의 trailing bytes가 fail-closed 되는지 검증.
- unit-like empty encoding과 일반 타입의 empty input을 구분.
- `PayloadVersion::new(0)` 생성 거부, envelope version `1` metadata 수용,
  version `2` metadata decode 거부와 non-`1` config constructor 거부를
  검증.
- format, content type, version, trust profile, adapter ID mismatch가 decode
  전에 실패하는지 검증.
- metadata/actual bytes size mismatch 및 configured limit 초과.
- error `Display`/`Debug`/`source()`에 sentinel payload가 노출되지 않는지 검증.
- 16 MiB를 초과하는 encode가 결과 크기 검사에서 거부되고, 이 한계가 hard
  allocation bound가 아님을 문서화했는지 검증.
- `TrustedInternal`/`StaticallyTyped` trust profile은 허용되고
  `AllowListedTypes`/`UnsafeLegacyCompatibility`는 constructor에서 거부되는지
  검증.
- 구조적으로 호환되는 잘못된 대상 타입과 type/schema namespace 의존성을
  Rustdoc 및 caller-facing README에서 설명.
- canonical `new_default()` 경로와 직접 crate/root facade의 feature-gated 공개
  경로를 compile/doctest로 검증.
- compile-fail 또는 Rustdoc 예제로 `PostcardSerializer<A>`와
  `Deserializer<B>`의 type-bound 경계를 설명.
- `postcard` feature가 없을 때 기본 crate와 root default build가 adapter를
  끌어오지 않는지 검증.

구현 시 갱신할 문서 산출물은 root `README.md`/`README.ko.md`,
`crates/serialization/README.md`/`README.ko.md`, `WIP.md`/roadmap, 그리고 공개
adapter Rustdoc이다. 각 문서는 opt-in feature,
cache namespace/rollback, trusted-internal-only 경계, cross-language 비목표와
후행 바이트 거부를 같은 의미로 설명해야 한다.

다음 항목은 이 이슈의 범위가 아니다.

- #112의 공용 binary serialization test utility.
- #118의 저장소 간 fixture, benchmark harness, 성능 보고서.
- MessagePack/CBOR cross-language fixture와 schema evolution.
- cache eviction, namespace migration, compression, remote backend integration.

## 수용 기준

- [ ] 후보 비교가 compactness, maintenance, dependency cost, error quality,
      compatibility를 근거 링크와 함께 기록한다.
- [ ] `postcard` stable 1.1.x line(`~1.1.3`)과 opt-in `postcard` feature가
      설계에 고정된다.
- [ ] root default feature는 변하지 않고, 직접 crate/root facade의 opt-in
      경로가 명시된다.
- [ ] `PostcardSerializer<T>`가 기존 metadata/error/trait 계약을 재사용하며,
      payload type을 동적으로 선택하지 않는다.
- [ ] workspace dependency source와 crate-local optional feature 선언이
      일치하고, `Cargo.lock`을 갱신한 뒤 `--locked` 검증을 수행한다.
- [ ] decode는 metadata validation과 size bound를 먼저 적용하고 trailing
      bytes를 거부한다.
- [ ] empty input, type mismatch, malformed input의 의미가 문서화된다.
- [ ] envelope version `1` exact boundary, mixed-version namespace, mismatch
      action, opt-in rollout/rollback이 문서화된다.
- [ ] root `README.md`/`README.ko.md`, `crates/serialization/README.md`/
      `README.ko.md`, `WIP.md`/roadmap, adapter Rustdoc의 갱신 범위가 구현
      계획과 수용 기준에 연결된다.
- [ ] #118의 동일 fixture size/time/throughput/caveat evidence를 구현 범위
      밖의 blocking dependency로 소비하며, evidence 링크 없이는 이슈를 닫지
      않는다.
- [ ] 구현 계획은 위 테스트를 red-green 순서로 수행하고
      `cargo fmt --all --check`, `cargo test --workspace --all-features --locked`,
      `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`,
      `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
      --locked`, `git diff --check`를 검증한다.

## 채택하지 않은 접근법

### `bincode`를 기본 adapter로 채택

`bincode` 2.x의 compact encoding과 명시적 config는 기술적으로 맞지만,
현재 latest 3.0.0 문서가 개발 중단과 최종 release임을 명시한다. 내부 cache의
기본선은 유지보수 중단이 확인된 upstream에 묶이지 않아야 한다.

### `rmp-serde`를 첫 adapter로 채택

MessagePack은 다언어 경계에 좋은 선택이다. 그러나 #111의 목표는 먼저 Rust
내부 cache이고, map/struct mode와 cross-language schema 정책을 지금 함께
결정하면 최소 adapter의 계약이 커진다. #118과 후속 interop 이슈에서 같은
fixture로 비교한다.

### `ciborium`을 첫 adapter로 채택

CBOR은 범용 wire compatibility가 강점이지만, 현재 내부 cache에는 필요한
범위보다 넓은 semantics와 오래된 stable release 상태가 있다. cross-language
payload가 제품 요구가 될 때 재평가한다.

### payload에 Rust type name 또는 동적 registry 저장

타입 이름을 payload에 저장하면 cache bytes가 커지고 rename/namespace 변경에
취약해진다. 또한 payload가 역직렬화 타입을 선택하는 경계가 되어
`StaticallyTyped` 신뢰 모델을 깨뜨린다. 이번 adapter는 Rust generic type과
metadata policy로 책임을 분리한다.

## 후속 작업과 위험

- Postcard는 self-describing하지 않으므로 Rust 타입 변경은 cache namespace 또는
  metadata version migration으로 처리해야 한다. 자동 fallback이나 조용한
  `None` 대체는 허용하지 않는다.
- `usize`/`isize`, internally tagged enum, custom `serde` attribute 같은
  wire compatibility 제약은 README와 adapter Rustdoc에 구체적으로 적는다.
- #118은 이 결정을 compactness 측정으로 검증하지만, benchmark 한 번으로
  안정성·보안·호환성 결론을 확대하지 않는다.
- untrusted remote payload, authenticated envelope, encryption, compression은
  별도 보안/transport 설계가 필요하다.

## 근거 원장

| 근거 | 확인 내용 |
| --- | --- |
| [`postcard` 1.1.3 crate 문서](https://docs.rs/crate/postcard/1.1.3) | `serde` 호환 binary message library, `alloc`/`use-std` 선택 feature, 안정 1.1 line |
| [`postcard::from_bytes`](https://docs.rs/postcard/1.1.3/postcard/fn.from_bytes.html) | 첫 값을 읽은 뒤 unused portion을 반환하지 않음. 따라서 adapter에서 사용하지 않음 |
| [`postcard::take_from_bytes`](https://docs.rs/postcard/1.1.3/postcard/fn.take_from_bytes.html) | decode 후 remainder를 반환하므로 후행 바이트를 fail-closed로 검사할 수 있음 |
| [Postcard 1.1 wire specification](https://postcard.rs/wire/1.1/) | schema-driven wire contract, self-describing하지 않음, 안정된 1.x wire 문서 |
| [`rmp-serde` 1.3.1 crate 문서](https://docs.rs/crate/rmp-serde/1.3.1) | MessagePack/Serde adapter와 `rmp` 의존성 |
| [`msgpack-rust` upstream](https://github.com/3Hren/msgpack-rust) | `rmp-serde`가 속한 pure-Rust MessagePack 구현과 upstream 활동 경계 |
| [`ciborium` 0.2.2 crate 문서](https://docs.rs/crate/ciborium/0.2.2) | CBOR/Serde adapter, `ciborium-io`·`ciborium-ll`·`serde` 의존성 |
| [`bincode` 2.0.1 crate 문서](https://docs.rs/crate/bincode/2.0.1) | compact binary 형식, config 일치와 metadata/version 부재 |
| [`bincode` latest crate 문서](https://docs.rs/crate/bincode/latest) | 현재 latest가 유지보수 중단·최종 release라고 명시 |
| 로컬 `cargo info` 실행 | 2026-12-05 registry 관찰: `postcard` latest `2.0.0-rc.2`, stable `1.1.3`; `rmp-serde` `1.3.1`; `ciborium` `0.2.2`; `bincode` `3.0.0` |

## 문서 검토 기록

- **SPW-01:** 대상은 Rust maintainers와 이후 adapter 구현자이며, 목표는
  후보 선택과 구현 경계를 고정하는 것이다.
- **SPW-02:** 문서에는 문제, 후보 비교, 선택 기준, API/feature 계약, 오류,
  테스트, 비목표, 근거 원장을 포함했다.
- **SPW-03:** 한국어 기술 문체·용어 일관성 검토를 적용했고, 코드 토큰·crate
  이름·명령·URL은 원문을 유지했다.
- **SPW-04:** 후보별 주장과 로컬 계약 주장을 표와 근거 원장에 연결했다.
- **SPW-05:** 파일을 저장한 뒤 제목, 상태, feature 이름, 후보 버전, 테스트
  수용 기준, 링크를 다시 읽어 아래 구현 계획과 충돌이 없는지 확인한다.

문서 상태는 사용자 검토와 Step 2-R 독립 검토가 끝나기 전까지 `초안`이다.
