# Apache Fory cross-language 평가 설계

날짜: 2026-12-14 KST  
상태: 승인된 evaluation-first 설계, Step 2-R 통합 fallback review PASS (P0=0, P1=0)  
범위: Issue #115, milestone `0.5.4`, `bluetape4k/bluetape-rs`

## 결정 요약

이번 issue는 production Fory adapter를 추가하지 않고, Apache Fory를
`bluetape-rs`의 다음 serialization 후보로 평가한다. `fory 1.7.8`은
evaluation 전용 harness에만 고정하고, `bluetape-rs-serialization`과 root
facade의 production dependency 및 feature graph는 변경하지 않는다.

평가 대상은 다음 세 경로다.

1. **native Rust mode** — Rust 내부 cache payload 후보. Rust 전용 데이터
   모델과 reference tracking을 허용하지만 cross-language 계약으로 해석하지
   않는다.
2. **xlang object mode** — 동일한 logical type identity, 명시적 field mapping,
   `compatible` 설정과 등록 allowlist를 사용하는 다언어 payload 후보.
3. **Fory IDL subset** — 하나의 Fory IDL에서 Rust·Go·Kotlin·Java·Python
   모델을 생성하는 schema-first 후보. compiler와 generated output의
   재현성이 확인되지 않으면 성공으로 간주하지 않고 정확한 blocker로
   기록한다.

현재 결정은 evaluation-only다. 다섯 언어의 required matrix, schema-evolution
검증, malformed/trust 경계, benchmark provenance가 모두 충족되고 기존
cache-first `0.5.0` 계약보다 명확한 제품 가치가 확인될 때만 후속 issue에서
opt-in adapter를 제안한다. 하나라도 충족하지 못하면 Fory production
adapter를 명시적으로 defer한다.

## 문제와 목표

Issue #115는 Apache Fory의 maturity, version, feature flag, MSRV, maintenance
risk를 확인하고 native Rust cache, xlang, schema IDL subset 중 적합한 mode를
선택하도록 요구한다. Rust 내부 cache를 위한 기존 `0.5.0` Postcard adapter와
다언어 payload 후보를 같은 기준으로 비교하지 않으면, 작은 local benchmark를
production compatibility나 안전성 근거로 오해할 수 있다.

이번 설계의 목표는 다음과 같다.

- `fory 1.7.8`의 Rust API와 workspace Rust `1.85` 경계가 재현되는지 확인한다.
- 기존 six-fixture source와 `0.5.0` Postcard baseline을 보존한다.
- native Rust, xlang object, IDL subset을 동일한 logical fixture와 provenance
  계약으로 비교한다.
- Rust·Go·Kotlin·Java·Python의 producer/consumer 방향별 compatibility를
  독립 행으로 기록한다.
- schema evolution, reference identity, malformed/truncated input, payload
  size, trust profile을 benchmark 순위와 분리해 판정한다.
- 결과와 blocker를 재현 가능한 문서·raw artifact로 남기고 production 채택과
  후속 작업의 조건을 명시한다.

## 현재 근거

### Issue와 repository

- GitHub Issue #115: `Apache Fory cross-language serialization adapter 평가`
- milestone: `0.5.4`
- 기준 branch: `origin/develop` at
  `c6347ccbfd34556aea8ad71225c635484dbbfd6c`
- 기존 contract crate: `crates/serialization`
- 기존 benchmark harness:
  `benchmark/serialization-benchmark`
- canonical fixture source:
  `docs/benchmark/serialization-fixtures.tsv`
- fixture manifest:
  `docs/benchmark/serialization-fixtures-manifest.csv`
- 기존 Postcard baseline:
  `docs/benchmark/serialization-0.5.0-rust.csv`

canonical fixture는 `small_nested_dto`, `collection_list`,
`unicode_text_heavy`, `numeric_heavy`, `optional_null_like`,
`medium_cache_payload` 여섯 행을 가진다. `medium_cache_payload`의
`postcard-v1` namespace는 cache-internal baseline의 일부이며, Fory가 그
namespace나 rollback 정책을 암묵적으로 소유하지 않는다.

### Fory 외부 근거

현재 crates.io에서 `fory 1.7.8`을 확인했다. package metadata는 Rust
`1.70`을 요구하고 default feature가 없으며, public facade가
`Fory::builder().xlang(true)`, `register_by_name`, `serialize`, `deserialize`
경계를 제공한다. Apache Fory 문서는 xlang mode를 cross-language payload에,
native mode를 Rust-only payload에 사용하고 compatible mode로 schema evolution을
검증하도록 설명한다.

- [Apache Fory Rust setup](https://fory.apache.org/docs/start/rust/)
- [Apache Fory xlang guide](https://fory.apache.org/docs/1.0/guide/xlang/)
- [Apache Fory Rust crate](https://docs.rs/fory/1.7.8/fory/)
- [Apache Fory Rust README](https://github.com/apache/fory/blob/main/rust/README.md)

로컬 검증에서 `cargo`, `rustc`, Go, Java/Javac, Python/Pip, Kotlin/Gradle
실행 파일을 확인했다. 실행 파일이 있다는 사실은 package download, compiler
version, language runtime compatibility를 증명하지 않으므로 각 matrix row의
provenance에 실제 version과 command를 기록한다.

## 후보 비교와 선택

| 후보 | 장점 | 위험·검증 부담 | 이번 결정 |
| --- | --- | --- | --- |
| production optional Fory adapter 즉시 추가 | Rust API와 facade가 빠르게 생김 | 다언어 wire compatibility, trust boundary, schema evolution이 검증되기 전에 public contract가 고정됨 | **제외** |
| evaluation-only harness와 문서 | production API를 고정하지 않고 실제 payload와 blocker를 보존할 수 있음 | 다섯 언어 runner와 provenance를 별도로 유지해야 함 | **채택** |
| 문서만 작성하고 payload 실행은 생략 | 가장 작은 diff | compatibility와 benchmark 근거가 없어 Issue #115 완료 조건을 충족하지 못함 | **제외** |

평가 harness는 production crate와 분리된 `benchmark/fory-evaluation` workspace
member로 둔다. `publish = false`를 고정하고 `fory = "1.7.8"`을 이 package에만
둔다. 이 package는 기존 `bluetape-rs-serialization`의 metadata/config contract를
읽을 수 있지만 Fory feature를 production crate에 요구하지 않는다. 기존
`benchmark/serialization-benchmark`의 0.5.x cross-format 결과와 fixture source는
수정하지 않고, Fory 결과는 별도 output 경로에 기록한다.

## 범위와 비목표

### 포함

- benchmark-only Rust Fory native/xlang runner
- 동일 six-fixture를 사용하는 Fory size/encode/decode/setup 측정
- Rust·Go·Kotlin·Java·Python의 xlang producer/consumer matrix
- Fory IDL subset의 compiler/version/generated-code 재현성 확인
- compatible mode schema evolution과 reference tracking fixture
- malformed, truncated, wrong type identity, oversized payload 거부 경계
- trust profile, registration allowlist, namespace, rollout/rollback 조건
- 한국어 평가 report, CSV/raw provenance, `WIP.md`/README 범위 update

### 비목표

- `crates/serialization` 또는 root facade의 `fory` feature/API 추가
- Fory를 default serializer, cache policy, global registry로 노출
- dynamic type loading, trait-object payload, implicit fallback
- Fory gRPC, Row Format, schema registry, Kafka/Confluent framing
- Fory IDL compiler를 production `build.rs`에 연결
- `0.5.5` cross-repository benchmark를 이번 issue에서 선행 구현
- benchmark 결과만으로 global default나 production safety를 주장

## 평가 아키텍처

```text
canonical six-fixture TSV
        |
        +--> Rust Fory runner (native mode)
        |
        +--> Rust Fory runner (xlang + compatible + register_by_name)
        |
        +--> Fory IDL subset / generated language fixtures
                 |-- Rust
                 |-- Go
                 |-- Kotlin
                 |-- Java
                 `-- Python
        |
        +--> CSV/raw provenance
        `--> Korean decision report
```

### 평가 package

`benchmark/fory-evaluation`은 다음 책임만 가진다.

- `fory` version과 language fixture revision을 출력한다.
- canonical TSV를 읽고 Fory runner에 전달할 typed fixture를 만든다.
- native와 xlang을 별도 format/adapter row로 측정한다.
- encode/decode round-trip이 실패하면 benchmark artifact를 쓰지 않고 종료한다.
- output에 repository commit, Rust/toolchain, platform, CPU model, fixture
  manifest checksum, command, timestamp, mode, compatibility 설정을 남긴다.

다섯 언어 runner는 payload bytes와 fixture metadata를 파일로 교환한다.
runner는 다른 언어의 내부 type을 로드하지 않고, 같은 logical type name과
field mapping을 명시한다. 언어별 build cache와 generated output은 bounded
temporary directory에 두며 repository에 binary artifact를 커밋하지 않는다.

### Mode 계약

#### Native Rust

- `Fory::builder().xlang(false)`를 사용한다.
- Rust-only cache 후보로만 분류한다.
- reference identity와 circular reference fixture를 허용하지만 xlang matrix
  결과에 포함하지 않는다.
- cache namespace, eviction, rollback은 caller-owned contract로 유지한다.

#### Xlang object

- `Fory::builder().xlang(true)`와 명시적 `compatible` 설정을 기록한다.
- 모든 root type은 `register_by_name`으로 동일 logical type identity를 사용한다.
- registration allowlist 밖의 type, dynamic registry, trait-object root는
  평가하지 않는다.
- xlang payload는 Rust cache payload와 별도 namespace로 기록한다.

#### Fory IDL subset

- `benchmark/fory-evaluation/schema/fory-fixtures.fdl` 하나의 checked-in IDL
  source와 고정 compiler version을 기준으로 한다.
- generated model의 source path와 hash를 기록한다.
- compiler version을 재현할 수 없거나 다섯 언어 출력이 동일 contract를
  만족하지 않으면 IDL mode는 `blocked`로 기록한다.
- generated output을 production crate에 복사하거나 `build.rs` 의존성으로
  연결하지 않는다.

## Compatibility matrix

native Rust mode는 Rust-only cache 후보이므로 각 fixture의 Rust round-trip,
reference/circular fixture, malformed/trust 경계만 기록한다. cross-language
matrix는 xlang object mode와 Fory IDL subset에 적용하며, 각 mode마다 언어별
same-language round-trip 5행과 cross-language directed pair 20행을 기록한다.
cross-language pair는 다음을 포함한다.

- Rust ↔ Go
- Rust ↔ Kotlin
- Rust ↔ Java
- Rust ↔ Python
- Go ↔ Kotlin
- Go ↔ Java
- Go ↔ Python
- Kotlin ↔ Java
- Kotlin ↔ Python
- Java ↔ Python

각 방향은 최소 다음 six-fixture 행을 가진다. 하나의 pair라도 payload bytes,
logical type identity, field value, Unicode, optional/null-like, numeric boundary,
medium cache record count가 불일치하면 해당 pair는 FAIL 또는 BLOCKED이며,
다른 pair의 성공으로 대체하지 않는다.

| 검증 축 | 필수 증거 |
| --- | --- |
| wire compatibility | producer bytes를 consumer가 읽고 canonical value를 복원 |
| type identity | 등록 이름/IDL full name과 version을 read-back |
| schema evolution | field 추가·제거, default, reorder 또는 정확한 unsupported blocker |
| numeric/text boundary | signed/unsigned, Unicode, empty/null-like 값의 equality |
| reference behavior | shared/circular reference를 mode별 지원 여부와 함께 기록 |
| malformed input | truncated, random byte, wrong mode/type name의 조기 거부 |

## Benchmark 계약

Fory 결과는 기존 CSV schema를 확장하되 format/adapter/mode를 분리한다.

```text
ecosystem,format,adapter,mode,fixture_id,fixture_kind,fixture_size,direction,
encoded_bytes,iterations,total_ns,ns_op,throughput_mib_s,setup_ns,
allocation_note,timing_provenance
```

필수 측정값은 다음과 같다.

- encoded payload bytes: metadata envelope를 포함한 bytes와 raw Fory bytes를
  별도 기록한다.
- encode/decode `ns_op`와 `throughput_mib_s`: 동일 iteration과 warm-up 정책을
  사용한다.
- setup cost: Fory builder, registration, schema/IDL loading, generated model
  construction을 steady-state loop와 분리한다.
- allocation note: allocator profiler를 사용하지 않으면 미계측이라고 명시한다.
- provenance: source commit, toolchain/runtime, package versions, fixture
  manifest checksum, command, platform, CPU, timestamp.

`docs/benchmark/serialization-0.5.0-rust.csv`의 Postcard baseline은 그대로
보존한다. 서로 다른 machine/run condition의 수치는 comparable ranking으로
병합하지 않고, 같은 환경에서 fresh rerun한 행만 상대 비교한다.

예상 산출물 경로는 다음과 같다.

- `docs/benchmark/fory-0.5.4-rust.csv`
- `docs/benchmark/fory-0.5.4-rust.md`
- `docs/benchmark/raw/fory-0.5.4-rust.txt`
- `docs/benchmark/fory-0.5.4-cross-language.csv`
- `docs/benchmark/raw/fory-0.5.4-cross-language.txt`
- `docs/research/2026-12-14-fory-cross-language-evaluation.md`

## Trust와 운영 경계

Fory 평가 결과는 trusted/internal과 untrusted/external input을 분리한다.

| 경계 | 평가 규칙 | 채택 조건 |
| --- | --- | --- |
| payload size | 기존 `SerializationConfig`의 16 MiB boundary를 benchmark wrapper에서 먼저 확인 | parser 이전 cap과 decoded allocation의 차이를 문서화 |
| type registration | explicit allowlist와 stable logical name만 허용 | dynamic registry·arbitrary class loading 없음 |
| schema evolution | compatible mode와 IDL revision을 고정 | writer/reader 변경 방향별 fixture가 PASS |
| reference tracking | native/xlang별 shared/circular fixture를 분리 | amplification·cycle 비용과 지원 범위를 문서화 |
| malformed input | truncation, random bytes, wrong identity, oversized input을 별도 실행 | raw payload를 error/log에 남기지 않는 redaction |
| cache rollout | namespace, writer/readers, cache miss rebuild, rollback trigger를 caller 계약으로 유지 | automatic fallback·silent migration 없음 |

이번 issue에서 `PASS`는 parser가 panic하지 않았다는 뜻만으로 충분하지 않다.
입력 경계, type identity, schema mode, resource budget, error redaction을 모두
관측해야 production 후보로 남길 수 있다.

## Failure modes와 대응

1. **Version 또는 MSRV drift**: `fory` package, language runtime, compiler
   version이 locked command와 다르면 해당 run을 중단하고 version ledger와
   blocker를 기록한다. production dependency는 추가하지 않는다.
2. **Directed pair wire mismatch**: 한 방향이라도 decode 또는 canonical value
   검증이 실패하면 pair를 FAIL로 남긴다. 성공한 다른 방향이나 같은 언어
   round-trip으로 대체하지 않는다.
3. **IDL compiler 재현성 부족**: compiler version 또는 generated output hash를
   재현할 수 없으면 IDL mode는 BLOCKED다. 수동 생성 파일을 성공 근거로
   승격하지 않는다.
4. **Schema evolution 불일치**: compatible mode에서 default/add/remove/reorder
   규칙이 언어별로 다르면 production 채택을 중지하고 실제 reader/writer
   결과와 unsupported 범위를 report에 남긴다.
5. **Resource amplification 또는 unsafe error path**: malformed payload가
   size/depth/reference budget을 우회하거나 raw payload를 error에 노출하면
   P1로 분류하고 adoption decision을 중지한다.
6. **Benchmark confounding**: cold/warm build, setup cost, payload envelope,
   CPU 또는 runtime 조건이 다르면 수치를 ranking하지 않고 run을 재실행한다.

## Compatibility와 migration

이번 변경은 production public API와 published crate metadata를 바꾸지 않는다.
기존 `postcard-v1` cache namespace, `SerializedPayload`, metadata policy,
error contract, `0.5.0` baseline은 그대로 유지한다.

후속 adapter issue가 승인될 경우에만 다음 migration 조건을 새 설계에서
재검토한다.

- Fory payload는 `postcard-v1`과 다른 explicit namespace를 사용한다.
- writer/reader version, logical type name, compatible 설정, IDL revision은
  cache key 또는 envelope metadata에 caller-owned 방식으로 포함한다.
- 기존 cache는 automatic fallback으로 읽지 않고, miss/rebuild/rollback 정책을
  호출자가 명시한다.
- 기존 adapter와 Fory를 같은 default feature로 묶지 않는다.

## Acceptance criteria

### Evidence

- `fory 1.7.8` package, Rust MSRV, feature graph와 external source link가
  source ledger에 있다.
- native Rust, xlang object, IDL subset의 선택·보류·제외 이유가 표로 고정된다.
- six-fixture Rust benchmark와 `0.5.0` Postcard baseline의 차이가 size,
  encode/decode, setup cost로 분리된다.
- xlang object와 IDL subset의 다섯 언어 matrix 모든 required row가 PASS, FAIL,
  또는 정확한 BLOCKED와 재현 command를 가진다. native Rust mode는 Rust-only
  evidence와 reference/trust 결과를 가진다.
- compatibility, schema evolution, reference, malformed, size/trust 결과가
  benchmark ranking과 별도 표로 존재한다.
- raw output과 report가 commit/toolchain/version/fixture checksum/timestamp를
  보존한다.

### Scope

- production crate와 root facade의 Fory dependency/feature/API 변경이 없다.
- `benchmark/fory-evaluation`은 `publish = false`이며 production default graph에
  연결되지 않는다.
- Fory gRPC, Row Format, schema registry, dynamic registry, automatic fallback,
  `0.5.5` cross-repo benchmark는 diff와 report에 포함되지 않는다.
- implementation이 아니라 evaluation 결과로 결론을 낸다. adoption은 별도
  issue와 새 설계 승인이 필요하다.

### Rust와 문서 품질

- benchmark/evaluation code에는 Rust 2024 workspace와 Rust-native ownership,
  typed error, panic-free malformed-input 경계를 적용한다.
- `cargo fmt --all --check`, focused evaluation test, workspace test,
  all-features/clippy/rustdoc, `git diff --check`를 계획된 범위에서 실행한다.
- 한국어 report, README/WIP 변경, CSV/raw artifact의 locale·terminology·source
  parity를 검증한다.

## Stop conditions

- Fory version, language runtime, IDL compiler version을 재현할 수 없으면 해당
  mode를 BLOCKED로 기록하고 production adapter 구현으로 진행하지 않는다.
- required directed pair, schema-evolution row, malformed/trust row에 P0/P1이
  하나라도 있으면 adoption decision을 중지한다.
- benchmark provenance가 없거나 0.5.0 baseline과 실행 조건이 다르면 숫자
  비교를 완료로 보고하지 않는다.
- production `Cargo.toml`, root feature graph, published crate metadata가
  의도와 다르게 변경되면 즉시 rollback하고 design/plan review를 다시 연다.

## Traceability

| Issue #115 요구 | 설계 절 | 검증 산출물 |
| --- | --- | --- |
| maturity/version/feature/MSRV/maintenance | 현재 근거, 후보 비교 | source ledger, locked metadata |
| native Rust cache/xlang/IDL subset | mode 계약, 후보 비교 | mode별 runner와 decision table |
| 5개 언어 compatibility | compatibility matrix | directed pair CSV/raw/report |
| 0.5.0 binary와 size/throughput 비교 | benchmark 계약 | Fory CSV와 Postcard baseline |
| error/config/reference/schema evolution | trust와 운영 경계 | negative/evolution/reference matrix |
| 선택 또는 defer | 결정 요약, stop conditions | 최종 Korean evaluation report와 후속 issue 결정 |

## Writer와 설계 DoD

- SPW-01: 한국어 설계 문서의 독자, Issue #115 목적, local path, external URL,
  exact version과 unknown/blocker 경계를 고정한다.
- SPW-02: 문제, 대안, 선택, 범위, data flow, failure mode, compatibility,
  acceptance, stop condition을 모두 포함한다.
- SPW-03: Korean technical register와 exact API/command/version token을
  보존하고 naturalness checklist를 실행한다.
- SPW-04: issue body, local fixture/benchmark source, Fory official docs와
  모든 결정·수치를 대조한다.
- SPW-05: 최종 Markdown을 read-back하고 review artifact에 결과를 기록한다.

이 설계가 Step 2-R에서 P0=0, P1=0으로 수렴한 뒤 implementation plan에서
정확한 파일·command·rollback 순서를 고정한다.
