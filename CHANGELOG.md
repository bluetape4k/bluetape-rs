# 변경 기록

이 프로젝트의 주요 변경 사항을 이 파일에 기록합니다.

## [v0.5.5] - 2026-12-21

이번 cumulative workspace release는 `0.5.0`부터 `0.5.5`까지의
serialization·benchmark 작업을 함께 배포합니다.

### 추가

- Issue #115의 Apache Fory xlang/IDL 평가 fixture, provenance와 blocked
  cross-language evidence를 benchmark-only artifact로 포함합니다.
- Issue #120~#123의 cross-repository SerDe fixture/manifest, benchmark-only
  runner, accepted report/recommendation matrix와 측정 기반 Postcard tuning
  evidence를 포함합니다.

### 변경

- publish 대상 9개 crate와 `publish = false` benchmark package 3개를
  workspace version `0.5.5`로 정렬합니다.
- root path dependency pin, `Cargo.lock`, README 양언어, `WIP.md`와 release
  guide를 현재 cumulative release 범위에 맞춥니다.
- benchmark report는 Rust-only 관측과 unavailable/blocked gap을 보존하며
  cross-language ranking이나 global serializer default를 주장하지 않습니다.

### 버그 수정

- 기존 `0.5.0` baseline fixture와 adapter public contract를 제거하거나
  변경하지 않습니다.

### 제거

- Apache Fory production adapter, implicit fallback, dynamic registry와 schema
  registry는 이번 release에서 추가하지 않습니다. Issue #148의 `0.5.6`
  범위로 유지합니다.

### 검증

- `cargo metadata --no-deps --format-version 1 --locked`
- `cargo fmt --all -- --check`
- `cargo test --workspace --all-features --locked`
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked`
- `cargo publish --workspace --dry-run --locked`
- `git diff --check`와 Korean terminology audit

## [v0.5.3] - 2026-12-14

이번 cumulative workspace release는 `0.5.0` binary/Postcard, `0.5.1` JSON,
`0.5.2` Protobuf, `0.5.3` Avro serialization line을 함께 배포합니다.

### 추가

- Issue #117의 `bluetape-rs-serialization`에 opt-in `avro` feature를
  추가하고, root facade에 `serialization-avro`를 연결했습니다.
- `AvroSerializer<Writer, Reader>`는 caller가 제공한 writer/reader schema를
  고정하고 Avro Object Container File header, schema compatibility,
  `null`/`deflate` codec, payload-free typed error를 사용합니다. Schema
  registry, dynamic type discovery, automatic fallback은 범위에 포함하지
  않습니다.
- 기존 six-fixture manifest를 재사용한 Avro benchmark CSV/Markdown/raw
  artifact와 schema/setup cost 관측을 추가했습니다. `0.5.0` baseline과
  cross-repository `0.5.5` 작업 범위는 변경하지 않았습니다.
- Issue #116의 `bluetape-rs-serialization`에 opt-in `protobuf`와
  `protobuf-any` feature를 추가하고, root facade에
  `serialization-protobuf`와 `serialization-protobuf-any`를 연결했습니다.
- `prost::Message` target을 compile-time에 고정하는 `ProtobufSerializer<T>`와
  exact `prost::Name::type_url()`을 검사하는 `ProtobufAnySerializer<T>`를
  추가했습니다. 두 adapter 모두 canonical metadata, metadata 선검증,
  payload-free malformed-input error, 16 MiB pre-parser byte cap을 사용합니다.
- checked-in six-fixture Protobuf mapping과 checksum을 사용하는
  `serialization-benchmark` cross-format harness, CSV/Markdown/raw 결과와
  provenance를 추가했습니다. `0.5.0` baseline fixture와 report는 변경하지
  않았습니다.

### 변경

- 모든 publish 대상 crate와 `publish = false` benchmark package metadata를
  workspace release version `0.5.3`으로 정렬했습니다.
- 영문/한국어 root README, serialization crate README, root facade Rustdoc,
  benchmark README와 `WIP.md`에 Avro feature mapping, schema evolution,
  codec 범위, caller-owned namespace/rollback 정책을 동기화했습니다.
- 영문/한국어 root README, serialization crate README, root facade Rustdoc,
  crate module Rustdoc, `WIP.md`에 Protobuf feature mapping, usage example,
  `protobuf-v1-*`/`protobuf-any-v1-*` namespace, rollout 순서, cache miss,
  rollback, telemetry 제한을 동기화했습니다.
- `google.protobuf.Any`는 일반 Protobuf와 wire shape가 다르므로 비교 가능한
  benchmark 표에서 제외하고, gRPC/tonic, dynamic registry, Avro/Fory,
  automatic fallback은 범위 밖으로 명시했습니다.

### 버그 수정

- Avro malformed/truncated payload와 schema mismatch에서 backend payload와
  value가 오류 문구에 노출되지 않도록 했습니다.
- Protobuf metadata/type URL 불일치와 malformed wire input에서 raw payload,
  URL, adapter source가 오류 메시지에 노출되지 않도록 했습니다.

### 제거

- 이번 구현에서 기존 public API나 `0.5.0` benchmark baseline artifact를
  제거하지 않았습니다.

### 검증

- `cargo fmt --all -- --check`, focused core/Any adapter와 root facade test,
  focused/root Rustdoc doctest, `cargo check` no-feature graph와 feature-off
  compile probe를 실행했습니다.
- `cargo test --workspace --all-features --locked`,
  `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`,
  `cargo doc --workspace --all-features --no-deps --locked`,
  `git diff --check`를 실행해 전체 workspace 증거를 새로 확인했습니다.
- `cargo tree`로 no-feature graph에는 production `prost`가 없고, `protobuf`에는
  `prost`, `protobuf-any`에는 `prost-types`가 추가되는 것을 확인했습니다.
- Benchmark fixture mapping 및 selected-feature test를 실행했습니다.
- Benchmark provenance는 source commit `c6c9f4c901a92089c473e692369f1f3e999191d7`,
  checked-in fixture/checksum manifest, exact feature command, cold/warm setup
  observation을 기록합니다. Local output은 비교 baseline이며 성능 우위나
  cross-language compatibility를 증명하지 않습니다.
- 문서 terminology audit은 6개 Korean file에서 `findings=0`으로 통과했습니다.

## [v0.5.1] - 2026-12-12

#### 추가

- cache-first serialization contract 위에 `serde_json`을 사용하는 opt-in typed
  JSON adapter와 root facade feature `serialization-json`을 추가했습니다.
- Cache envelope용 bytes API와 compact JSON string inspection helper를
  제공했습니다.
- `0.5.0`에서 준비한 typed Postcard binary adapter와 framework-free test
  support를 같은 workspace release line으로 포함했습니다.

#### 변경

- JSON metadata, 오류 분류, cache 조치, namespace/rollback, telemetry 제한을
  caller-owned 계약으로 문서화했습니다.
- 모든 publish 대상 workspace package와 benchmark metadata를 `0.5.1`로
  정렬하고 README 양언어, serialization crate 문서, `WIP.md`, release
  readiness 안내를 현재 stable line에 맞췄습니다.

#### 검증

- `cargo test -p bluetape-rs-serialization --no-default-features --features json --test json --locked`
- `cargo test -p bluetape-rs --no-default-features --features serialization-json --test serialization_json --locked`
- `cargo test -p bluetape-rs-serialization --no-default-features --features json --doc --locked`
- `cargo test -p bluetape-rs --locked`
- `cargo test -p bluetape-rs --no-default-features --locked`
- `cargo test --workspace --locked`
- `cargo test --workspace --all-features --locked`
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked`
- `cargo tree -e features --locked`
- `cargo fmt --all -- --check`
- `node /Users/debop/.codex/skills/bluetape-writer/scripts/audit-korean-terms.mjs README.ko.md crates/serialization/README.ko.md WIP.md CHANGELOG.md benchmark/serialization-benchmark/README.ko.md docs/release/2026-12-12-v0.5.1-release-readiness.md`
- `git diff --check`

`develop` release-prep PR, `main` 승격, signed tag, GitHub Release와 crates.io
publish는 이 준비 기록 이후의 별도 release gate에서 수행합니다.

### [v0.5.0] 릴리스 준비 중

#### 추가

- `bluetape-rs-serialization`의 cache-first binary serialization contract와
  opt-in typed Postcard adapter를 `0.5.0` workspace line으로 정렬했습니다.
- root facade의 `serialization`, `serialization-postcard`,
  `serialization-test-support` feature 경계와 framework-free test support를
  함께 기록했습니다.
- `#114` 릴리스 준비 근거와 `#118` benchmark 후속 범위를 문서화했습니다.

#### 변경

- root facade, focused crate, serialization crate, compression benchmark
  package metadata를 모두 `0.5.0`으로 정렬했습니다.
- README 양언어, crate README, `WIP.md`, release guide를 동일한
  binary-first serialization 범위와 미게시 상태로 맞췄습니다.

#### 검증

- `cargo metadata --no-deps --format-version 1`
- `cargo fmt --all --check`
- `cargo test --workspace --all-features --locked`
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked`
- `cargo publish --workspace --dry-run --locked`
- `git diff --check`

실제 tag, `main` 승격, GitHub Release, crates.io publish는 별도 릴리스 작업으로
남깁니다.

## [v0.4.0] - 2026-06-11

### 추가

- 추가 기능 플래그 뒤에서 gzip, zlib, deflate, zstd, lz4, snappy 압축기를
  제공하는 선택형 `bluetape-rs-compression` crate를 추가했습니다.
- `bluetape-rs`를 통해 압축 헬퍼를 사용하려는 호출자를 위해 선택형 루트
  crate `compression` facade feature를 추가했습니다.
- 동일 조건의 benchmark fixture 생성, Go raw capture, 그리고 JSON, text,
  binary, random payload에서 `bluetape-rs`, `bluetape-go`,
  `bluetape4k-io` 압축기를 비교하는 재현 가능한 Rust benchmark runner를
  추가했습니다.
- `docs/benchmark`와 `docs/images/readme-charts` 아래에 benchmark CSV,
  Markdown 비교 보고서, chart asset을 추가했습니다.
- 설정을 인식하는 decompression limit, 64 MiB 기본 decode safety limit,
  `Read`/`Write` stream copy helper, `bluetape-rs-compression`용 직접
  stream reader/writer constructor를 추가했습니다.

### 검증

- `cargo metadata --no-deps --format-version 1`
- `cargo fmt --all --check`
- `cargo test --workspace --all-features --locked`
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked`
- `cargo publish --workspace --dry-run --locked`

## [v0.3.1] - 2026-06-10

### 변경

- `0.3.0` 마일스톤 릴리스에서 모든 workspace package를 `0.3.1`로
  맞추어 정정했습니다.
- 루트 facade와 모든 집중형 crate를 하나의 workspace release version으로
  배포했습니다.
  - `bluetape-rs`
  - `bluetape-rs-core`
  - `bluetape-rs-logging`
  - `bluetape-rs-test`
  - `bluetape-rs-collections`
  - `bluetape-rs-async`
  - `bluetape-rs-codec`
- downstream 사용자가 일관된 `0.3.1` version으로 workspace crate에
  의존할 수 있도록 README 설치 예제를 업데이트했습니다.

### 릴리스 정정

- `bluetape-rs-codec@0.3.0`이 이미 crates.io에 배포되었으므로
  `v0.3.0`은 변경하지 않습니다.
- 완전한 `0.3.x` workspace release에는 `v0.3.1`을 사용합니다.

### 검증

- `cargo fmt --all --check`
- `git diff --check`
- `cargo test --workspace --all-features --locked`
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked`
- `cargo publish --workspace --dry-run --locked`

## [v0.3.0] - 2026-06-10

완전한 workspace release에서는 `v0.3.1`이 이를 대체합니다.

### 추가

- strict hex, Base64 standard, Base64 URL-safe, Bitcoin Base58, byte-oriented
  Base62, UTF-8 text boundary helper를 제공하는 `bluetape-rs-codec`
  `0.3.0`을 추가했습니다.
- `bluetape-rs`를 통해 codec helper를 사용하려는 호출자를 위해 선택형
  루트 crate `codec` facade feature를 추가했습니다.
- 호출자가 소유한 잘못된 입력에 대해 위치 정보가 포함된 hex와 base-N
  실패, 손실 없는 UTF-8 text 실패를 포함하는 typed decode error를
  추가했습니다.
- hex, Base64, Base58, Base62, UTF-8 text helper를 대상으로 public
  crate-boundary integration test를 추가했습니다.

### 변경

- private shared base-N 구현의 source-local test는 유지하면서 public codec
  test를 `crates/codec/tests/` 아래로 분리했습니다.
- compression은 `0.4.0`, serde 기반 serialization은 `0.5.0`으로
  계속 연기됨을 확인했습니다.

### 검증

- `cargo fmt --all --check`
- `git diff --check`
- `cargo test -p bluetape-rs-codec --all-features --locked`
- `cargo test --workspace --all-features --locked`
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked`
- `cargo llvm-cov --workspace --all-features --locked --lcov --output-path coverage/lcov.info`
- `cargo publish -p bluetape-rs-codec --dry-run --locked`

## [v0.2.0] - 2026-06-10

### 추가

- 집중형 iterator, slice, map, pagination, grouping, chunking, error-aware
  transform helper를 제공하는 `bluetape-rs-collections` `0.2.0`을
  추가했습니다.
- Tokio 우선 bounded task execution, cancellation, timeout, deadline,
  shutdown coordination helper를 제공하는 `bluetape-rs-async` `0.2.0`을
  추가했습니다.
- cancellation, dropped future, join failure, bounded execution, collection
  helper 경계를 검증하는 결정적 async 및 concurrency test를 추가했습니다.
- 현재 collections 및 async/concurrency release train을 위한 README
  architecture diagram과 crate-level usage example을 추가했습니다.

### 변경

- 향후 crate 작업이 처음부터 Rust module convention을 따르도록 큰
  `lib.rs` 파일에서 implementation module을 분리했습니다.
- pull-request check, coverage reporting, clippy, rustdoc, nightly workflow
  coverage를 추가하여 CI를 강화했습니다.

### 검증

- `cargo fmt --all --check`
- `git diff --check`
- `cargo test --workspace --all-features --locked`
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`
- `cargo llvm-cov --workspace --all-features --locked --lcov --output-path coverage/lcov.info`
- `cargo publish --workspace --dry-run --locked`

## [v0.1.1] - 2026-06-10

### 변경

- `bluetape-rs-core`, `bluetape-rs-logging`, `bluetape-rs-test`의 기반
  public API Rustdoc을 보강했습니다.
- validation, logging, async assertion, concurrency, temporary directory
  helper에 대해 compile-checked example과 명시적 error contract를
  추가했습니다.
- 향후 contributor와 agent를 위한 repository-local Rust ecosystem
  convention 지침을 문서화했습니다.

### 검증

- `cargo fmt --all --check`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo doc --workspace --no-deps`
