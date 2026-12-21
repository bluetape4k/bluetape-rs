# WIP

기준일: 2026-12-21 KST
범위: `0.5.5` cumulative stable release 준비·배포·closeout 이후
`0.5.6` Apache Fory production adapter 작업 전환.

## 현재 대상 릴리스

`v0.5.5` - cache-first binary, JSON, Protobuf, Avro, Fory evaluation와
cross-repository SerDe benchmark/report/tuning evidence를 포함하는 cumulative
stable release.

이 릴리스는 `bluetape-rs-serialization` contract와 typed Postcard, JSON,
Protobuf, Avro adapter를 동일한 workspace version으로 정렬하고, Fory 평가와
benchmark-only report evidence를 함께 기록합니다. `0.4.0` compression은
이전 stable line이며, `0.5.5`는 이 workspace의 현재 stable release target입니다.

## 현재 상태

- 이 repository는 Rust 2024 workspace이며, root facade crate
  `bluetape-rs`와 core, logging, test support, collections, async helper,
  codec helper, compression helper, serialization contract용 집중형 crate로
  구성됩니다.
- 현재 stable train target은 `0.5.5`입니다. `0.5.0` binary, `0.5.1` JSON,
  `0.5.2` Protobuf, `0.5.3` Avro, `0.5.4` Fory evaluation과 `0.5.5`
  benchmark/report/tuning evidence를 cumulative release로 묶어 stable
  promotion과 package publish evidence를 남깁니다.
- feasibility research는
  `docs/research/2026-06-08-backend-library-feasibility.md`에 있습니다.
- `0.5.0` 구현·문서 child issue와 `0.5.1`/`0.5.2`/`0.5.3` adapter는 이번
  `0.5.5` cumulative release에 포함됩니다.
- benchmark 비교 데이터는 `docs/benchmark`에 보존합니다.
- `0.5.4` Issue #115 Fory xlang/IDL 평가는 benchmark-only evidence로 유지하고,
  `0.5.5` benchmark/report/tuning closeout 뒤 `0.5.6` Issue #148에서만
  production adapter를 검토합니다.
- Issue #111에서 `postcard` feature와 root facade의
  `serialization-postcard` feature 뒤에 typed Postcard binary adapter를
  추가했습니다. Metadata 선검증, trailing byte 거부, payload-free error,
  `postcard-v1` namespace 격리와 caller-owned cache miss/rollback 정책을
  문서화했습니다.
- Issue #112에서 focused crate의 `test-support`와 root facade의
  `serialization-test-support`를 추가했습니다. 이 feature는 framework-free
  assertion만 제공하며 format 선택이나 cache 정책을 구현하지 않습니다.
- GitHub milestone `0.5.1`의 Issue #110 JSON adapter는 PR #140으로
  `develop`에 병합되었습니다. 이번 release prep은 해당 구현과 기존
  `0.5.0` binary, `0.5.2` Protobuf, `0.5.3` Avro line, `0.5.4` Fory 평가와
  `0.5.5` benchmark evidence를 `0.5.5` workspace version으로 정렬하고
  stable promotion·tag·publish evidence를 남깁니다.
- 다음 GitHub milestone `0.5.2`의 Issue #116은 typed Protobuf adapter를
  추적합니다. `prost` 기반 typed target contract, opt-in `Any`/type URL,
  compatibility fixture와 security boundary를 별도 issue-scoped worktree에서
  설계·구현합니다.
- Issue #113에서 root README, 한국어 README, facade Rustdoc, crate README와
  이 roadmap의 binary-first 범위와 feature flag 이름을 동기화했습니다.
- Issue #114의 workspace package version, Cargo.lock, CHANGELOG, README,
  `WIP.md`, release guide, release-readiness evidence는 이번 `0.5.3`
  cumulative release에서 정리했습니다.
- GitHub milestone `0.5.0`의 #118은 선택한 Postcard binary adapter의 고정
  canonical fixture source/checksum, encode/decode metric, raw evidence와
  cross-format report schema를 제공합니다. 후속 cross-repository 비교와
  성능 튜닝은 `0.5.5`에서 진행합니다.
- GitHub milestone `0.5.5`에서는 `bluetape-rs`, `bluetape-go`,
  `bluetape4k-projects`의 same-environment, same-scenario SerDe benchmark를
  추적하고, 이어서 측정된 성능 튜닝을 진행합니다.
- Issue #120은 계약-only fixture·manifest·scenario matrix를 구현했습니다.
  [canonical JSONL](docs/benchmark/serde-cross-repo-fixtures-v1.jsonl),
  [checksum manifest](docs/benchmark/serde-cross-repo-fixtures-manifest.csv),
  [150행 scenario matrix](docs/benchmark/serde-cross-repo-scenario-matrix.csv)를
  고정하고, 기존 `serialization-0.5.0-v1` artifact는 변경하지 않습니다.
  #121은 benchmark-only runner, #122는 accepted report/recommendation, #123은
  측정 근거가 있는 tuning만 담당합니다.
- Issue #121 benchmark-only runner는 strict JSONL/CSV contract validation,
  feature별 typed adapter selection, 다섯 timed stage와 두 correctness-only
  scenario, zstd level 3, 세 repetition raw body/hash, per-repetition와 batch
  `COMPLETED.json` lifecycle을 구현했습니다. `--contract-smoke`의 58
  logical rows/repetition과 174 physical rows를 생성합니다. Issue #122의
  [accepted report](docs/benchmark/serde-cross-repo-0.5.5-report.md)는 Rust-only
  median과 recommendation matrix, provenance, durable raw artifact를 공개하며
  Go/JVM/Fory unavailable gap을 합성하지 않습니다. 이 결과는 cross-language
  ranking이나 release 근거, global serializer default가 아닙니다.
- Issue #116 구현 worktree에서는 `prost` 0.14.6 기반 `protobuf`와
  `protobuf-any` feature, root facade의 `serialization-protobuf`와
  `serialization-protobuf-any` feature를 추가했습니다. 기본 feature graph는
  그대로 가볍게 유지하며, Protobuf 경로는 Serde derive 없이 typed
  `prost::Message` target을 사용합니다.
- Core adapter는 canonical `protobuf`/`application/protobuf`/`prost`/version
  `1` metadata를 사용하고, Any adapter는 `prost-any`와 exact
  `prost::Name::type_url()` 검사를 사용합니다. Metadata와 16 MiB pre-parser
  byte cap을 먼저 확인한 뒤 parser를 호출하며 malformed input과 Any URL
  mismatch는 payload-free error로 반환합니다.
- Six-fixture benchmark harness는 checked-in Protobuf fixture와 checksum
  manifest를 사용해 Postcard/JSON/Protobuf만 같은 표에서 비교합니다. Any는
  별도 wire shape라 비교 표에서 제외하며, generated CSV/Markdown/raw 결과는
  `0.5.0` baseline과 fixture manifest를 보존한 local baseline입니다.
- Issue #117은 `apache-avro` 0.21.0 기반 schema-first adapter로 구현했습니다.
  `serialization-avro`와 `serialization-avro` root facade feature는 명시된
  writer/reader schema, OCF writer schema header, `null`/`deflate` codec,
  compatibility·malformed-input·payload-redaction test를 제공합니다.
- Avro benchmark는 기존 six-fixture manifest를 재사용하고 schema/setup 관측을
  encode/decode loop와 분리한 `serialization-0.5.3-rust.{csv,md}` 및 raw
  artifact로 보존합니다. Cross-repository 비교와 측정된 성능 튜닝은 `0.5.5`
  범위로 남깁니다.

- Issue #115 후속 worktree에서는 `fory-compiler==1.7.8`로 checked-in FDL을
  검증하고 Rust·Go·Kotlin·Java·Python generated source hash를 고정했습니다.
  다섯 언어 locked runner와 runtime round-trip이 아직 없으므로 xlang/IDL
  600-row matrix는 partial success가 아닌 `BLOCKED` evidence로 남깁니다.

## `0.1.0` 범위

1. Rust 2024용 workspace layout, crate naming, feature-flag policy, release
   hygiene, CI command를 확립합니다.
2. typed validation error, validation helper, string helper, small numeric
   check를 위한 `bluetape-rs-core`를 추가합니다.
3. 낮은 설정 부담의 `tracing` setup, structured field, request/task
   correlation, bounded correlation ID, scoped test capture를 위한
   `bluetape-rs-logging`을 추가합니다.
4. async test helper, `MultithreadingTester`, `SuspendedJobTester`,
   assertion helper, temporary-resource cleanup, 향후 Testcontainers 지원
   경계를 위한 `bluetape-rs-test`를 추가합니다.
5. `README.md`, `README.ko.md`, WIP status가 동일한 package 범위와
   caveat를 설명하도록 public docs와 example을 갱신합니다.

## 릴리스 체크리스트

브랜치 정책:

- `develop`을 default branch이자 active development center로 사용합니다.
- `main`을 최신 안정 릴리스 소스 브랜치로 사용합니다.
- stable version tag와 GitHub Release를 만들기 전에 검증한 `develop` tree를
  `main`으로 promote합니다.
- operational release flow는 `docs/release/release-guide.md`에 유지합니다.

1. workspace crate가 additive feature flag를 사용해 Rust 2024에서 compile됩니다.
2. public API에 English Rustdoc과 success, failure, boundary, 적용 가능한
   feature-flag behavior test가 있습니다.
3. `bluetape-rs-logging`은 library code에서 global subscriber를 강제하지
   않고 `tracing`과 통합됩니다.
4. `bluetape-rs-test`는 ownership과 cleanup을 명시하지 않는 한 global
   mutable test state를 사용하지 않습니다.
5. `cargo fmt --all`, `cargo test --workspace`,
   `cargo test --workspace --all-features`,
   `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
   `git diff --check`로 validation을 통과합니다.
6. public behavior, package scope, roadmap 변경에 대한 README parity를
   유지합니다.

## 마일스톤 로드맵

이 로드맵은 package contract를 Rust 네이티브로 유지하면서
`bluetape-go`의 큰 구성을 따릅니다. GitHub milestone `0.5.2`는 현재
Protobuf 구현 workline이며, cache payload foundation을 Avro, Fory 및
cross-repo benchmark 후속 작업보다 먼저 확장합니다.

| Milestone | 주제 | 비고 |
|---|---|---|
| `0.1.0` | Core helper, logging, test support | Rust workspace hygiene, `bluetape-rs-core`, `bluetape-rs-logging`, `bluetape-rs-test`, docs parity. |
| `0.1.1` | 회고 기반 품질 마무리 | `0.1.0` 이후 발견한 누락 spec, review evidence, CI metadata, docs gap 보완. |
| `0.2.0` | Collections 및 async/concurrency helper | 집중형 iterator/map helper, Tokio task helper, bounded concurrency, cancellation/deadline helper. |
| `0.3.0` | Codec helper | Base encoder, hex, URL-safe codec, small binary/text codec helper. |
| `0.4.0` | Compression helper | Opt-in compression helper, safe default, streaming boundary, registry-style codec selection. |
| `0.5.0` | Core + binary serialization | Cache-first serializer/deserializer trait, binary payload contract, typed error, format metadata, trust profile, first binary adapter. |
| `0.5.1` | JSON serialization | `serde_json` bytes-first adapter, UTF-8 string helper, explicit typed decode, malformed-input test. |
| `0.5.2` | Protobuf serialization | Typed Protobuf adapter, opt-in `Any`/type URL 처리, static target decode, compatibility fixture. |
| `0.5.3` | Avro serialization | Schema-first Avro adapter, writer/reader schema 처리, codec interaction, schema evolution test. |
| `0.5.4` | Fory cross-language 평가 | Rust, Go, Kotlin, Java, Python 간 Apache Fory compatibility matrix; default 채택 전 benchmark 및 safety evidence. |
| `0.5.5` | Cross-repo SerDe benchmark 및 성능 튜닝 | `bluetape-rs`, `bluetape-go`, `bluetape4k-projects`의 same-environment benchmark scenario, 비교 가능한 report, 측정된 안전한 최적화. |
| `0.6.0` | Testcontainers fixture | 명시적 feature 뒤의 PostgreSQL, Redis, MySQL, NATS, Kafka, emulator fixture boundary. |
| `0.7.0` | Relational SQL DSL 및 repository helper | Inspectable SQL AST, dialect rendering, bind separation, SQLx adapter; ORM은 주장하지 않음. |
| `0.8.0` | Resilience primitive | Retry, timeout, circuit breaker, bulkhead, backoff, policy composition, observability hook. |
| `0.9.0` | Leader election | Fencing token을 사용하는 Redis, RDB, etcd, Kubernetes Lease leader election; fixture support와 SQL foundation에 의존. |
| `0.10.0` | Cache 및 coordination | Local TTL cache, same-key load collapse, Redis lock, rate limiting, coordination example. |
| `0.11.0` | Portable utility package | ID, JWT, measured value, money, probabilistic structure, utility stabilization. |
| `0.12.0` | Research 및 crypto/encryption gate | 더 큰 domain을 위한 Tink/encryption feasibility 및 research gate. |
| `0.13.0` | AWS helper package 및 example | 공식 AWS SDK for Rust를 감싸는 thin helper와 emulator 기반 example. |
| `0.14.0` | Text package | Aho-Corasick search, blockword masking, tokenizer feasibility, language detection. |
| `0.15.0` | Audit 및 event package | Audit workload에서 영감을 얻은 상태 기록, diff, outbox, event-stream primitive. |
| `0.16.0` | Graph package 및 example | Driver maturity review 후 graph abstraction, graph I/O, 선택한 backend adapter. |
| `0.17.0` | Rule engine research 및 구현 | Research가 범위를 정당화할 때 rule model, evaluation contract, integration example. |

## 작업 큐

### `0.1.0` - 기반

- workspace structure와 crate naming policy를 만듭니다.
- MSRV, Rust 2024, feature-flag, release hygiene rule을 정의합니다.
- typed validation error, validation helper, string helper, small numeric check를
  위한 `bluetape-rs-core`를 추가합니다.
- `tracing` setup helper, structured field, bounded correlation ID, scoped test
  capture를 위한 `bluetape-rs-logging`을 추가합니다.
- eventual/consistent assertion, `MultithreadingTester`,
  `SuspendedJobTester`, async test helper, temporary resource cleanup을 위한
  `bluetape-rs-test`를 추가합니다.
- `README.md`, `README.ko.md`, WIP를 동기화합니다.

#### `bluetape-rs-core` 범위

사용한 근거:

- `bluetape-go/core`는 의도적으로 범위가 좁습니다. validation helper,
  pointer-like optional value helper, zero/default helper, string helper, small
  numeric check를 제공합니다.
- `bluetape4k-core`는 validation, codec, collections, concurrency, ranges,
  Java time, Apache wrapper, functional helper, runtime utility까지 훨씬
  넓습니다. 이 category를 `0.1.0`에 그대로 복사하지 않습니다.

`0.1.0`에 포함:

- typed validation error: field/name, 필요한 경우 invalid value,
  `std::error::Error`를 지원하는 stable error message.
- validation helper: non-empty string, non-blank string, inclusive range,
  half-open range, positive number, non-negative number.
- Option/result helper는 `0.1.0`에 의도적으로 포함하지 않습니다. 현재
  범위에서는 standard combinator가 더 명확합니다.
- string helper: `has_text`, empty/blank fallback helper, UTF-8 byte-boundary
  truncation, prefixed hex format check.
- numeric helper: invalid-range error를 반환하는 checked clamp와 small hex
  digit predicate.
- success, failure, boundary, Unicode, invalid-range case를 위한 public
  Rustdoc example과 test.

`0.1.0`에서 연기:

- Codec/base encoder는 `0.3.0`으로 연기합니다.
- general-purpose collections와 async/concurrency helper는 `0.2.0`으로
  연기합니다.
- Compression은 `0.4.0`으로 연기합니다.
- Serialization은 `0.5.0`으로 연기합니다.
- Testcontainers는 `0.6.0`으로 연기합니다.
- ID generation, time DSL, money, measurement, probabilistic structure 및
  기타 portable utility는 `0.11.0`으로 연기합니다.
- Kotlin contract, Apache wrapper API, Java reflection helper, virtual
  thread, Reactor, Java Time DSL과 같은 JVM/Kotlin 전용 개념은 제외합니다.

### `0.2.0` - Collections 및 Async/Concurrency Helper

- `std`, `itertools` 또는 기존 crate가 명확한 해답을 제공하지 않는
  경우에만 집중형 collection helper를 추가합니다. iterator, map, slice,
  page value helper를 포함한 `bluetape-rs-collections`로 구현했습니다.
- Tokio 우선 task group과 bounded concurrency helper를 추가합니다. 처음에는
  `try_map_bounded`, `map_bounded_collect`를 포함한
  `bluetape-rs-async`로 구현했습니다.
- cancellation, timeout, shutdown, deadline helper를 추가합니다.
  `with_timeout`, `with_deadline`, `run_until_cancelled`,
  `with_timeout_or_cancel`, `CancellationSource`, `CancellationToken`,
  shutdown signal pair로 구현했습니다.
- `bluetape-rs-test`를 사용해 결정적 async test pattern을 추가합니다.
  paused time, bounded stress, eventual/consistent assertion을 포함한
  integration coverage를 구현했습니다.
- test에서 task leak이나 unbounded resource growth가 없음을 증명합니다.
  시작한 sibling future에 대해 abort/drain 및 drop-counter check를
  구현했습니다.
- `0.2.0`에서 연기한 항목: codec, compression, serialization,
  Testcontainers, SQL, resilience, leader election, cache/coordination, AWS,
  text, audit, graph, rule-engine 작업.

### `0.3.0` - Codec Helper

- strict hex, Base64 standard, Base64 URL-safe, Bitcoin Base58, byte-oriented
  Base62, UTF-8 text boundary helper를 포함한 `bluetape-rs-codec`로
  구현했습니다.
- codec API에서 allocation과 typed decode error contract를 명시했습니다.
- crate-boundary example과 test를 추가했습니다. usage pattern이 안정적인
  measurement surface를 정당화할 때까지 benchmark는 연기합니다.

### `0.4.0` - Compression Helper

- additive feature flag 뒤에서 gzip, zlib, deflate, zstd, lz4, snappy 압축기를
  제공하는 초기 `bluetape-rs-compression` crate를 구현했습니다.
- registry-style algorithm selection을 사용하는 typed configuration과 error
  contract를 추가했습니다.
- config-aware decompression safety limit, 64 MiB 기본 decode safety limit,
  stream copy helper, `Read`/`Write` boundary용 직접 stream
  reader/writer constructor를 추가했습니다.
- JSON, text, binary, random payload에서 `bluetape-rs`,
  `bluetape-go`, `bluetape4k-io`를 비교하는 동일 조건 benchmark runner와
  report를 추가했습니다.

### `0.5.0` - Core + Binary Serialization

- Rust 네이티브 serializer/deserializer contract를 위한 serialization crate
  boundary를 추가합니다.
- Issue #108은 `crates/serialization`을 package
  `bluetape-rs-serialization`, library `bluetape_rs_serialization`, opt-in
  root facade feature `serialization`으로 추가했습니다.
- Issue #109는 typed `Serializer`/`Deserializer`와
  `BinarySerializer` trait, `SerializedPayload`, `PayloadMetadataPolicy`,
  typed error, safe config default, format id, content type, version, adapter
  id, trust profile vocabulary로 contract layer를 추가했습니다.
- Issue #111은 `PostcardSerializer<T>`를 `postcard` format/adapter ID와
  envelope version `1`로 구현했습니다. 기본 feature는 그대로 비활성이고,
  `TrustedInternal` 및 `StaticallyTyped`만 허용합니다. `AllowListedTypes`와
  `UnsafeLegacyCompatibility`는 거부합니다.
- Issue #112는 focused crate의 `test-support`와 root facade의
  `serialization-test-support`를 추가했습니다. Test helper는 payload boundary,
  malformed input, typed error를 점검하지만 cache, eviction, migration,
  schema-drift 정책은 구현하지 않습니다.
- Issue #113은 영문/한국어 README, root facade Rustdoc, crate README와
  `WIP.md`에서 같은 feature mapping, explicit `postcard` 선택, metadata,
  trust profile, migration caveat, non-goal을 설명하도록 정리합니다.
- Metadata 선검증, malformed input, trailing bytes, unit-like empty encoding,
  exact result-size limit, adapter source redaction, feature-on/off facade를
  집중형 test로 검증했습니다.
- 16 MiB는 최종 `postcard::to_allocvec` 결과 크기만 제한하며 중간 allocation,
  CPU, decoded allocation, nesting depth의 hard bound가 아닙니다.
- Issue #118은 `serialization-benchmark` 실행 crate와 six-fixture Postcard
  canonical source/checksum, baseline, CSV/Markdown/raw report를 추가합니다.
  결과는 짧은 local 실행 기준선이며 성능 우위나 cross-language 호환성을
  주장하지 않습니다.
- 당시 `0.5.0` release에서는 JSON, Protobuf, Avro, Fory production adapter,
  Testcontainers, SQL/SQLx, resilience, cache coordination을 이후
  `0.5.x` 또는 별도 milestone으로 연기했습니다. JSON은 `0.5.1`, Protobuf는
  `0.5.2`에서 후속 구현했습니다.

### `0.5.1` - JSON Serialization

- UTF-8 string helper를 포함한 `serde_json` 기반 bytes-first adapter를
  추가합니다. Issue #110에서 `json` crate feature와 root의
  `serialization-json` feature 뒤에 opt-in으로 구현합니다.
- `serde::Deserialize`를 통해 typed decode를 명시적으로 유지합니다.
- malformed JSON, target type mismatch, UTF-8 boundary, compact output case를
  집중형 test로 다룹니다.
- usage evidence가 정당화할 때까지 JSONB 또는 binary JSON 채택을 연기합니다.
- JSON adapter의 namespace와 cache rollback은 caller가 소유하며, telemetry에는
  raw payload/string이나 schema/type 이름을 기록하지 않습니다.

### `0.5.2` - Protobuf Serialization

- `prost` 0.14.6을 중심으로 typed Protobuf serialization을 구현했습니다.
- `protobuf` feature는 caller가 제공한 `prost::Message` target을 요구하며,
  serialized bytes가 임의의 Rust type을 선택하지 않습니다.
- `protobuf-any`와 root facade의 `serialization-protobuf-any`는 opt-in이며,
  `prost::Name::type_url()` exact match로 `google.protobuf.Any` target을
  고정합니다. Dynamic registry나 URL 기반 dispatch는 구현하지 않습니다.
- Corrupted message, wire-incompatible target, metadata 선검증, result-size
  boundary, error redaction, feature-off graph를 focused test로 검증했습니다.
- Six-fixture compatibility harness와 `0.5.2` CSV/Markdown/raw report를
  추가했습니다. Report command, source commit, fixture/checksum manifest,
  cold/warm setup cost를 기록했지만 성능 우위는 주장하지 않습니다.
- gRPC/tonic transport, Avro/Fory, compression/encryption, automatic fallback,
  dynamic registry는 범위에서 제외합니다.

#### Protobuf cache rollout 계약

1. 새 writer를 `protobuf-v1-*` 또는 `protobuf-any-v1-*` namespace로 전환합니다.
2. 검증된 reader를 같은 namespace로 전환합니다.
3. 의도적인 cache miss를 관찰하고 typed payload를 rebuild합니다.
4. Metadata, type URL, fixture checksum 불일치가 발견되면 정해진 rollback
   trigger를 실행합니다.

Cache owner는 writer/reader owner, namespace, observation command, rollback
trigger, rebuild result를 기록합니다. Writer와 reader가 동시에 rollout되었다고
추론하지 않으며, raw payload bytes는 log에 남기지 않습니다. Namespace 격리,
migration, rollback, eviction, outer size/time/integrity policy는 caller가
소유합니다.

### `0.5.3` - Avro Serialization

- `apache-avro`를 중심으로 schema-first Avro serialization을 추가합니다.
- writer schema와 reader schema를 제공하는 방식을 정의합니다.
- v1-to-v2 및 v2-to-v1 schema evolution fixture를 추가합니다.
- 선택한 Rust Avro backend가 직접 지원하는 경우 Avro codec/compression
  interaction을 다룹니다.
- schema registry 지원은 범위에서 제외합니다.

구현 상태: Issue #117 코드, focused/root test, Rustdoc, benchmark artifact와
README/WIP 문서 parity를 완료했습니다. PR 병합은 완료되었고 cumulative
version 정렬, signed tag, crates.io publish 및 milestone closeout은 이번
release gate에서 검증합니다.

### `0.5.4` - Fory Cross-Language 평가

- Rust, Go, Kotlin, Java, Python payload interoperability를 위해 Apache Fory를
  평가합니다.
- compatibility matrix를 만들고 `0.5.0` binary adapter와 payload
  size/throughput을 비교합니다.
- adapter를 production-ready로 노출하기 전에 trust, compatibility mode,
  schema consistency, upgrade constraint를 문서화합니다.
- benchmark, compatibility, safety evidence가 더 강한 default를 정당화할
  때까지 Fory를 opt-in으로 유지합니다.

### `0.5.5` - Cross-Repo SerDe Benchmark 및 성능 튜닝

- [Issue #120 fixture contract](docs/benchmark/serde-cross-repo-fixtures-v1.jsonl),
  [manifest](docs/benchmark/serde-cross-repo-fixtures-manifest.csv),
  [scenario matrix](docs/benchmark/serde-cross-repo-scenario-matrix.csv)를
  먼저 고정합니다. JSONL은 9개 canonical record, matrix는 15 mapping ×
  (6 ordinary + 4 schema policy) 150행을 사용합니다.
- 실행 순서는 `#120 fixture contract → #121 runner → #122 accepted report/recommendation → #123 evidence-based tuning`입니다.
- #120은 contract-only이며 runner output, result ranking, 기본 serializer
  결정을 만들지 않습니다. 기존 0.5.0 fixture/manifest/raw/report는 immutable로
  유지하고 `serialization-benchmark`는 `publish = false`를 유지합니다.
- 동일한 machine/run condition에서 Rust, Go, Kotlin/JVM benchmark를 실행하고
  repository commit SHA, toolchain/runtime version, benchmark command, raw
  output path, timestamp, run setting을 기록합니다.
- payload size, encode throughput, decode throughput, 가능한 경우 latency,
  allocation/GC note, 관련된 compression interaction을 비교합니다.
- cache-internal, human-readable, schema-first, cross-language use case용
  recommendation matrix를 게시합니다.
- correctness, trust boundary, compatibility, docs를 보존하는 집중적이고
  안전한 performance improvement만 benchmark result로 생성하거나
  실행합니다.
- 단일 benchmark run만으로 global default serializer를 선언하거나 caveat
  없이 서로 다른 scenario를 비교하지 않습니다.

### `0.6.0` - Testcontainers Fixture

- 먼저 PostgreSQL과 Redis용 reusable fixture helper를 추가합니다.
- fixture contract가 안정된 뒤에만 MySQL, NATS, Kafka, local emulator
  fixture를 추가합니다.
- 모든 container-backed behavior를 명시적 feature 뒤에 둡니다.
- success, failure, cancellation path에서 cleanup behavior를 증명합니다.

### `0.7.0` - Relational SQL

- inspectable SQL AST와 dialect renderer로 시작합니다.
- SQL text와 bind value를 분리하여 보존합니다.
- rendering behavior를 test할 수 있게 된 뒤 SQLx execution adapter를
  추가합니다.
- database support를 주장하기 전에 PostgreSQL Testcontainers를 사용합니다.
- lifecycle, relation loading, migration, transaction semantic을 명시적으로
  설계하고 test하기 전에는 ORM support를 주장하지 않습니다.

### `0.8.0` - Resilience

- retry, timeout, circuit breaker, bulkhead, backoff policy를 추가합니다.
- policy는 first-party이며 composable하게 유지하고, 외부 resilience
  framework 전체를 감싸지 않습니다.
- cancellation/deadline test와 observability hook를 추가합니다.
- core policy contract가 안정된 뒤에만 HTTP/service example을 추가합니다.

### `0.9.0` - Leader Election

- leader election을 초기 helper가 아닌 large multi-backend track으로
  취급합니다.
- Redis Testcontainers fixture를 사용할 수 있게 된 뒤에만 Redis leader
  election을 추가합니다.
- relational SQL과 PostgreSQL Testcontainers foundation을 사용할 수 있게 된
  뒤에만 RDB-backed leader election을 추가합니다.
- etcd 및 Kubernetes Lease backend는 milestone 범위에 넣기 전에 별도로
  평가합니다.
- owner token, fencing token, renewal, resign, lookup, shutdown semantic을
  정의합니다.
- support를 주장하기 전에 실제 backend lifecycle test를 추가합니다.

### `0.10.0` - Cache 및 Coordination

- local TTL cache interface와 same-key load collapse를 추가합니다.
- Redis lock과 rate-limit helper는 명시적 feature 뒤에만 추가합니다.
- cross-process cache invalidation을 local cache semantic과 분리합니다.
- Redis-backed behavior를 위한 Testcontainers-backed smoke test를 추가합니다.

### `0.11.0` - Portable Utility

- Rust 네이티브 crate가 강한 building block을 제공하는 경우 ID generation
  helper를 추가합니다.
- 명시적 algorithm과 key selection을 사용하는 JWT helper를 추가합니다.
- dependency와 API 비용이 수용 가능한 경우 measured value, money,
  probabilistic structure를 추가합니다.
- usage evidence가 명확하지 않으면 provider-backed adapter를 연기합니다.

### `0.12.0` - Research 및 Encryption Gate

- Tink/encryption support, Rust crate maturity, key-management boundary를
  평가합니다.
- implementation milestone이 SQL, AWS, text, audit, graph, rule-engine
  track을 사용하기 전에 research를 수집합니다.
- substantial implementation 전에 spec/plan을 만듭니다.

### `0.13.0` - AWS

- 공식 AWS SDK for Rust를 감싸는 thin helper를 우선합니다.
- S3, SQS, DynamoDB 또는 동등한 service용 local emulator example을
  추가합니다.
- credential, retry, region behavior를 명시적으로 유지합니다.

### `0.14.0` - Text

- 먼저 Aho-Corasick search와 blockword masking을 추가합니다.
- tokenizer와 language-detection crate를 채택하기 전에 research합니다.
- large model/runtime dependency는 default feature에서 제외합니다.

### `0.15.0` - Audit 및 Events

- 상태 기록, diff, outbox, event-stream primitive를 추가합니다.
- JaVers에 의존하지 않고 audit workload에서 영감을 얻은 설계를
  유지합니다.
- adapter 전에 ordering, idempotency, serialization contract를 정의합니다.

### `0.16.0` - Graph

- 구현 전에 Rust graph driver maturity를 다시 평가합니다.
- backend 비용이 명확해진 뒤에만 graph abstraction과 graph I/O를
  추가합니다.
- graph example은 좁은 범위와 backend별 특성을 유지합니다.

### `0.17.0` - Rule Engine

- 먼저 rule model, expression language, evaluation safety를 research합니다.
- model이 작고 test 가능하며 backend service에 유용한 경우에만 구현을
  추가합니다.
- dynamic execution과 untrusted input boundary를 명시적으로 유지합니다.

## 보류

- Full ORM 또는 DAO lifecycle.
- Spring Boot 스타일 auto-configuration.
- 기계적인 Kotlin/JVM 또는 Go API parity.
- general helper, logging, test-support, codec/compression/serialization,
  Testcontainers foundation을 검증하기 전의 SQL, SQLx, ORM, repository
  abstraction.
- relational SQL, resilience, Redis/PostgreSQL Testcontainers foundation을
  사용할 수 있게 되기 전의 leader election.
- core foundation이 안정되기 전의 광범위한 AWS, graph, text, audit coverage.
- `0.1.0`에 필요한 최소 범위를 넘어서는 public release automation.

## 결정 기록

- package scope, roadmap, install guidance, development command가 바뀌면
  `README.md`와 `README.ko.md`를 동기화합니다.
- `develop`을 integration branch이자 default branch로 사용합니다.
- `main`을 latest stable release branch로 사용하고 stable release를
  tag하기 전에 `develop`을 `main`으로 promote합니다.
- Cargo package name은 `bluetape-rs-*`를 사용하고 library target에는
  Rust import form `bluetape_rs_*`를 허용합니다.
- public API는 `Result`, `Option`, ownership-aware builder, narrow trait,
  additive feature flag, explicit error enum을 사용하는 Rust 네이티브
  형태로 유지합니다.
- 넓은 utility bag보다 backend service 가치가 명확한 작은 crate를
  우선합니다.
- infrastructure-facing package의 default async runtime으로 `tokio`를
  사용합니다.
- `unsafe`를 피합니다. 필요해지면 safe boundary 주변에 격리하고 invariant를
  문서화하며 test를 추가합니다.
- PostgreSQL, Redis, Kafka, AWS emulator, graph database 또는 기타
  infrastructure support를 주장하기 전에 Testcontainers-backed test를
  사용합니다.
- 초기 milestone은 helper function, logging, test support를 database
  abstraction보다 먼저 두어 단순하고 널리 유용하게 유지합니다.
- `0.1.0`을 작게 유지하도록 codec, compression, serialization,
  Testcontainers, leader election을 별도 milestone으로 나눕니다.
- serialization은 `0.5.x`로 나눕니다. `0.5.0`에서 cache-first binary
  payload support로 시작하고, `0.5.1`에서 JSON, `0.5.2`에서 Protobuf
  validation을 추가했습니다. Avro와 Fory validation은 별도 milestone으로
  남기고, `0.5.5`에서 same-environment cross-repo benchmark와 측정된
  성능 튜닝을 진행합니다.
- repository/database ergonomics를 higher-level runtime policy보다 먼저
  검증해야 하므로 relational SQL을 resilience보다 먼저 구현합니다.
- backend matrix가 더 크므로 relational SQL과 resilience 이후에 leader
  election을 구현합니다. 대상은 Redis, RDB, etcd, Kubernetes Lease 및
  기타 coordination system일 수 있습니다.
- SQL을 시작할 때 inspectable AST + dialect renderer + SQLx adapter로
  취급합니다. lifecycle, relation loading, migration, transaction
  semantic을 명시적으로 설계하고 test하기 전에는 ORM support를 주장하지
  않습니다.

## 근거

- Repository-local feasibility research:
  `docs/research/2026-06-08-backend-library-feasibility.md`
- 소스 위키 기록:
  `../bluetape4k-wiki/research/2026-06-08-bluetape-rs-backend-library-feasibility.md`
