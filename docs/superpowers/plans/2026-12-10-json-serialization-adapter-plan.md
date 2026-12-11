# JSON 직렬화 어댑터 구현 계획

> **에이전트 작업자 안내:** 필수 하위 skill은 `superpowers:subagent-driven-development`(권장) 또는 `superpowers:executing-plans`입니다. 체크박스(`- [ ]`) 순서대로 계획을 실행하고 진행 상태를 기록합니다.

**목표:** `bluetape-rs-serialization`에 opt-in typed `serde_json` adapter를 추가한다. Byte envelope와 unenveloped string helper, payload를 노출하지 않는 typed error, 문서와 feature 경계 검증을 포함한다.

**구조:** 기존 serialization crate에 `JsonSerializer<T>`를 구현한다. `Serializer<T>`, `Deserializer<T>`, `SerializationConfig`, metadata 검증과 typed error를 재사용하고 dependency와 adapter는 additive `json`, `serialization-json` feature 뒤에 둔다. Cache namespace 선택, migration, rollback, resource budget은 caller가 맡는다.

**기술 스택:** Rust 2024, Cargo workspace feature, Serde, 기본 `std` feature를 사용하는 `serde_json`, 기존 serialization contract와 integration test 패턴.

---

## 상태와 승인 경계

- 분류: Type A — 새 dependency와 feature-gated public adapter, 여러 public 문서가
  함께 바뀐다.
- 대상: Issue #110, milestone `0.5.1`, repository `bluetape-rs`.
- 작업 기준: branch `feat/json-serializer-110`, worktree
  `.worktrees/feat/json-serializer-110`, base `origin/develop` at
  `dadf71b8880939be52890a40f4c52b7e8e6305f3`.
- 승인된 설계: `docs/superpowers/specs/2026-12-10-json-serialization-adapter-design.md`.
- Step 2-R 통합 리뷰:
  `docs/superpowers/reviews/2026-12-10-issue-110-json-adapter-design-review.md`;
  P0=0, P1=0. 사용자가 설계를 승인했다.
- Step 3-R 여섯 관점과 Step 3-P 위험 검토는 P0=0/P1=0으로 완료했다.
  통합 증거는 `docs/superpowers/reviews/2026-12-10-issue-110-json-adapter-plan-review.md`에
  기록한다. 사용자는 2026-12-11 이 계획을 승인했으며 승인된 계획 commit은
  `c8f3a8bb610d8f9bcc3e698892771facc58b02c6`이다. 승인은 issue-scoped worktree의
  로컬 구현과 검증을 허용하며 PR, merge, release, publish, namespace
  migration/deletion 권한을 부여하지 않는다.
- 이번 구현은 release-prep `0.5.1` 문서 갱신이지 package version 변경이나
  stable release가 아니다.

## 파일 맵과 책임

| 파일 | 변경 | 책임 |
| --- | --- | --- |
| `Cargo.toml` | 수정 | workspace `serde_json` dependency, optional root dependency 및 `serialization-json` feature |
| `Cargo.lock` | 수정 | 새 optional dependency와 잠긴 전이 dependency 기록 |
| `crates/serialization/Cargo.toml` | 수정 | optional `serde_json`, `json` feature |
| `crates/serialization/src/lib.rs` | 수정 | `json` module과 feature-gated `JsonSerializer` export |
| `crates/serialization/src/json.rs` | 신규 | canonical config, typed envelope adapter, string helper, Rustdoc |
| `crates/serialization/src/traits.rs` | 수정 | `BinarySerializer<T>`의 byte-envelope 의미를 Rustdoc에 명시 |
| `crates/serialization/tests/json.rs` | 신규 | direct crate API, metadata, round-trip, 오류, 크기 경계 test |
| `crates/serialization/tests/feature_off.rs` | 수정 | JSON adapter feature-off compile probe 추가 |
| `tests/serialization_json.rs` | 신규 | root facade `serialization-json` smoke test |
| `src/lib.rs` | 수정 | root crate Rustdoc의 feature 목록과 JSON 사용 예시 동기화 |
| `README.md`, `README.ko.md` | 수정 | root feature, milestone, serializer 사용법과 cache 경계 양언어 동기화 |
| `crates/serialization/README.md`, `crates/serialization/README.ko.md` | 수정 | direct/root 설치법, feature 표, 오류와 운영 계약 동기화 |
| `WIP.md` | 수정 | Issue #110 구현 상태와 `0.5.1` 범위 반영 |
| `CHANGELOG.md` | 수정 | 미공개 `0.5.1` 항목에 `추가`/`변경`/`검증` 기록 |
| `docs/release/2026-12-10-v0.5.1-json-readiness.md` | 신규 | JSON adapter의 readiness 근거와 미완료 release action 구분 |
| `benchmark/serialization-benchmark/README.md`, `benchmark/serialization-benchmark/README.ko.md` | 수정 | JSON 후속 비교의 fixture/metric/provenance 경계 동기화; harness 동작은 변경하지 않음 |
| `docs/superpowers/reviews/2026-12-10-issue-110-json-adapter-plan-review.md` | 신규 | Step 3-R 여섯 관점 판정, 보완 내역, 통합 DoD 기록 |

추가 workspace crate나 benchmark harness는 만들지 않는다. 기존
`bluetape-rs-serialization` package와 test auto-discovery를 사용하므로
`Cargo.toml` workspace member 목록, CI job, Nightly job, coverage target,
dependency catalog에는 등록 항목이 없다. 구현 때 `rg`와 `cargo metadata`로
이 범위를 다시 확인하고 명시적 등록 의존이 발견되면 여기서 멈춰 계획 리뷰를
갱신한다.

Rustdoc은 Kotlin KDoc에 해당하는 reader-facing API 문서 범위다. 다이어그램은
새 architecture, flow, benchmark 결과를 추가하지 않으므로 수정하지 않는다.
`AGENTS.md`와 CI workflow도 정책이나 job을 바꾸지 않으므로 대상에서 제외하고,
Task 8에서 해당 경계의 N/A 근거를 확인한다.

## 적용 계약

- Rust 공개 API와 reader-facing Rustdoc은 한국어로 작성한다. identifiers,
  commands, crate names, feature names, URLs, 기계가 요구하는 header는 그대로 둔다.
- `$bluetape-rs-patterns`, `$test-driven-development`, `$bluetape-writer`를
  구현 전에 다시 적용한다. implementation diff에는 TDD RED/GREEN 증거를 남긴다.
- JSON 및 root facade feature는 기본 feature에 추가하지 않는다.
- `new(config)`는 `json`, `application/json`, `serde_json`, version `1`과
  `StaticallyTyped` 또는 `TrustedInternal`을 검증한다.
- envelope decode 순서는 metadata 검증 → raw-byte UTF-8 검증 → JSON parse다.
  parser error는 고정된 payload-free reason으로 바꾼다.
- `serialize_to_string`과 `deserialize_unenveloped_from_str`는 compact JSON
  inspection helper다. cache envelope decode의 대체 API가 아니다.
- string/byte result-size 제한은 최종 결과 크기 제한이다. serializer의
  intermediate allocation, decoded object allocation, CPU/timeout, parser depth에
  hard bound를 제공한다고 문서화하지 않는다.
- `json-v1-<type-schema>` namespace는 caller가 선택한다. 자동 fallback,
  migration, eviction, source rebuild, global logging/subscriber는 구현하지 않는다.
- Issue #118의 동일 fixture 비교를 문서화하되 benchmark harness나 성능 결과를
  이 이슈에 끌어오지 않는다.
- 직접 test는 standard Rust assertions를 사용한다. optional `test-support`를
  켜면 JSON-only feature closure가 바뀌므로 direct JSON contract test에는 사용하지
  않는다. 기존 test-support API 자체는 변경하지 않는다.
- Adapter는 synchronous, deterministic library code로서 shared mutable state,
  task, external IO, cancellation, shutdown lifecycle을 만들지 않는다. 해당
  concurrency/lifecycle test는 구체 구현 트리거가 없어 N/A이며, hostile input,
  parser depth, allocation 한계는 별도 test와 문서로 다룬다.

## 작업 순서

### Task 1: 실패하는 public contract test와 feature probe 작성

- 복잡도: M
- 선행: 승인된 설계
- 변경 범위: `crates/serialization/tests/json.rs`,
  `tests/serialization_json.rs`, `crates/serialization/tests/feature_off.rs`
- 패턴: `$bluetape-rs-patterns`, `$test-driven-development`

- [x] **Step 1: direct crate 기본 API test를 먼저 작성한다.**

  `json.rs` integration test에 `#![cfg(feature = "json")]`를 두고
  `Account { id: String, flags: Vec<u8> }`, unit 및 data-carrying enum,
  canonical config, `new_default`, struct/enum/`Vec<u8>`/Unicode `String`
  bytes round-trip을 추가한다. 설정 test는 다음 값을 각각 검사한다.

  ```rust
  assert_eq!(serializer.config().format().as_str(), "json");
  assert_eq!(serializer.config().content_type().as_str(), "application/json");
  assert_eq!(serializer.config().adapter_id().as_str(), "serde_json");
  assert_eq!(serializer.config().version().get(), 1);
  ```

- [x] **Step 2: root facade feature smoke test를 작성한다.**

  `tests/serialization_json.rs`는 `#![cfg(feature = "serialization-json")]`로
  제한하고 `bluetape_rs::serialization::JsonSerializer::<u32>::new_default()`를
  생성한 뒤 payload를 encode/decode하여 `42`가 돌아오는지 검사한다.

- [x] **Step 3: 기존 feature-off probe에 JSON import 경계를 추가한다.**

  `feature_off.rs`의 기존 Postcard probe를 그대로 보존하고 다음 별도 cfg import를
  추가한다.

  ```rust
  #[cfg(bluetape_json_feature_off_probe)]
  use bluetape_rs_serialization::JsonSerializer;
  ```

- [x] **Step 4: feature가 아직 없음을 RED로 확인한다.**

  Run:
  `cargo test -p bluetape-rs-serialization --no-default-features --features json --test json`

  Expected: 실패 종료. Cargo가 `json` feature를 아직 선언하지 않았다고 보고한다.
  Run:
  `cargo test -p bluetape-rs --no-default-features --features serialization-json --test serialization_json`

  Expected: root smoke test도 `serialization-json` feature가 아직 없어서 실패한다.
  이 실패는 feature/API 부재를 확인하는 시작 RED이며 동작 증거로 취급하지 않는다.

### Task 2: optional dependency와 additive feature 연결

- 복잡도: S
- 선행: Task 1
- 변경 범위: root `Cargo.toml`, `crates/serialization/Cargo.toml`, `Cargo.lock`
- 패턴: `$bluetape-rs-patterns`; 현재 design spec의 dependency/feature 결정 사용

- [x] **Step 1: workspace dependency를 선언한다.**

  root `[workspace.dependencies]`에 `serde_json = "1.0"`을 추가한다. 이미
  있는 workspace version을 바꾸거나 별도 serde_json version을 crate마다 선언하지
  않는다. 구현 시점의 official crate metadata와 feature docs를 다시 확인해 Rust
  `1.85` 및 required `std` API와 호환되는지 검증하고, plan/spec의 version claim이
  바뀌면 dependency 선택을 재승인한다.

- [x] **Step 2: serialization crate feature를 연결한다.**

  crate manifest에서 다음 mapping을 사용한다.

  ```toml
  [features]
  default = []
  json = ["dep:serde_json"]
  postcard = ["dep:postcard"]
  test-support = []

  [dependencies]
  serde_json = { workspace = true, optional = true }
  ```

  `serde_json` default `std` 외 feature는 켜지 않는다. JSON adapter를 crate
  기본 feature에 추가하지 않는다.

- [x] **Step 3: root facade의 additive feature를 연결한다.**

  root optional dependency는 유지하고 다음 feature만 추가한다.

  ```toml
  serialization-json = ["serialization", "bluetape-rs-serialization?/json"]
  ```

- [x] **Step 4: lockfile을 resolve하고 API 미구현 RED를 확인한다.**

  Run:
  `cargo test -p bluetape-rs-serialization --no-default-features --features json --test json`

  Expected: lockfile에 `serde_json` dependency graph가 추가된 뒤 테스트가
  `JsonSerializer` 미노출로 compile 실패한다. 이 시점의 lockfile 변화는 새
  dependency graph만 포함해야 하며 unrelated package version churn이 있으면
  이를 분리 조사한다.

- [x] **Step 5: feature-off RED를 확인한다.**

  Run:
  `RUSTFLAGS="--cfg bluetape_json_feature_off_probe" cargo check -p bluetape-rs-serialization --no-default-features --test feature_off --locked`

  Expected: 비영 종료이며 `JsonSerializer`를 feature-off 상태에서 import할 수
  없다는 compiler error가 나온다. 이 negative compile probe는 Step 8에서 다시
  실행한다.

### Task 3: canonical config와 byte envelope adapter 구현

- 복잡도: M
- 선행: Task 2
- 변경 범위: `crates/serialization/src/json.rs`,
  `crates/serialization/src/lib.rs`, direct tests
- 패턴: `$bluetape-rs-patterns`, `$test-driven-development`

- [x] **Step 1: canonical config와 constructor test를 확장한다.**

  canonical factory 및 custom config test를 추가한다. `default_config()` 결과에서
  max payload size/trust profile만 바꾼 config는 허용하고, 기본 octet-stream
  content type, format, adapter ID, version mismatch, `AllowListedTypes`,
  `UnsafeLegacyCompatibility`는 `InvalidConfig`여야 한다.

- [x] **Step 2: config/constructor 테스트가 RED인지 확인한다.**

  Run:
  `cargo test -p bluetape-rs-serialization --no-default-features --features json --test json --locked`

  Expected: 새 config/constructor 표면이 아직 없어서 compile 실패한다. 이전 Task 1
  baseline과 구분해 failing symbol을 확인한다.

- [x] **Step 3: `JsonSerializer<T>`와 canonical config를 구현한다.**

  `json.rs`에 `JsonSerializer<T> { config, marker: PhantomData<fn() -> T> }`,
  `default_config`, `new_default`, `new`, `config`를 추가한다. struct 생성 자체에는
  Serde trait bound를 요구하지 않는다. `new`는 `json`, `application/json`,
  `serde_json`, version `1`과 허용 trust profile을 모두 검증한다. 잘못된
  configuration은 기존 `SerializationError::invalid_config`를 사용한다.

- [x] **Step 4: 기본 bytes round-trip을 구현한다.**

  `Serializer<T>`는 `serde_json::to_vec`, `config.metadata_for_size(bytes.len())`,
  `SerializedPayload::new` 순서로 결과를 만든다. `Deserializer<T>`는
  `expected_metadata().validate(payload.metadata())`를 parser보다 먼저 호출하고
  성공하면 JSON bytes를 typed `T`로 decode한다. 아래 기본 증거를 확인한다.

  ```rust
  let payload = serializer.serialize(&account)?;
  assert_eq!(serializer.deserialize(&payload)?, account);
  assert_eq!(payload.metadata().payload_size(), payload.bytes().len());
  ```

- [x] **Step 5: focused test를 GREEN으로 확인한다.**

  Run:
  `cargo test -p bluetape-rs-serialization --no-default-features --features json --test json --locked`

  Expected: config, trust profile, metadata, struct/enum/byte/string round-trip이
  통과한다. 실패하면 다음 task로 진행하지 않고 현재 behavior를 수리한다.

### Task 4: typed decode errors와 metadata/size 경계 고정

- 복잡도: M
- 선행: Task 3
- 변경 범위: `crates/serialization/src/json.rs`,
  `crates/serialization/tests/json.rs`
- 패턴: `$bluetape-rs-patterns`, `$test-driven-development`

- [x] **Step 1: parser와 metadata의 실패 test를 추가한다.**

  이름이 구체적인 test로 malformed syntax, truncated input, target type mismatch,
  invalid raw UTF-8, valid trailing whitespace, non-whitespace trailing input,
  metadata-first ordering을 추가한다. `Syntax`, `Data`, `Eof`의 exact static reason은
  `json syntax is invalid`, `json data is invalid`, `json input is truncated`다.
  invalid UTF-8은 `String` target에 invalid byte가 포함된 JSON string bytes를
  전달해 검증한다.

- [x] **Step 2: parser test RED를 관찰한다.**

  Run:
  `cargo test -p bluetape-rs-serialization --no-default-features --features json --test json --locked`

  Expected: 새 error mapping, UTF-8 validation, metadata-ordering assertion 중
  적어도 하나가 실패한다. 실패 로그에서 kind/operation/reason 중 다른 항목을
  확인한다.

- [x] **Step 3: 기존 typed error API로 parser 오류를 분류한다.**

  envelope decode에서 raw bytes에 `std::str::from_utf8`를 먼저 적용한다. 실패는
  `SerializationError::malformed_input(Deserialize, ..., "invalid UTF-8")`로
  만든다. `serde_json::Error::classify()`는 `Syntax`, `Data`, `Eof`에 각각 고정된
  static reason을 연결하고 `Io`는 원본 error/payload를 드러내지 않는
  `redacted_adapter_failure`를 사용한다. encode의 `serde_json::to_vec` 실패도
  redacted `AdapterFailure`로 반환한다.

- [x] **Step 4: size, trailing, hostile-input test를 보강한다.**

  bytes encode/decode에서 exact-limit 성공과 over-limit `PayloadSizeLimitExceeded`
  를 검사한다. decode error의 operation은 `Deserialize`, encode error의 operation은
  `Serialize`여야 한다. oversize metadata와 malformed byte가 함께 있는 입력은
  parser error보다 size error가 먼저 나와야 한다. 깊은 nesting은 default recursion
  guard에서 panic 없이 typed error로 끝나야 하며, unbounded-depth feature는 켜지
  않는다. sentinel payload를 `Display`, `Debug`, error source 확인 경로에서 찾지
  못하는지 검사한다.

- [x] **Step 5: cache action 표의 adapter 책임만 test한다.**

  test fixture의 error/operation 사례를 표로 고정한다: envelope decode 실패는
  cache miss 후보, encode 오류는 기존 entry 보존, unenveloped inspection 오류는
  cache 동작 없음이다. 실제 eviction, source rebuild, alert는 cache owner 책임이며
  adapter나 테스트용 fake storage에 구현하지 않는다. 각 사례에서 public error
  kind/operation을 assert하고 동일한 caller action 표를 crate README에 둔다.

- [x] **Step 6: direct JSON test를 GREEN으로 확인한다.**

  Run:
  `cargo test -p bluetape-rs-serialization --no-default-features --features json --test json --locked`

  Expected: malformed input, metadata ordering, size limit, error redaction,
  recursion guard 및 기존 성공 테스트가 모두 통과한다.

### Task 5: unenveloped string inspection helper 구현

- 복잡도: S
- 선행: Task 4
- 변경 범위: `crates/serialization/src/json.rs`,
  `crates/serialization/tests/json.rs`
- 패턴: `$bluetape-rs-patterns`, `$test-driven-development`

- [x] **Step 1: string helper의 실패/경계 test를 추가한다.**

  `serialize_to_string` 출력에 대해 다음 compact output을 exact assertion한다.

  ```rust
  assert_eq!(json, r#"{"id":"acct-110","flags":[1,2]}"#);
  ```

  추가로 typed string round-trip, Unicode, exact/over-limit UTF-8 byte length,
  잘못된 JSON, oversized escaped valid/malformed input이 parser보다 size 검사에서
  먼저 거부되는지를 확인한다. Multibyte 문자열은 문자 수가 아니라 UTF-8 byte
  길이로 제한되는지 별도 assertion한다.

- [x] **Step 2: string test RED를 관찰한다.**

  Run:
  `cargo test -p bluetape-rs-serialization --no-default-features --features json --test json --locked`

  Expected: 두 helper가 아직 없어서 compile 실패한다.

- [x] **Step 3: serializer와 deserializer string helper를 추가한다.**

  `serialize_to_string(&self, &T)`는 `serde_json::to_string` 이후 UTF-8 byte 길이를
  비교한다. 제한 초과는 `Serialize` operation이다.
  `deserialize_unenveloped_from_str(&self, &str)`는 parser보다 먼저
  `input.as_bytes().len()`을 검사하고 제한 초과를 `Deserialize` operation으로
  반환한 뒤 `serde_json::from_str`를 호출한다. 두 helper는 metadata envelope를
  만들거나 읽지 않는다.

- [x] **Step 4: string boundary test를 GREEN으로 확인한다.**

  Run:
  `cargo test -p bluetape-rs-serialization --no-default-features --features json --test json --locked`

  Expected: compact JSON exact output, whitespace 정책, UTF-8 byte size boundary와
  operation 구분이 통과한다. Escaped valid/malformed 문자열은 parser 전에 크기
  제한으로 거부하고, multibyte 입력은 UTF-8 byte 길이로 판정한다. pretty JSON
  output은 추가하지 않는다.

### Task 6: facade export와 Rustdoc 공개 계약 동기화

- 복잡도: S
- 선행: Task 3–5
- 변경 범위: `crates/serialization/src/lib.rs`, `src/lib.rs`,
  `crates/serialization/src/json.rs`, `crates/serialization/src/traits.rs`,
  `tests/serialization_json.rs`
- 패턴: `$bluetape-rs-patterns`, `$bluetape-writer`

- [x] **Step 1: crate/root 공개 경계를 연결한다.**

  `crates/serialization/src/lib.rs`에서 `json` module과 `JsonSerializer` export를
  `#[cfg(feature = "json")]`로 감싼다. root facade는 이미
  `bluetape-rs-serialization` crate alias를 통해 export하므로 별도 type alias를
  만들지 않는다. root smoke test가
  `bluetape_rs::serialization::JsonSerializer`를 import하는지 확인한다.

- [x] **Step 2: 한국어 Rustdoc을 작성한다.**

  `JsonSerializer<T>`, `new_default`, `new`, `default_config`, `config`, string
  helpers의 Rustdoc에 목적, feature 선택, canonical metadata, errors, compact
  output, unenveloped 경계, max-size 한계, typed target, 예제를 적는다.
  `JsonSerializer<T>` 예제에는 `JsonSerializer::<u32>`를 다른 target으로
  decode할 수 없음을 보이는 `compile_fail` doctest를 추가한다. string helper
  Rustdoc은 반환 문자열이 민감정보나 terminal control character를 포함할 수
  있다고 밝히고, log에 남기거나 terminal에 표시하기 전에 caller가 redaction 또는
  escaping을 적용해야 하며 library는 자동 log를 하지 않는다고 안내한다.
  `traits.rs`의 `BinarySerializer<T>` 설명은 기존 blanket trait의 대상이 JSON을
  포함한 `SerializedPayload` byte envelope라는 점을 명시한다.
  `src/lib.rs` crate Rustdoc은 `serialization-json`이 opt-in이며 default feature를
  바꾸지 않는다고 적는다. Root facade에도 JSON typed bytes와 compact string
  inspection을 실행 가능한 예제로 보인다.

- [x] **Step 3: doctest와 facade smoke test를 실행한다.**

  Run:
  `cargo test -p bluetape-rs-serialization --no-default-features --features json --doc --locked`

  Run:
  `cargo test -p bluetape-rs --no-default-features --features serialization-json --test serialization_json --locked`

  Run:
  `RUSTDOCFLAGS="-D warnings" cargo test -p bluetape-rs --no-default-features --features serialization-json --doc --locked`

  Expected: public API example, feature-gated import, root typed encode/decode와
  다른 target decode가 거부되는 `compile_fail` example이 모두 기대한 결과로 끝난다.

### Task 7: README, roadmap, changelog, readiness, benchmark 안내 동기화

- 복잡도: M
- 선행: Task 2–6
- 변경 범위: 파일 맵의 모든 README, `WIP.md`, `CHANGELOG.md`, readiness 문서,
  benchmark README pair
- 패턴: `$bluetape-writer`; Korean prose와 public Rust API는 `$bluetape-rs-patterns`

- [x] **Step 1: root README 두 언어를 갱신한다.**

  현재 `0.5.0` binary-only/no-JSON 서술을 `0.5.0` release-prep와 `0.5.1` JSON
  adapter 진행 범위로 분리한다. Root feature 사용 예제에는
  `features = ["serialization-json"]`를, crate 소개에는 default 비활성 경계를
  적는다. issue 구현 완료 전 stable/released로 표현하지 않는다.

- [x] **Step 2: focused crate README 두 언어를 갱신한다.**

  feature 표에 direct `json`과 root `serialization-json` 행을 추가하고 direct
  crate 및 root facade Cargo 예제를 각각 넣는다. JSON의 `json` format,
  `application/json`, adapter ID `serde_json`, envelope version `1`, compact
  helper, `json-v1-<type-schema>` namespace와 rollback 경계를 설명한다.
  decode failure/encode failure/string inspection caller action 표를 명시한다.
  반환 JSON은 민감정보나 terminal control character를 포함할 수 있으므로 log나
  terminal 출력 전에 redaction 또는 escaping을 적용하고 library는 자동 log를
  하지 않는다는 경고를 두 crate README 양쪽 언어에 싣는다. 관측성을 추가하는
  caller에는 format, adapter, envelope version, operation, static reason만 허용하고
  raw payload/string과 schema/type name은 log field나 metric label에서 금지한다고
  설명한다.

- [x] **Step 3: WIP와 changelog를 0.5.1 상태에 맞춘다.**

  `WIP.md` 기준일과 Issue #110 작업 요약을 추가하되 issue 진행 상태와 실제
  구현/검증 결과를 분리한다. `CHANGELOG.md`의 `미공개` 아래에 `[v0.5.1]`
  항목을 만들고 `추가`, `변경`, `검증` 범주를 사용한다. crate version이나
  stable release 행은 바꾸지 않는다.

- [x] **Step 4: readiness evidence와 benchmark 안내를 작성한다.**

  `docs/release/2026-12-10-v0.5.1-json-readiness.md`에는 target scope, feature와
  lock evidence, API/error/docs/test 결과, known limits, release 미완료 작업을
  구분하고, synchronous pure adapter에는 health/readiness endpoint, rollout
  automation, runtime runbook이 없다는 N/A 근거와 telemetry 제한을 기록한다.
  최종 결과 문서에는 최종 test 수, allocation/CPU/depth 한계, trust metadata가
  인증·무결성을 제공하지 않는 경계를 적는다. 준비도 문서의 제목과 reader-facing
  heading은 한국어로 쓴다. README 예제는 완전한 `fn main`을 포함하고 focused
  crate 예제는 `serde` derive 의존성을 직접 선언한다.
  EN/KR benchmark README 모두 canonical fixture manifest/source,
  `serialization-0.5.0-v1`, bytes-only metric, encode/decode directions,
  provenance를 재사용하며 JSON 수치를 아직 포함하지 않는다고 명시한다.
  benchmark binary, CSV, chart, dependency, release dispatch는 만들거나 실행하지
  않는다.

- [x] **Step 5: locale parity와 Korean naturalness를 검사한다.**

  Run:
  `node /Users/debop/.codex/skills/bluetape-writer/scripts/audit-korean-terms.mjs README.ko.md crates/serialization/README.ko.md WIP.md CHANGELOG.md benchmark/serialization-benchmark/README.ko.md docs/release/2026-12-10-v0.5.1-json-readiness.md`

  Expected: findings가 0이거나 각 intentional context-specific result가 문서화된다.
  English/Korean README pair의 feature names, metadata constants, namespace,
  error behavior, warnings, example output이 일치해야 한다.

### Task 8: feature matrix, full validation 및 scoped review

- 복잡도: M
- 선행: Task 1–7
- 변경 범위: 전체 승인 diff, CI/workflow registration audit
- 패턴: `$bluetape-rs-patterns`, `$verification-before-completion`; 4-P에서
  `references/performance-stability-scan.md`

- [x] **Step 1: workspace package와 CI registration 범위를 확인한다.**

  `cargo metadata --no-deps --format-version 1`로 새 crate가 추가되지 않았음을
  확인한다. `rg -n 'crates/serialization|serialization' .github/workflows`
  와 현재 workflow files를 확인해 기존 workspace test job이 변경 경로를
  포함하는지 확인한다. 특별한 source path filter나 test registration이 없으면
  workflow 파일 변경은 N/A로 기록한다.

- [x] **Step 2: root default와 opt-in dependency tree를 확인한다.**

  Run:
  `cargo tree -p bluetape-rs --locked`

  Expected: 출력에 `serde_json`와 `bluetape-rs-serialization`이 없다.

  Run:
  `cargo tree -p bluetape-rs --no-default-features --features serialization-json --locked`

  Expected: `serde_json`와 `bluetape-rs-serialization`이 모두 나타나며 JSON
  feature만 opt-in된다.

  Run:
  `cargo tree -p bluetape-rs-serialization --no-default-features --features json --locked`

  Expected: direct JSON crate feature가 `serde_json`을 포함한다.

- [x] **Step 3: feature-off compile probe를 다시 확인한다.**

  Run:
  `RUSTFLAGS="--cfg bluetape_json_feature_off_probe" cargo check -p bluetape-rs-serialization --no-default-features --test feature_off --locked`

  Expected: 의도된 비영 종료와 JSON export가 비활성이라는 unresolved-import diagnostic.
  이 negative command의 실패는 expected evidence로 분리 기록한다. 기본 test/build
  명령 결과에 섞지 않는다.

- [x] **Step 4: format, targeted tests, doctest를 실행한다.**

  Run in order:

  ```bash
  cargo fmt --all
  cargo fmt --all -- --check
  cargo test -p bluetape-rs-serialization --no-default-features --features json --test json --locked
  cargo test -p bluetape-rs --no-default-features --features serialization-json --test serialization_json --locked
  RUSTDOCFLAGS="-D warnings" cargo test -p bluetape-rs-serialization --no-default-features --features json --doc --locked
  git diff --check
  ```

  Expected: formatting, direct API cases, root facade smoke, doctest warnings, and
  whitespace checks all pass. Preserve any intentional failure from Step 3 separately.

- [x] **Step 5: workspace/all-features/static/documentation validation을 직렬 실행한다.**

  Run in order:

  ```bash
  cargo test -p bluetape-rs --locked
  cargo test -p bluetape-rs --no-default-features --locked
  cargo test --workspace --locked
  cargo test --workspace --all-features --locked
  cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
  RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked
  cargo tree -e features --locked
  git diff --check
  ```

  Expected: all applicable commands pass on the current branch diff. Run commands
  sequentially to make the first failing validation attributable. A failure requires
  diagnosis and rerunning the affected ladder from targeted proof.

- [x] **Step 6: Step 4-P 성능/안정성 검토를 완료한다.**

  `references/performance-stability-scan.md` 기준으로 JSON encode/decode의
  allocation/copy, parser depth, size-check order, error redaction, failure-path
  determinism을 exact diff와 tests에 대조한다. 이 issue는 benchmark harness를
  수정하지 않으므로 JSON 성능 수치를 생성하지 않는다. #118 canonical fixture를
  사용한 비교가 구현 범위로 추가 요구되면 plan/review gate를 다시 열어 승인 범위를
  갱신한다. P0/P1은 수정하고 해당 test와 review lens를 재실행한다.

  반복 decode마다 `expected_metadata()`가 policy의 owned string을 clone하는 비용도
  관찰 항목에 포함한다. 현재 trait 계약을 바꾸지 않고, UTF-8 사전 검증 뒤
  `from_slice`가 다시 scan할 수 있는 비용과 함께 #118 canonical fixture/provenance로
  측정한 뒤 최적화를 판단한다. 이 이슈에서는 성능 수치를 주장하지 않는다.

- [x] **Step 7: Step 5 verifier와 six-perspective implementation review를 수행한다.**

  Step 5 verifier는 accepted spec/plan requirement-to-test map, scope, docs parity,
  risk-to-test map, current-tree validation, known gaps를 확인한다.
  Step 6-R은 performance, stability, security, Ops, developer/API, user/caller와
  main-session integration review를 실행한다. P0/P1은 수정하고 관련 test와
  lens를 재실행한다. 검토에서 보완된 경계는 invalid UTF-8 `String` target,
  escaped valid/malformed oversize input, multibyte UTF-8 byte limit, executable
  Markdown/Rustdoc 예시, direct `serde` derive dependency, resource/auth caveat다.
  독립 Step 5 verifier, API/security 재검토와 최종 writer 재검토가 PASS했다.
  여섯 관점 통합은 P0=0/P1=0이다. Ops 독립 lane은 완료되지 않아 main-session
  inline fallback으로 확인했으며 독립 attestation으로 기록하지 않는다. 두 성능 P2는
  Issue #118 측정으로 보류하고, 나머지 writer P2/P3 finding은 수정 후 재검토했다.
  로컬 pre-PR evidence는 준비됐지만 PR 생성, PR CI, Step 7-R, merge 권한을 뜻하지 않는다.

## 요구사항에서 증거로의 추적표

| 승인된 spec 요구 | 계획 task | 구현/검증 증거 |
| --- | --- | --- |
| optional `serde_json`/`json`/`serialization-json`, default 미포함 | 1, 2, 8 | feature-on/off tests와 `cargo tree` negative/positive evidence |
| canonical config, `json`/content-type/adapter/version/trust 검사 | 1, 3 | `tests/json.rs` constructor/config tests |
| struct/enum/`Vec<u8>`/Unicode typed round-trip | 1, 3, 8 | direct crate test와 root facade smoke |
| metadata-first typed decode, invalid UTF-8, Syntax/Data/Eof reason | 4 | order assertion과 exact kind/operation/reason tests |
| size boundary, error redaction, trailing-input policy, recursion guard | 4, 8 | bytes exact/over-limit, sentinel, nesting, trailing tests |
| compact human-readable string inspection | 5, 6, 7 | exact DTO output assertion, helper Rustdoc, 양언어 example |
| returned string의 민감정보/terminal 제어 문자 및 자동 log 금지 | 6, 7 | Rustdoc와 두 crate README의 redaction/escaping 경고; library가 log하지 않는 계약 |
| caller observability의 낮은 cardinality 제한 | 7 | format/adapter/version/operation/static reason만 허용; payload와 schema/type label 금지 |
| `JsonSerializer<T>`의 compile-time target 고정 | 1, 6 | runtime wrong-data test와 다른 target decode `compile_fail` doctest |
| caller-owned namespace/rollback/cache failure disposition | 4, 7 | README operation table과 namespace/rollback 설명; storage action은 범위 밖 |
| README/Rustdoc/WIP/CHANGELOG/readiness/benchmark parity | 6, 7 | touched paths와 locale parity read-back |
| quality bar와 #118 benchmark discipline | 7, 8 | fmt, targeted/workspace/all-features/clippy/doc/tree/diff; 측정 주장은 보류 |

## Step 3-P 위험 예측 및 구현 task 매핑

Step 3-R 완료 후 위험 signal, 완화/검증, 재검토 지점을 승인된 구현 task에
대조했다. 계획된 범위에 새로운 runtime 수명주기나 storage 동작이 없는지 함께
확인했다.

| 위험 | 조기 신호 | 완화/검증 | 구현 task | 복구 또는 재검토 지점 |
| --- | --- | --- | --- |
| JSON dependency가 root default로 전파 | default `cargo tree`에 JSON/serialization crate 표시 | optional dep와 additive facade feature, negative/positive tree | Task 2, 8 | manifest/lock 수정 후 feature matrix 재실행 |
| input이 target type을 우회하거나 metadata보다 먼저 parse | wrong metadata + malformed bytes가 parser reason을 반환 | compile-time `T`, metadata-first test | Task 3, 4, 6 | deserialize ordering 수정 후 hostile-input test 재실행 |
| 오류가 raw JSON/byte를 노출 | sentinel이 display/debug/source에 나타남 | static reason과 redacted adapter failure | Task 4, 6 | error mapping 수정 후 sentinel test 및 security lens 재실행 |
| schema change가 이전 namespace를 조용히 읽음 | fallback, migration, old namespace reuse가 문서/API에 생김 | caller-owned `json-v1-<type-schema>`, automatic fallback 금지 | Task 4, 7 | public docs/implementation review scope를 다시 승인 |
| result size 제한을 allocation 상한으로 오해 | API 문서가 parser/decoded object/CPU bound를 주장 | post-serialization limit 한계 명시, oversize ordering tests | Task 4, 5, 6, 7 | docs와 boundary tests를 함께 재검토 |
| UTF-8 prevalidation 비용이 의도치 않게 최적화되거나 누락 | `from_utf8` 사전 검사와 parser의 scan/copy 비용이 review에서 드러남 | payload-free invalid UTF-8 reason을 위한 의도된 비용으로 기록; 최적화는 #118 동일 fixture/provenance로만 판단 | Task 4, 8 | Step 4-P에서 측정 요청이 생기면 #118 scope와 승인 검토 |
| 로그/metric에 payload, schema, type 정보가 유입 | raw JSON/string 또는 type label이 telemetry field에 나타남 | Rustdoc/README/readiness에 low-cardinality 허용 필드와 금지 항목 기록; library 자동 log 금지 | Task 6, 7 | 문서와 redaction/observability 관련 contract test 범위를 재검토 |
| benchmark 비교에서 다른 fixture 또는 불충분한 provenance 사용 | fixture ID, iterations, direction, environment 불일치 | #118 manifest와 provenance 재사용, 이 PR에서 우위 주장 금지 | Task 7, 8 | 측정은 별도 승인된 #118 작업으로 분리 |
| runtime 운영 요구를 adapter에 오인 적용 | health/readiness, polling, retry, runbook 또는 rollout automation을 추가하려는 작업 | synchronous pure conversion 경계에서 blocking calls, polling/backpressure, Testcontainers, runtime runbook은 N/A; cache 조치는 caller 소유 | Task 7, 8 | 외부 IO/lifecycle가 추가되면 3-P와 plan review 재개 |
| 새 package/module이 CI에서 빠짐 | workspace metadata 또는 workflow path filter가 새 경로를 제외 | 기존 package 내부 feature module인지 확인하고 workflow 검색 | Task 8 | registration 필요가 드러나면 3-R 계획 갱신 |

동시성, cancellation, blocking calls, polling/backpressure, external IO, Testcontainers,
health/readiness endpoint, rollout automation, runtime runbook 및 resource shutdown은
adapter가 synchronous pure conversion 경계에 머무르므로 구체적으로 적용되지 않는다.
새 cache eviction/rebuild 동작도 추가하지 않으므로 fake backend lifecycle test는
범위 밖이다. 관측성을 추가하는 caller는 승인된 low-cardinality 필드만 쓰고 payload,
terminal control character, schema/type name을 기록하지 않는다. 이 N/A 범위는 JSON
parser hostile-input, recursion, redaction 테스트를 면제하지 않는다.

## Step 3-P/3-R 완료 전 계획 게이트 기록

- SPW-01: PASS — Issue #110, 승인 spec, 현재 Cargo/source/test/docs 경로,
  target reader와 output 언어를 고정했다.
- SPW-02: PASS — dependency 순서, exact files, TDD, validation, docs, rollback,
  hazards와 acceptance traceability를 task에 포함했다.
- SPW-03: PASS — 최종 계획·리뷰 문서에서 Korean naturalness checklist와
  terminology audit findings=0을 확인했다.
- SPW-04: PASS — API, feature, commands, file paths를 승인 spec과 현재 tree에
  대조했다. 업무 특성상 KDoc/diagram/CI registration은 concrete N/A를 기록했다.
- SPW-05: PASS — 계획과 통합 리뷰 Markdown을 끝까지 read-back해 header, code
  fences, tables, task order, review verdict, approval status를 확인했다.
- Step 3-R: PASS — 여섯 최신 관점과 main-session integration이 PASS이며
  P0=0/P1=0이다. 초기 호출자 P1은 보완 후 재검토에서 해소했다.
- Step 3-P: PASS — 모든 위험 행에 조기 signal, 완화/검증, 구현 task와 재검토
  지점을 연결했다. runtime/cache 비적용 범위와 benchmark 격리를 확인했다.
- 사용자 계획 승인: PASS — 2026-12-11 승인, 승인된 계획 commit은
  `c8f3a8bb610d8f9bcc3e698892771facc58b02c6`이다. 승인된 구현 범위는 issue-scoped
  worktree의 로컬 구현/검증이며 PR/push/merge 권한은 별도다.
- receipt note: API와 caller 재검토의 lane-complete 이벤트는 command deadline 뒤에
  기록되었다. 실제 native 응답 완료 시각은 복구할 수 없어 기한 내 완료로 주장하지
  않으며, 정확한 결과와 empty write-scope read-back을 그대로 기록했다.
- 구현/테스트/CI: 계획 단계에서는 실행하지 않는다.

## 계획 단계 DoD

- 목표 상태: Step 3 계획이 reviewable하며 모든 accepted criteria가 ordered task와
  concrete test/evidence에 연결된다.
- 완료: Step 3-R 여섯 관점과 integration P0=0/P1=0, Step 3-P 위험 검토,
  SPW-01~05.
- 계획 승인 조건: PASS — 2026-12-11 승인 기록과 승인 commit은 위에 명시했다.
- 계획 단계 DoD: `PASS` — 당시에는 구현/검증을 실행하지 않았다. 이후 승인된
  Step 4 구현과 로컬 검증은 Task 1–8 체크리스트에 기록했다. Step 5 verifier와
  Step 6-R local review는 P0=0/P1=0으로 완료했다. PR exact-head CI와 Step 7-R은
  후속 delivery gate로 남는다.
- 별도 권한이 필요한 것: PR, push, merge, publish, release dispatch, cache
  migration/deletion.
- rollback: 승인된 계획은 issue-scoped branch의 tracked artifact로 유지한다. 의미 있는
  수정은 3-R에서 영향을 받는 perspective를 다시 실행하고, 설계 의미가 바뀌면
  승인된 spec으로 되돌아가 Step 2-R 및 사용자 승인을 갱신한다.
