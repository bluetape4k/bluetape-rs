# Binary Serialization Adapter Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 이슈 #111의 승인된 설계대로 `postcard` 1.1.x 기반 Rust 내부 cache용
binary adapter를 `bluetape-rs-serialization`에 추가한다. adapter는 opt-in
feature로만 노출하고, 기존 metadata/error/trait 계약을 재사용하며, envelope
version `1`과 caller-owned cache namespace 경계를 문서와 테스트로 고정한다.

**Architecture:** workspace dependency는 `postcard = "~1.1.3"`로 고정하고
`default-features = false` 및 crate-local `alloc`만 사용한다. 직접 crate의
`postcard` feature와 root facade의 `serialization-postcard` feature를 분리해
기본 feature를 변경하지 않는다. `PostcardSerializer<T>`는
`PhantomData<fn() -> T>`와 불변 `SerializationConfig`를 소유하고,
`Serializer<T>`에서는 `postcard::to_allocvec` 후 실제 바이트 길이로 metadata를
만들며, `Deserializer<T>`에서는 metadata policy를 먼저 검증한 뒤
`postcard::take_from_bytes`의 remainder가 비었는지 확인한다. postcard는
self-describing 형식이 아니므로 Rust target type과 versioned cache namespace는
호출자 책임으로 남긴다.

**Tech Stack:** Rust 2024, MSRV 1.85, Cargo workspace feature flags,
`postcard` 1.1.3 (`alloc`), `serde`, `thiserror`, Rustdoc doctest/compile-fail,
통합 테스트, GitHub Actions의 `--all-features` 검증.

---

## 기준선과 작업 순서

설계 문서와 Step 2-R 결과는 다음 artifact가 기준이다.

- 사양: `docs/superpowers/specs/2026-12-05-binary-serialization-adapter-design.md`
- 설계 review: `docs/superpowers/reviews/2026-12-05-issue-111-binary-adapter-design-review.md`
- 대상 worktree: `.worktrees/feat-serialization-adapter-111`
- 대상 crate: `crates/serialization`
- 기준 branch/head: `develop` / `93e456e`

작업은 아래 순서로 실행한다. 각 구현 작업은 앞선 작업의 검증을 통과한
뒤에 시작하며, 테스트는 API 구현보다 먼저 작성해 RED를 확인한다.

1. dependency와 feature 경계를 추가하고 metadata accessor를 준비한다.
2. adapter 통합 테스트를 작성해 구현 부재의 RED를 확인한다.
3. adapter와 공개 export를 구현해 GREEN으로 만든다.
4. Rustdoc, README 양쪽 언어, WIP/roadmap을 같은 계약으로 갱신한다.
5. feature matrix와 workspace 품질 명령을 실행한다.
6. 구현 diff의 Step 6-R 7-Tier review 및 PR 후 Step 7-R을 수행한다.

각 단계의 파일 소유권은 겹치지 않게 유지한다. 구현자는 `Cargo.toml`,
`crates/serialization/src/**`, `crates/serialization/tests/postcard.rs`,
`crates/serialization/tests/feature_off.rs`, root `tests/serialization_postcard.rs`
를 담당하고 문서 작업자는 README/WIP만 담당한다. 문서와 코드가 충돌하면
승인된 사양의 API/feature 이름과 오류 의미를 기준으로 통합한다.

## 작업 1: workspace dependency와 feature 경계

**복잡도:** 낮음
**선행 조건:** 승인된 설계와 현재 `Cargo.toml` 기준선 확인
**수정 파일:** `Cargo.toml`, `crates/serialization/Cargo.toml`,
`crates/serialization/src/config.rs`, `crates/serialization/src/lib.rs`,
`crates/serialization/src/postcard.rs` (초기 scaffold),
`crates/serialization/tests/contracts.rs`, `Cargo.lock`

- [ ] **1.1 현재 dependency와 feature 기준선을 고정한다.**

  다음 명령을 실행하고 결과를 계획 실행 기록에 남긴다.

  ```bash
  rg -n 'serde|thiserror|postcard|bincode|rmp-serde|ciborium' \
    Cargo.toml crates/serialization/Cargo.toml
  rg -n '^default =|^serialization|^serialization-postcard|^postcard' \
    Cargo.toml crates/serialization/Cargo.toml
  ```

  기대 결과는 workspace `serde = "1.0"`와 crate의 기존 `serde`/`thiserror`
  dependency가 있고, `postcard` 및 `serialization-postcard`는 아직 없으며,
  serialization crate의 `default = []`와 root의 `default = ["core"]`가
  그대로인 것이다.

- [ ] **1.2 workspace dependency를 안정 1.1 line으로 추가한다.**

  root `Cargo.toml`의 `[workspace.dependencies]`에 다음을 추가한다.

  ```toml
  postcard = { version = "~1.1.3", default-features = false }
  ```

  crate `crates/serialization/Cargo.toml`은 다음 feature/dependency 경계를
  사용한다.

  ```toml
  [features]
  default = []
  postcard = ["dep:postcard"]

  [dependencies]
  postcard = { workspace = true, optional = true, default-features = false, features = ["alloc"] }
  serde.workspace = true
  thiserror.workspace = true
  ```

  crate에서 postcard 버전을 다시 선언하지 않는다. `serde_json`, `bincode`,
  `rmp-serde`, `ciborium`, runtime/backend, compression, Testcontainers
  dependency는 추가하지 않는다.

- [ ] **1.3 root facade의 opt-in feature를 추가한다.**

  root `Cargo.toml`의 `[features]`에 다음을 추가한다.

  ```toml
  serialization-postcard = ["serialization", "bluetape-rs-serialization?/postcard"]
  ```

  `default`에 넣지 않으며 기존 `serialization` feature의 의미를 바꾸지
  않는다. 직접 crate 사용자는 `features = ["postcard"]`, root facade 사용자는
  `features = ["serialization-postcard"]`만 사용하도록 계획한다.

- [ ] **1.4 concrete adapter가 자신의 adapter ID를 검사할 수 있도록 accessor를 추가한다.**

  `crates/serialization/src/config.rs`의 getter 영역에 다음 Rustdoc 계약을
  추가한다.

  ```rust
  /// adapter ID를 반환합니다.
  #[must_use]
  pub fn adapter_id(&self) -> &AdapterId {
      &self.adapter_id
  }
  ```

  기존 `crates/serialization/tests/contracts.rs`의
  `config_defaults_are_safe_and_explicit`에
  `assert_eq!(config.adapter_id().as_str(), "binary.primary")`도 추가해
  accessor가 단순히 선언만 된 것이 아님을 고정한다.

  새 registry, dynamic dispatch, mutable setter는 추가하지 않는다.

- [ ] **1.5 빈 feature-gated module scaffold를 추가한다.**

  lockfile을 실제 feature-on compile로 갱신할 수 있도록
  `crates/serialization/src/lib.rs`에 다음 module 선언만 추가하고,
  `crates/serialization/src/postcard.rs`에는 module-level Rustdoc만 둔다.

  ```rust
  #[cfg(feature = "postcard")]
  mod postcard;
  ```

  이 scaffold는 public symbol이나 adapter behavior를 제공하지 않는다. 작업
  3에서 같은 module을 실제 구현으로 교체하고 public re-export를 추가한다.

- [ ] **1.6 lockfile와 metadata 경계를 확인한다.**

  먼저 scaffold를 포함한 feature-on check로 lockfile을 갱신하고, 같은
  명령을 `--locked`로 반복해 고정한다.

  ```bash
  cargo check -p bluetape-rs-serialization --no-default-features --features postcard
  cargo check -p bluetape-rs-serialization --no-default-features --features postcard --locked
  cargo metadata --format-version 1 --locked --no-deps >/tmp/bluetape-rs-111-metadata.json
  cargo tree -p bluetape-rs-serialization --features postcard --locked
  git diff --check
  ```

  `cargo tree`에는 `postcard v1.1.3`과 `serde`가 나타나고, postcard의
  default feature인 `heapless-cas`는 활성화되지 않아야 한다. lockfile이
  dependency를 반영하지 못하면 `cargo metadata --locked`의 오류를 해결한
  뒤에만 다음 작업으로 이동한다.

## 작업 2: adapter 통합 테스트를 먼저 작성한다 (RED)

**복잡도:** 높음
**선행 조건:** 작업 1의 feature/dependency 경계
**생성 파일:** `crates/serialization/tests/postcard.rs`,
`crates/serialization/tests/feature_off.rs`,
`tests/serialization_postcard.rs`

- [ ] **2.1 테스트 공통 타입과 payload helper를 작성한다.**

  테스트 파일 전체는 `postcard` feature에서만 컴파일되도록 첫 줄에
  `#![cfg(feature = "postcard")]`를 둔다. `serde::{Serialize, Deserialize}`를
  derive하는 다음 타입을 사용한다.

  - `Account { id: String, flags: Vec<u8> }` — struct/bytes round-trip
  - `Status::{Ready, Failed { code: u16 }}` — enum round-trip
  - `Empty` 또는 `()` — zero-byte unit encoding
  - `OtherTarget { value: u32 }` — target type 경계 테스트

  helper는 `PostcardSerializer::<T>::new_default()`를 통해 serializer를 만들고,
  payload의 metadata와 bytes를 그대로 보존한다. metadata mismatch 테스트는
  기존 `PayloadMetadata::new`와 `SerializedPayload::new`를 사용해 format,
  content type, version, trust profile, adapter ID, payload size를 각각
  바꾼다. raw payload를 error 문자열에 넣는 sentinel
  `SECRET_PAYLOAD_MARKER`도 helper 상수로 둔다.

- [ ] **2.2 constructor와 feature surface의 실패 테스트를 작성한다.**

  다음 테스트를 먼저 추가한다.

  - `new_default_uses_postcard_v1_safe_defaults`
  - `new_accepts_trusted_internal_and_statically_typed`
  - `new_rejects_wrong_format_adapter_version_and_trust_profile`
  - `direct_feature_exposes_postcard_serializer`

  기대 RED는 `PostcardSerializer` public export가 아직 없어 feature-on 통합
  테스트가 컴파일되지 않는 것이다. 1.5의 빈 module scaffold 외에 테스트를
  우회하는 production symbol은 만들지 않는다.

  실행 명령:

  ```bash
  cargo test -p bluetape-rs-serialization --features postcard --test postcard --locked
  ```

  같은 작업에서 root package용 `tests/serialization_postcard.rs`를 생성한다.
  파일은 `#![cfg(feature = "serialization-postcard")]`로 감싸고 다음 경로를
  실제로 컴파일하는 한 개의 test를 둔다.

  ```rust
  #[test]
  fn root_facade_exposes_postcard_serializer() {
      let serializer =
          bluetape_rs::serialization::PostcardSerializer::<u32>::new_default().unwrap();
      assert_eq!(serializer.config().adapter_id().as_str(), "postcard");
  }
  ```

  이 root path test는 작업 3.5의 별도 root command로 실행한다. 직접 crate
  integration test에서 root facade path를 흉내 내지 않는다.

- [ ] **2.3 feature-off public surface의 compile-fail fixture를 추가한다.**

  `crates/serialization/tests/feature_off.rs`는 정상 test를 정의하지 않고,
  `#![allow(unexpected_cfgs)]`를 선언한 뒤 custom cfg가 전달될 때만 다음
  import를 활성화한다. 이 파일은 일반 feature matrix에서 빈 test target로
  컴파일되고, negative probe에서만 custom cfg를 켠다.

  ```rust
  #![allow(unexpected_cfgs)]

  #[cfg(bluetape_feature_off_probe)]
  use bluetape_rs_serialization::PostcardSerializer;
  ```

  작업 5.1에서 `--no-default-features`와 함께 이 fixture를 compile하여,
  `PostcardSerializer` import가 실패하는 것을 직접 증명한다. 일반 workspace
  test에는 custom cfg를 전달하지 않으므로 이 fixture는 의도적으로 빈 test
  target으로만 컴파일된다.

- [ ] **2.4 정상/실패 encode-decode 테스트를 작성한다.**

  다음 테스트는 구현 없이 먼저 작성하고, 각각의 기대 오류 kind와 operation을
  명시한다.

  - `round_trips_struct_enum_and_bytes`
  - `round_trips_small_medium_and_exact_limit_payloads`
  - `decode_rejects_truncated_bad_varint_invalid_utf8_enum_and_option`
  - `decode_rejects_trailing_bytes_fail_closed`
  - `unit_round_trip_accepts_empty_encoding`
  - `ordinary_target_rejects_empty_input_as_malformed`
  - `decode_validates_metadata_before_postcard`
  - `decode_rejects_version_zero_and_version_two_metadata`
  - `decode_rejects_metadata_size_limit_before_adapter_decode`
  - `serialized_payload_size_mismatch_is_invalid_metadata`
  - `oversized_encode_is_rejected_after_to_allocvec`

  `version 0`은 `PayloadVersion::new(0)` 생성 거부도 함께 확인하고, `version 2`
  는 metadata를 수동 구성해 `UnsupportedVersion`을 기대한다. constructor는
  non-`1` config를 `InvalidConfig`로 거부해야 한다. exact max-size encode는
  작은 custom config로 빠르게 확인하고, 별도 테스트에서
  `DEFAULT_MAX_PAYLOAD_SIZE` 길이의 `Vec<u8>`를 encode해 postcard 길이 prefix를
  포함한 결과가 16 MiB 한도를 넘으면 `PayloadSizeLimitExceeded`가 되는지
  확인한다.

  exact limit case는 fixture를 먼저 `postcard::to_allocvec`로 encode해 얻은
  `encoded.len()`을 custom config의 `max_payload_size`로 사용하고, adapter
  결과에 `payload.metadata().payload_size() == serializer.config().max_payload_size()`
  를 assertion한다. 따라서 postcard length prefix를 포함한 실제 encoded
  byte length가 한도와 정확히 일치하는지 고정한다.

  malformed fixture bytes는 구현자 판단에 맡기지 않고 다음처럼 고정한다.
  `u32`의 빈 slice와 `[0x80]`은 truncated, `u64`의 `[0x80; 10]`은 bad
  varint, `String`의 `[0x01, 0xff]`는 invalid UTF-8, 두 variant enum의
  `[0x02]`는 invalid enum discriminant, `Option<u8>`의 `[0x02]`는 invalid
  option discriminant로 사용한다. 각 fixture는 `MalformedInput`과
  `Deserialize` operation을 기대한다.

- [ ] **2.5 error redaction과 type boundary 테스트를 작성한다.**

  - `adapter_errors_do_not_expose_payload_bytes`는 sentinel을 반환하는
    custom `Serialize` 구현을 `to_allocvec`에 전달해 encode failure를
    만들고, 결과가 `AdapterFailure`이며 `Display`, `Debug`, `source()` 각각에
    sentinel이 없는지 확인한다. postcard 1.1.x가 custom Serde error를
    payload-free `SerdeSerCustom`으로 바꾸므로, 이 테스트는 adapter 결과의
    비노출을 확인하고 직접 `redacted_adapter_failure` source 삭제 동작은
    `error.kind() == SerializationErrorKind::AdapterFailure`와
    `error.source().map(ToString::to_string) == Some("adapter source redacted".to_owned())`
    assertion을 포함한 기존 `contracts.rs` 테스트로 증명한다.
  - `incompatible_target_type_is_malformed_without_dynamic_dispatch`는
    구조적으로 decode가 실패하는 대상 타입을 `MalformedInput`으로 확인하고,
    payload type name이나 registry fallback이 없음을 검증한다.
  - `trusted_internal_and_statically_typed_are_the_only_allowed_profiles`는
    `AllowListedTypes`와 `UnsafeLegacyCompatibility` constructor 거부를
    확인한다.

- [ ] **2.6 metadata 우선순위와 RED 결과를 읽고 기록한다.**

  `decode_validates_metadata_before_postcard`는 잘못된 `format` metadata와
  동시에 잘못된 varint bytes를 넣어 `MalformedInput`이 아니라
  `FormatMismatch`가 먼저 반환되는 구체적인 fixture를 사용한다. 같은 방식으로
  size limit mismatch와 malformed bytes를 함께 넣어
  `PayloadSizeLimitExceeded`가 먼저 반환되는지 확인한다.

  ```bash
  cargo test -p bluetape-rs-serialization --features postcard --test postcard --locked
  ```

  실패가 unresolved `PostcardSerializer` 또는 미완성 공개 surface에 한정되는지
  확인한다. postcard dependency resolution 오류, 기존 contract test 회귀,
  sentinel 관련 false positive가 섞이면 구현 전에 원인을 분리한다.

## 작업 3: postcard adapter를 구현한다 (GREEN)

**복잡도:** 높음
**선행 조건:** 작업 2의 RED 테스트
**수정 파일:** `crates/serialization/src/lib.rs`,
`crates/serialization/src/postcard.rs`

- [ ] **3.1 feature-gated module과 public export를 완성한다.**

  1.5에서 추가한 module 선언을 유지하고, `crates/serialization/src/lib.rs`에
  다음 public re-export를 기존 export와 일관된 위치에 추가한다.

  ```rust
  #[cfg(feature = "postcard")]
  pub use postcard::PostcardSerializer;
  ```

  feature가 꺼진 직접 crate에서는 `PostcardSerializer` symbol이 존재하지
  않아야 하며, root `serialization-postcard` feature를 켜면 기존 root
  re-export를 통해 `bluetape_rs::serialization::PostcardSerializer`가
  보이도록 유지한다.

- [ ] **3.2 constructor와 config validation을 구현한다.**

  `crates/serialization/src/postcard.rs`에 다음 형태의 구조체와 상수를
  추가한다.

  ```rust
  use std::marker::PhantomData;

  pub struct PostcardSerializer<T> {
      config: SerializationConfig,
      marker: PhantomData<fn() -> T>,
  }
  ```

  구현 계약은 다음과 같다.

  - `new_default()`는 format과 adapter ID가 모두 `postcard`, content type이
    `application/octet-stream`, version이 `1`, trust가
    `StaticallyTyped`, max payload가 `DEFAULT_MAX_PAYLOAD_SIZE`인 config를
    만든 뒤 `new`로 검증한다.
  - `new(config)`는 `format()`, `adapter_id()`, `version()`이 정확히
    `postcard`, `postcard`, `PayloadVersion(1)`인지 확인한다.
  - trust profile은 `TrustedInternal` 또는 `StaticallyTyped`만 허용한다.
    `AllowListedTypes`와 `UnsafeLegacyCompatibility`는 각각
    `InvalidConfig`로 거부한다.
  - format, adapter ID, version, trust profile 오류는 payload-free
    `SerializationError::invalid_config`를 사용한다.
  - `config()`는 `&SerializationConfig`를 반환하고 설정을 변경하는 API는
    제공하지 않는다.

  constructor에는 `T: Serialize` 또는 `T: DeserializeOwned` bound를
  추가하지 않는다. trait 구현에만 방향별 bound를 적용해야
  `PostcardSerializer::<T>::new_default()`가 타입 준비 단계에서 불필요하게
  제한되지 않는다.

- [ ] **3.3 encode 경로를 구현한다.**

  `Serializer<T>` 구현은 다음 순서를 지킨다.

  ```text
  postcard::to_allocvec(value)
    -> 실제 bytes.len() 확인
    -> config.metadata_for_size(bytes.len())
    -> SerializedPayload::new(bytes, metadata)
  ```

  `to_allocvec` 실패는 private zero-sized `PostcardAdapterFailure` 같은
  `std::error::Error + Send + Sync` wrapper를 통해
  `SerializationError::redacted_adapter_failure`로 변환한다. postcard의 raw
  error/source를 `Display`, `Debug`, `source()`에 노출하지 않는다. 결과가
  max payload size를 넘으면 `metadata_for_size`가
  `PayloadSizeLimitExceeded(Serialize, ...)`를 반환한다. 이 검사는
  serialization 중간 allocation, custom `Serialize`의 CPU/메모리 사용량,
  arbitrary nesting depth를 제한하는 hard resource bound가 아니므로 코드와
  Rustdoc에서 그 사실을 명시한다.

- [ ] **3.4 decode 경로를 구현한다.**

  `Deserializer<T>` 구현은 정확히 다음 순서를 지킨다.

  ```text
  expected_metadata().validate(payload.metadata())
    -> postcard::take_from_bytes::<T>(payload.bytes())
    -> remainder.is_empty() 확인
    -> T 반환
  ```

  metadata validation 오류는 postcard를 호출하기 전에 반환한다. postcard
  decode 오류는 raw source를 버리고
  `SerializationError::malformed_input(Deserialize, adapter_id, "postcard payload is malformed")`
  로 변환한다. 성공한 값 뒤에 remainder가 남으면 같은 오류 kind에
  `"postcard payload contains trailing bytes"` 사유를 사용한다. 유효한
  unit-like 값의 empty encoding은 허용하고, 일반 값의 empty input은
  `MalformedInput`으로 반환한다. `from_bytes`는 사용하지 않는다.

- [ ] **3.5 GREEN과 feature surface를 확인한다.**

  ```bash
  cargo test -p bluetape-rs-serialization --features postcard --test postcard --locked
  cargo test -p bluetape-rs-serialization --no-default-features --locked
  cargo check -p bluetape-rs --no-default-features --features serialization-postcard --locked
  cargo check -p bluetape-rs --no-default-features --locked
  cargo test -p bluetape-rs --no-default-features --features serialization-postcard \
    --test serialization_postcard --locked
  ```

  다섯 명령 중 마지막 root integration test까지 성공해야 한다. root default-off check에서는
  postcard가 dependency graph에 포함되지 않아야 하며, root opt-in check에서만
  `bluetape_rs::serialization::PostcardSerializer` 경로가 컴파일되어야 한다.
  root integration test는 그 facade 경로를 실제 import와 constructor 호출로
  증명한다.

  feature-off import 부재는 다음 negative compile probe로 직접 확인한다.

  ```bash
  set +e
  RUSTFLAGS='--cfg bluetape_feature_off_probe' \
    cargo check -p bluetape-rs-serialization --no-default-features \
      --test feature_off --locked >/tmp/bluetape-rs-111-feature-off.log 2>&1
  rc=$?
  set -e
  test "$rc" -ne 0
  rg -n 'PostcardSerializer|unresolved import|no `PostcardSerializer`' \
    /tmp/bluetape-rs-111-feature-off.log
  ```

  이 probe는 `PostcardSerializer`가 feature-off crate surface에 존재하면
  성공해 버리므로, 반드시 non-zero와 해당 import 오류를 함께 확인한다.

## 작업 4: Rustdoc과 reader-facing 문서를 동기화한다

**복잡도:** 중간
**선행 조건:** 작업 3의 GREEN adapter
**수정 파일:** `crates/serialization/src/postcard.rs`, `src/lib.rs`, `README.md`,
`README.ko.md`, `crates/serialization/README.md`,
`crates/serialization/README.ko.md`, `WIP.md`

- [ ] **4.1 adapter Rustdoc에 사용법과 경계를 추가한다.**

  공개 `PostcardSerializer<T>`, `new_default`, `new`, `config`,
  `Serializer<T>`/`Deserializer<T>` 구현에 Rustdoc을 추가한다. 최소한 다음
  내용을 포함한다.

  - direct crate import와 `root facade` import의 feature 이름
  - struct/enum/bytes round-trip success example
  - metadata mismatch, malformed input, trailing bytes의 `# Errors`
  - `postcard`가 self-describing하지 않고 Rust target type을 caller가
    제공한다는 설명
  - `postcard-v1` 같은 versioned cache namespace, mixed-version namespace
    공유 금지, fallback/migration 자동 수행 금지
  - 16 MiB 검사가 결과 payload size 검증이며 hard allocation/CPU/depth
    bound가 아니라는 주의. decode에서도 이는 input bytes 한도일 뿐이며,
    decoded object의 allocation이나 nesting depth를 제한하는 hard bound가
    아니라는 점을 함께 적는다.
  - `TrustedInternal`/`StaticallyTyped`만 허용하고 remote/untrusted payload,
    authentication, encryption, compression은 범위 밖이라는 경계
  - valid value 뒤 trailing bytes를 fail-closed로 거부한다는 설명
  - metadata mismatch, malformed input, trailing bytes는 payload-free
    diagnostic과 함께 cache miss로 분류하고, evict/rebuild/alert는 caller
    policy로 선택한다는 최소 동작

  compile-fail Rustdoc 예제는 다음처럼 `PostcardSerializer<A>`를
  `Deserializer<B>`로 요구해 type-bound 실패를 고정한다.

  ````rust,compile_fail
  use bluetape_rs_serialization::{Deserializer, PostcardSerializer};
  use serde::{Deserialize, Serialize};

  #[derive(Serialize, Deserialize)]
  struct A;
  #[derive(Serialize, Deserialize)]
  struct B;

  fn require_b<D: Deserializer<B>>(_: &D) {}

  let serializer = PostcardSerializer::<A>::new_default().unwrap();
  require_b(&serializer);
  ````

  모든 예제는 현재 공개 경로와 feature 이름을 사용하고, payload bytes를
  오류나 log에 넣지 않는다.

  root `src/lib.rs`에는 feature-gated `bluetape_rs::serialization::PostcardSerializer`
  constructor example을 추가한다. code block은
  `#[cfg(feature = "serialization-postcard")]` block 안에서 import하도록
  작성해 default docs에서도 깨지지 않게 한다. direct crate doctest와 root
  integration test를 각각 다음 명령으로 검증한다.

  Rustdoc block은 다음 형태로 작성한다.

  ````rust
  //! ```
  //! #[cfg(feature = "serialization-postcard")]
  //! {
  //!     use bluetape_rs::serialization::PostcardSerializer;
  //!     let _serializer = PostcardSerializer::<u32>::new_default()?;
  //! }
  //! # Ok::<(), Box<dyn std::error::Error>>(())
  //! ```
  ````

  ```bash
  cargo test -p bluetape-rs-serialization --doc --features postcard --locked
  cargo test -p bluetape-rs --doc --no-default-features \
    --features serialization-postcard --locked
  ```

  Rustdoc의 reader-facing 설명과 code comment는 한국어로 작성하고,
  `PostcardSerializer`, feature 이름, command, error kind, URL은 그대로
  보존한다.

- [ ] **4.2 crate README 두 언어를 갱신한다.**

  `crates/serialization/README.md`와 `.ko.md`에 동일한 의미로 다음을
  추가한다.

  - 직접 dependency의 `features = ["postcard"]`
  - root facade의 `features = ["serialization-postcard"]`
  - `new_default()`와 `PostcardSerializer<T>` 예제
  - cache namespace/rollback 및 mismatch action: metadata mismatch,
    malformed input, trailing bytes는 payload-free diagnostic과 함께 cache
    miss로 분류하고, evict/rebuild/alert는 caller-owned policy로 남김
  - Rust 내부 cache 전용, cross-language interoperability 비목표
  - trailing bytes, malformed input, empty unit-like encoding의 의미
  - oversized encode 검사가 hard allocation bound가 아니라는 caveat
  - decoded object allocation/depth가 16 MiB input limit으로 제한되지 않는다는
    caveat
  - #118 fixture/benchmark evidence 없이는 throughput/compactness 우위를
    주장하지 않는다는 문장

  영어 README는 영어 prose, 한국어 README는 한국어 prose를 유지하고
  API/feature/command/URL은 정확히 보존한다. 두 파일의 예제 경로와
  feature 이름은 반드시 일치한다.

- [ ] **4.3 root README 두 언어와 WIP/roadmap을 갱신한다.**

  root `README.md`/`README.ko.md`에서 serialization package 설명을
  “contracts only, 후속 adapter”에서 “contracts plus opt-in postcard
  adapter”로 바꾸고, direct/root 사용법과 기본 feature 미활성 원칙을
  명시한다. 기존 issue #109 contract 설명은 유지하되 #111이 첫 adapter임을
  연결한다.

  `WIP.md`에서는 `스냅샷: 2026-12-05 KST`로 갱신하고 `0.5.0` 작업 큐에
  다음 상태를 반영한다.

  - issue #111이 stable `postcard` 1.1.x를 직접 crate/root opt-in으로
    추가한다.
  - namespace `postcard-v1`, rollback, no fallback/migration을 caller
    계약으로 둔다.
  - #118 shared fixture/benchmark evidence는 별도 후속 범위이며, evidence
    link 없이는 issue close/readiness를 주장하지 않는다.

- [ ] **4.4 문서 품질을 검증한다.**

  ```bash
  node /Users/debop/.codex/skills/bluetape-writer/scripts/audit-korean-terms.mjs \
    crates/serialization/README.ko.md README.ko.md WIP.md \
    docs/superpowers/plans/2026-12-05-binary-serialization-adapter-plan.md
  git diff --check
  ```

  terminology finding은 모두 문맥에 맞게 수정하거나 계획/검토 artifact에
  의도적 예외로 기록한다. README 양 언어의 feature 이름, API 이름, namespace
  예제가 서로 다른 상태를 설명하면 GREEN으로 보지 않는다.

## 작업 5: 테스트 matrix와 workspace 품질 검증

**복잡도:** 중간
**선행 조건:** 작업 3과 작업 4
**수정 파일:** 구현 결과에 따라 `Cargo.lock`만 추가 변경될 수 있음

- [ ] **5.1 adapter 전용 테스트를 반복 실행한다.**

  ```bash
  cargo test -p bluetape-rs-serialization --no-default-features --features postcard --test postcard --locked
  cargo test -p bluetape-rs-serialization --no-default-features --test contracts --locked
  cargo test -p bluetape-rs-serialization --all-features --doc --locked
  cargo test -p bluetape-rs --no-default-features --features serialization-postcard \
    --test serialization_postcard --locked
  ```

  success path, malformed/truncated/bad varint/UTF-8/enum/option,
  trailing bytes, empty input, version boundary, metadata mismatch, size
  boundary, trust profile, redaction, direct feature, root facade feature가
  모두 실행되었는지 test output에서 확인한다.
  2.3의 `RUSTFLAGS='--cfg bluetape_feature_off_probe' cargo check ...` negative
  compile probe도 반복해 feature-off import 오류를 확인한다.

- [ ] **5.2 workspace 기준 검증을 실행한다.**

  ```bash
  cargo fmt --all --check
  cargo test --workspace --all-features --locked
  cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
  RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked
  git diff --check
  ```

  모든 명령이 성공해야 한다. 문서 전용 CI path-ignore 때문에 GitHub Actions가
  자동 실행되지 않는 경우에도 위 local commands를 증거로 보존한다.

- [ ] **5.3 CI/nightly/coverage와 dependency surface를 확인한다.**

  `.github/workflows/ci.yml`의 check/test/clippy/coverage job과
  `.github/workflows/nightly-tests.yml`의 check/test/clippy job은
  `--all-features`를 사용하지만, 두 workflow의 docs job은
  `cargo doc --workspace --no-deps --locked`로 all-features를 켜지 않는다.
  local docs 명령은 all-features로 실행하고 workflow 파일은 수정하지 않는다.
  다음으로 feature graph와 금지 dependency를 확인한다.

  ```bash
  cargo tree -e features -p bluetape-rs-serialization --features postcard --locked
  cargo tree -e features -p bluetape-rs --features serialization-postcard --locked
  cargo tree -e features -p bluetape-rs --no-default-features --locked | \
    ! rg 'postcard'
  rg -n 'serde_json|bincode|rmp-serde|ciborium|testcontainers|sqlx|redis' \
    Cargo.toml crates/serialization/Cargo.toml crates/serialization/src
  ```

  postcard의 `alloc`만 활성화되고 default `heapless-cas` 또는 unrelated
  backend가 들어오지 않아야 한다. `cargo llvm-cov --workspace --all-features
  --locked`를 실행할 수 있는 환경이면 실행하고, 도구가 없으면 CI coverage
  job이 해당 검증을 담당한다는 gap을 기록한다. Testcontainers, Spring,
  Exposed, coroutine cancellation은 이 동기식 in-process adapter에
  적용되지 않으며 review matrix에서 `N/A`로 명시한다.

- [ ] **5.4 #118 benchmark dependency를 live state로 확인한다.**

  ```bash
  gh issue view 118 --repo bluetape4k/bluetape-rs \
    --json state,title,url,body,comments
  ```

  #118의 동일 fixture/size/time/throughput evidence URL이 없으면 이슈
  #111의 구현은 완료할 수 있어도 “benchmark 우위”나 이슈 close/readiness를
  주장하지 않는다. evidence가 있으면 문서에 링크하고, 없으면 `PENDING`
  gap으로 남긴다. #118의 fixture/harness 자체는 이 작업에서 구현하지 않는다.

## 작업 6: 구현 후 workflow review와 전달 gate

**복잡도:** 높음
**선행 조건:** 작업 5의 fresh verification
**변경 파일:** `docs/superpowers/reviews/`의 구현 review artifact,
필요한 경우 코드/문서 수정

- [ ] **6.1 Step 6-R local/native 7-Tier review를 실행한다.**

  구현 diff의 exact HEAD를 고정하고 다음 층을 각각 검토한다.

  1. source correctness: postcard encode/decode와 metadata ordering
  2. failed/retried/skipped tests: feature-off/default/all-features 결과
  3. CI/toolchain: Rust 1.85, locked graph, nightly/all-features parity
  4. API/ABI: public exports, Rustdoc, constructor bounds, error kinds
  5. lifecycle/security: allocation caveat, redaction, trust profile,
     trailing bytes, no dynamic registry
  6. historical evidence: 승인된 spec, #118 live state, candidate ledger
  7. operational/rollback: `postcard-v1`, mixed-version isolation,
     cache-miss action, no fallback/migration

  native review baseline은 `code-reviewer`와 `verifier`로 두고, risk signal에
  따라 성능, 안정성, 보안, 운영자/Ops, 개발자/API, 사용자/호출자 관점을
  독립 dispatch한다. 각 lane은 P0/P1/P2/P3를 반환하고, 통합 결과는
  `P0=0 P1=0`이어야 한다. P0/P1이 남아 있으면 구현을 완료로 보고하지
  않고 수정 후 해당 lane을 재실행한다.

- [ ] **6.2 review artifact와 reader-facing 산출물을 자체 검토한다.**

  `docs/superpowers/reviews/2026-12-05-issue-111-binary-adapter-implementation-review.md`
  를 추가해 각 관점의 근거, 실행/실패/재시도/미실행 명령, P0/P1 판정,
  남은 #118 gap을 기록한다. SPW-01..05와 Korean terminology audit,
  `git diff --check`를 통과한 뒤에만 commit한다.

  계획 review artifact commit 뒤에는 현재 receipt를 먼저 검증하고,
  recovery run `20261205T093418Z-5332fe11`에 `plan-review` check-result를
  기록한다. `verify --run-id`가 반환한 최신 receipt checksum을
  `--expected-head`로 사용하고, plan path, review artifact path, exact Git
  HEAD, lane verdict, `P0=0 P1=0` evidence를 input/evidence JSON에 넣는다.
  이 단계에서는 `plan-approval`을 기록하지 않는다. 사용자 계획 승인은
  설계 승인과 별도 gate이며, 승인 전 구현을 시작하지 않는다.

- [ ] **6.3 PR 이후 Step 7-R을 수행한다.**

  PR 생성 후 exact PR head에 대해 CI, review/thread read-back, mergeability,
  public docs, `## DoD Status`, P0/P1를 다시 확인한다. green CI만으로
  approval을 추론하지 않는다. Step 7-R과 fresh exact-head approval 전에는
  CI/merge-ready 또는 merge 완료를 주장하지 않는다.

## 사양 추적성

| 승인된 사양 요구 | 계획 위치 | 구현 증거 |
| --- | --- | --- |
| postcard stable 1.1.x, alloc-only opt-in | 1.2, 3.5, 5.3 | Cargo.toml/Cargo.lock/feature graph |
| root default 유지, direct/root opt-in | 1.3, 2.2, 3.1, 4.2, 5.1 | feature-off/on check와 Rustdoc |
| `PostcardSerializer<T>`와 기존 trait 재사용 | 3.1–3.4 | `postcard.rs`, integration tests |
| metadata를 decode 전에 검증 | 2.3, 3.4 | mismatch/size/version tests |
| trailing bytes fail-closed | 2.3, 3.4, 4.1 | remainder test/Rustdoc |
| malformed/empty/type mismatch typed error | 2.3–2.4, 3.4 | error kind/operation assertions |
| 16 MiB 결과 size와 allocation caveat | 2.3, 3.3, 4.1 | oversized test/Rustdoc |
| trust profile과 redaction | 2.4, 3.2–3.4, 4.1 | constructor/error source tests |
| namespace/rollback/no fallback | 4.1–4.3, 6.1 | README/WIP/ops review |
| README 양 언어·WIP/Rustdoc parity | 4.1–4.4 | audit와 diff review |
| #118 evidence를 benchmark 주장과 분리 | 4.2, 5.4, 6.2 | live issue read-back/review artifact |
| required quality commands | 5.1–5.3 | fresh command output |

## 완료 조건과 중단 조건

계획 실행은 다음 조건을 모두 충족할 때만 `DONE`으로 보고한다.

- adapter 구현, tests, Rustdoc, README 양 언어, WIP가 정확히 반영됐다.
- direct/root feature-on과 default/feature-off matrix가 통과했다.
- fmt, workspace test, clippy, doc, diff check가 fresh output으로 통과했다.
- Step 6-R review가 `P0=0 P1=0`이고 구현 review artifact가 저장됐다.
- #118 evidence가 없으면 benchmark 우위/issue close/readiness는 `PENDING`으로
  남겼다.
- PR이 있으면 Step 7-R과 fresh exact-head approval 전에는 merge-ready를
  주장하지 않았다.

다음 상황에서는 downstream gate를 중단하고 `PENDING` 또는 `BLOCKED`로
기록한다.

- `postcard` 1.1.x 또는 `alloc` feature가 현재 lock/toolchain에서 해석되지 않음
- feature-off build가 postcard를 끌어오거나 root default가 변함
- metadata 검증보다 postcard decode가 먼저 실행됨
- payload bytes가 error/log/source에 노출됨
- P0/P1 review finding이 수렴하지 않음
- #118 evidence가 없는데 benchmark 우위 또는 issue close를 요구함
