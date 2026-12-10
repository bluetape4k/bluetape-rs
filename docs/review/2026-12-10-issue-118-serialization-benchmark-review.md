# Issue #118 직렬화 benchmark harness 7-Tier review

검토일: 2026-12-10  
대상 milestone: `0.5.0`  
대상 이슈: [#118](https://github.com/bluetape4k/bluetape-rs/issues/118)  
이슈 상태 확인: `OPEN`, assignee `debop`, milestone `0.5.0`  
검토 worktree: `.worktrees/chore/serialization-benchmark-118`  
검토 branch: `chore/serialization-benchmark-118`  
base: `origin/develop` (`22550cfc59d3ea84d34e356c0d341385888f4447`)  
검토 대상 exact HEAD: `bad99fe3a2ae805815bfa7c0ede31ad874705ffe`  
구현 source commit: `4f5da95def67f2e499a43aeedd3076d79c01ce44`  
작업 유형: Type E maintenance, Issue #118 범위의 실행 전용 benchmark harness와 보고서 artifact

## 최종 판정

**Inline 7-Tier verdict: PASS — P0=0, P1=0, P2=0, P3=0.**

Inline verdict: PASS; P0=0, P1=0.

이 report의 최종 exact-head binding은 workflow receipt의 `reviewed_head`와
`inline-report` SHA-256 digest로 보존한다. 즉 report가 tracked blob으로 존재하는
현재 branch HEAD를 coordinator가 다시 읽고, 그 Git object와 report digest를 같은
resolution event에 묶은 뒤에만 Step 6-R을 완료한다. `bad99fe...`는 report commit
이전의 implementation/lesson review 대상이며, report-only commit 이후의 최종 HEAD는
receipt binding이 authoritative source가 된다.

이 판정은 현재 exact HEAD의 코드·fixture·artifact·문서를 다시 읽은 leader inline review와
독립 verifier의 검증 결과를 합친 것이다. 독립 `code-reviewer` 최종 attestation은
동일 모델·동일 handle 재시도, liveness probe, interrupt 이후에도 결과를 회수하지 못해
**unavailable**로 기록한다. 독립 검토가 완료되었다고 주장하지 않는다.

## 범위와 요구사항 추적

Issue #118의 요구사항을 다음 계약으로 추적했다.

| 요구사항 | 구현/근거 | 판정 |
|---|---|---|
| Postcard adapter의 `0.5.0` 기준선 | `benchmark/serialization-benchmark` crate와 `PostcardSerializer` 사용 | PASS |
| 고정 fixture와 cross-format 확장 계약 | `docs/benchmark/serialization-fixtures.tsv`, manifest CSV, 공통 `CSV_HEADER` | PASS |
| encode/decode와 크기·시간 지표 | `BenchmarkRow`, 6 fixture × 2 direction, `ns_op`, `throughput_mib_s` | PASS |
| raw/CSV/Markdown 재현성 artifact | `docs/benchmark/raw/serialization-0.5.0-rust.txt`, CSV, Markdown | PASS |
| 실행 provenance | source commit, rustc, cargo, platform, CPU, timestamp, command | PASS |
| 내부 cache 우선 범위 보존 | production serializer feature/default 및 전역 선택 변경 없음, `publish = false` | PASS |

## 검토 provenance와 독립 lane 처리

### 독립 검토 이력

- 초기 독립 code review는 이전 exact head `a82f0a9`에서 `P1=2`, `P2=1`의 REQUEST CHANGES를 반환했다.
- 지적된 P1은 canonical fixture manifest에 재사용 가능한 source/checksum이 없었던 점과 provenance command 실패를 `unavailable`로 숨긴 점이었다.
- 지적된 P2는 command path를 quoting하지 않은 점이었다.
- 이후 canonical TSV/source/checksum, strict pre-write metadata collection, CPU model, shell-safe command quoting을 추가하고 artifact를 재생성했다.
- 이전 verifier의 CPU provenance와 commit trailer 지적도 수리했다. 수리된 implementation source는 `4f5da95...`이다.
- 동일 모델·동일 `serialization_118_code_review` handle로 `review-code-final`을 재시도했다. startup ack 이후 결과가 회수되지 않았고 liveness probe와 interrupt를 거친 뒤 독립 lane은 unavailable로 처리한다.
- 독립 verifier는 exact head `319b24117b0a925c666bfd570e07e1cc4e6e32eb`에서 PASS를 반환했다. 이후 `bad99fe...`의 `docs/lessons/...`는 문서-only delta이며 코드·fixture·generated artifact를 변경하지 않았다.

### 적용한 fallback

독립 code review 결과를 위조하지 않기 위해 다음 증거만 사용했다.

1. 과거 독립 REQUEST CHANGES의 모든 P1/P2 수리 내용을 source와 현재 diff에서 확인했다.
2. 독립 verifier의 exact-head 검증 결과를 read-back했다.
3. 현재 `origin/develop...bad99fe` diff를 7개 tier로 다시 읽고 P0/P1/P2/P3를 분류했다.
4. fresh format/diff/doc/fixture/artifact 검사를 다시 실행했다.

## 7-Tier 결과

| Tier | 확인 내용 | 근거 | 결과 |
|---|---|---|---|
| 1. 요구사항·traceability | Issue 범위, 6 fixture, 2 direction, 세 artifact, provenance를 추적 | `benchmark/serialization-benchmark/src/lib.rs:17-89`, `docs/benchmark/serialization-fixtures-manifest.csv:1-7` | PASS |
| 2. API·architecture·boundary | 실행 전용 crate, 명시적 `Options`, `Result` 기반 `run`, production API와 분리 | `benchmark/serialization-benchmark/Cargo.toml:1-14`, `lib.rs:36-89` | PASS |
| 3. correctness·fixture·metrics | canonical TSV 파싱, manifest checksum, Postcard round-trip, encode/decode metric 계산 | `lib.rs:92-99`, `234-369`, `640-717`; TSV `1-7` | PASS |
| 4. compatibility·dependency·toolchain | workspace member만 추가, dependency는 기존 workspace serialization crate와 serde feature, publish 차단 | root `Cargo.toml:14-25`, benchmark `Cargo.toml:1-14` | PASS |
| 5. lifecycle·security·data disclosure | metadata를 artifact write 전에 strict 수집, command non-zero/empty/start 실패를 error로 보존, shell quoting 적용 | `lib.rs:74-89`, `214-231`, `479-518` | PASS |
| 6. tests·CI·operations | fixture/manifest/schema/quoting/provenance error 테스트, workspace test·clippy·doc 및 temp path smoke | `lib.rs:640-759`, 검증 명령 표 | PASS |
| 7. docs·history·maintainability | EN/KR README, WIP/release readiness, generated artifact, provenance lesson, Lore trailers | `README.md`, `README.ko.md`, `WIP.md`, `docs/lessons/2026-12-10-serialization-benchmark-provenance.md` | PASS |

### Tier 1 — 요구사항과 범위

`run`은 고정된 canonical fixture source에서 행을 만들고 CSV, raw, Markdown을 함께
기록한다. fixture manifest는 여섯 행을 명시하며 각 행이 source 경로와 FNV-1a64
checksum을 가진다. 후속 JSON/Protobuf/Avro/Fory adapter를 예고하지만 측정하지 않은
형식을 `n/a`로 가장하지 않는다. 따라서 Issue #118의 cross-format report 확장점은
고정하되, 아직 구현하지 않은 adapter의 성능 주장을 만들지 않는다.

### Tier 2 — API와 경계

benchmark crate는 `publish = false`이고 root workspace의 실행 전용 member다. public
계약은 `Options`와 `run`으로 작고 명시적이며, 내부 fixture DTO는 harness 경계 안에
머문다. production serializer의 default feature, global cache 선택, public adapter
계약을 바꾸지 않는다.

### Tier 3 — 정확성·fixture·metric

canonical TSV가 fixture ID 순서·kind·size·iteration·payload를 단일 source로 제공한다.
`fixture_specs`가 헤더와 field 수를 확인하고, 각 typed payload는 Postcard
serialize/deserialize round-trip을 preflight한다. manifest 테스트는 source path와
checksum을 행마다 확인한다. 결과는 6 fixture × encode/decode = 12 rows이며
`encoded_bytes`, `total_ns`, `ns_op`, `throughput_mib_s`의 계산식이 코드와 CSV에서
일치한다.

### Tier 4 — 호환성·의존성·toolchain

새 dependency를 추가하지 않고 기존 workspace dependency와 serde derive/postcard
feature만 사용한다. Rust 2024/workspace lockfile과 `--locked` 검증을 통과했다.
이 harness는 local short-window baseline이므로 운영 환경 순위, 다른 ecosystem과의
우열, global serializer default의 근거로 확장하지 않는다.

### Tier 5 — lifecycle·security·disclosure

`RunMetadata::collect`가 `git`, `rustc`, `cargo`, CPU metadata를 먼저 수집한다.
프로venance command가 시작되지 않거나 non-zero/empty/non-UTF-8 결과를 반환하면
artifact를 쓰기 전에 실패한다. command 재현 문자열은 path/argument를 shell-safe하게
quote한다. raw artifact에는 source commit과 실행 조건을 남기며 secret이나 credential을
수집하지 않는다.

### Tier 6 — tests·CI·operations

fixture contract, canonical manifest checksum, all-fixture round-trip, CSV schema,
default path, shell quoting, missing command failure을 테스트한다. 실제 검증은 아래
명령 목록과 verifier read-back으로 보강했다. Docker/Testcontainers가 필요한 production
통합 범위는 이 local benchmark 범위에 포함하지 않는다.

### Tier 7 — 문서·history·maintainability

README EN/KR, root WIP, release readiness, benchmark report/raw/CSV, fixture grammar,
그리고 provenance lesson을 서로 연결했다. `docs/lessons/2026-12-10-serialization-benchmark-provenance.md`
는 CG-09 lesson artifact로 기록되었고, GNO canonical indexing은 CG-18에서 별도로
처리할 pending 항목이다. 모든 pushed commit은 Lore trailer를 사용한다.

## Findings와 disposition

| 심각도 | 최종 finding | disposition |
|---|---|---|
| P0 | 없음 | 해당 없음 |
| P1 | 없음 | 초기 P1 두 건을 canonical source/checksum과 strict provenance preflight로 수리 |
| P2 | 없음 | 초기 command quoting, CPU model, commit trailer 지적을 수리 |
| P3 | 없음 | Rustdoc과 reader-facing 문서를 한국어 기준으로 정리 |

구현 source 이후 변경된 lesson commit `bad99fe...`는 review 결과나 production
behavior를 바꾸지 않는 문서-only delta다. 따라서 새 P0/P1은 발견되지 않았다.

## 검증 명령과 결과

| 명령/검사 | 결과 |
|---|---|
| `cargo fmt --all --check` | PASS |
| `git diff --check` | PASS |
| `cargo metadata --no-deps --format-version 1` 및 package version/publish assertion | PASS (`0.5.0`, `publish=[]`) |
| `cargo test -p serialization-benchmark --locked` | PASS (7 tests) |
| `cargo test -p bluetape-rs-serialization --all-features --locked` | PASS |
| `cargo test --workspace --all-features --locked` | PASS |
| `cargo clippy -p serialization-benchmark --all-targets --all-features --locked -- -D warnings` | PASS |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS |
| `RUSTDOCFLAGS='-D warnings' cargo doc -p serialization-benchmark --all-features --no-deps --locked` | PASS |
| `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps --locked` | PASS |
| Korean terminology audit for reader-facing docs | PASS (8 files, findings=0) |
| PATH-isolated provenance smoke | PASS: command start failure, no partial CSV |
| path-with-spaces smoke | PASS: quoted command and three non-empty artifacts |
| artifact contract assertion | PASS: TSV 6, manifest checksum 6/6, CSV 12, raw/report parity |
| `git merge-base --is-ancestor origin/develop HEAD` | PASS |

독립 verifier의 exact `319b241...` read-back도 다음을 PASS로 확인했다: Issue live
state, source revision `4f5da95...` ancestor 관계, canonical TSV/manifest, 12-row CSV,
raw/report parity, CPU `Apple M4 Pro`, platform `macos-aarch64`, rustc/cargo/source/
timestamp/command provenance, fresh fmt/diff/test/clippy/doc, temp path와 quoting smoke.

## 유지보수·범위 caveat

- 이번 변경은 production crate의 serialization behavior나 default selection을 바꾸지 않는다.
- benchmark crate는 `publish = false`이며 local/release-readiness evidence 용도다.
- Postcard 한 adapter만 측정했으며 다른 format의 순위나 호환성 결론을 내리지 않는다.
- fixture, machine, toolchain, command가 달라지면 기존 artifact를 덮어쓰지 않고 별도 raw/report를 보존해야 한다.
- CG-09 lesson은 이 문서와 `docs/lessons/2026-12-10-serialization-benchmark-provenance.md`에 기록했다. GNO 갱신은 CG-18에서 수행한다.

## Step 6-R / DoD 상태

| 항목 | 상태 | 증거 |
|---|---|---|
| native/inline 7-Tier review | PASS | 이 문서의 Tier 1–7 표와 현재 diff read-back |
| 독립 code-reviewer 최종 attestation | UNAVAILABLE | 동일 모델·동일 handle 재시도 후 liveness fallback 기록 |
| 독립 verifier | PASS | exact `319b241...` verifier 결과와 현재 doc-only delta read-back |
| P0/P1 | `0 / 0` | Findings 표 |
| workflow receipt | 진행 중 | final review artifact 반영 후 required checks를 기록할 예정 |
| PR / Step 7-R | PENDING | PR 생성 후 exact head에서 수행 |
| merge | PENDING | fresh merge approval 전에는 수행하지 않음 |

이 문서는 Step 6-R의 inline fallback evidence이며 PR 생성 전 검토 산출물이다.
