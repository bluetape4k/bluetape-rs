# Issue #115 선행 blocker 수리 리뷰

## DoD 보고

- 대상: `origin/develop` base `e9fee722574e463739e051560de30a69e7b71a44`
- 작업 branch: `fix/issue-115-fory-blockers`
- worktree: `.worktrees/fix-issue-115-fory-blockers`
- 구현 exact head: `3690859243621ece76763d0480c0fd1485d64beb`
- 리뷰 문서 pin commit: 이 문서의 후속 Lore commit에서 고정
- artifact 종류: Rust 구현 수리 리뷰
- 독자: Issue #115 maintainer와 후속 cross-language/IDL 구현자
- 목적: decode ingress에서 증명 가능한 경계만 수리하고, Fory runtime guard와
  IDL provenance를 추가하되 증명되지 않은 capability를 PASS로 승격하지 않는지
  확인한다.
- 범위: `benchmark/fory-evaluation`의 `ResourceBudget`, Fory native/xlang probe,
  CLI 측정 loop, provenance ledger, checked-in FDL 후보와 회귀 테스트
- 범위 밖: PR/merge/release, `foryc` 설치, generated Rust output, 5개 언어
  상호운용, production serializer dependency 추가

## 구현 결과

1. `ResourceBudget::validate_input_bytes`와 probe의 budget-aware decode 경로가
   실제 encoded payload byte를 Fory deserialize 전에 검사한다. exact cap은 통과하고
   plus-one은 `InputBytesExceeded`로 거부한다.
2. Fory 1.7.8 public builder의 `max_graph_memory_bytes`,
   `max_unbacked_container_items`, `max_dyn_depth`를 native/xlang probe에 적용하고
   read-back한다. 이 값들은 runtime guard이지 전체 decoded-byte/reference/record
   telemetry가 아니므로 `BLOCKED_DECODE_BUDGET_UNENFORCED`는 유지한다.
3. checked-in FDL은 Rust canonical fixture의 field/type mapping과 일치하도록
   정렬했다. schema hash, provenance ledger, SHA-256 check를 함께 갱신했고,
   test는 message name뿐 아니라 핵심 field/type token도 검사한다.
4. `fory-compiler==1.7.8`, PyPI wheel hash, source revision, FDL hash와 실행 명령을
   provenance에 기록했다. 현재 환경에는 `foryc`와 `fory_compiler`가 없고 generated
   output hash가 없으므로 IDL 상태는 `DEFERRED_NOT_PROBED`다.

## 6-lens review

| 관점 | 판정 | 근거 | P0 | P1 |
|---|---|---|---:|---:|
| 성능·재현성 | PASS | encoded ingress와 측정 loop의 입력 경계를 분리하고 exact/+1 회귀 테스트를 고정했다. | 0 | 0 |
| 안정성·자원 | PASS | Fory graph/container/depth guard를 구성하고 read-back하며, 관측하지 못한 차원은 PASS로 위장하지 않는다. | 0 | 0 |
| 보안·provenance | PASS | compiler/runtime/FDL provenance와 SHA-256을 고정하고, 외부 compiler 부재를 명시적으로 보류한다. | 0 | 0 |
| 운영·release | PASS | release CLI가 BLOCKED/DEFERRED 상태와 raw/manifest artifact를 생성하며 production graph는 Fory를 끌어오지 않는다. | 0 | 0 |
| 개발자·API | PASS | public probe API는 budget-aware decode와 guard read-back만 노출하고 raw Fory 우회 경계를 추가하지 않는다. | 0 | 0 |
| 사용자·호출자 | PASS | 성공한 typed roundtrip과 미충족 capability를 서로 다른 상태 코드로 기록한다. | 0 | 0 |

독립 `code-reviewer` rerun은 **APPROVE, P0=0, P1=0, P2=1**로 판정했고,
`verifier` rerun은 local evidence에 대해 **PASS, P0=0, P1=0, P2=1**로 판정했다.
두 lane 모두 compiler/generated output 부재를 동일한 deferred proof gap으로
기록했다. 사람 리뷰는 `N/A (single-developer lane)`이며, 이는 native review와
정확한 검증을 대체하지 않는다.

## 외부 근거와 해석 경계

- [Apache Fory Rust configuration](https://fory.apache.org/docs/object-serialization/rust/configuration/)
  에 설명된 graph-memory/container/depth 제한은 적용 가능한 runtime guard다.
- [Apache Fory Rust security](https://fory.apache.org/docs/object-serialization/rust/security/)
  는 request/file size, timeout, concurrency 같은 외부 경계를 wrapper에서 관리해야
  한다고 설명한다. 따라서 이 수리는 raw input cap만 local wrapper에서 강제한다.
- [Compiler getting started](https://fory.apache.org/docs/compiler/getting-started/)와
  [Rust build integration](https://fory.apache.org/docs/compiler/build-integration/)
  은 IDL compiler를 별도 `foryc` 도구로 실행하는 흐름을 제시한다.
- [PyPI fory-compiler 1.7.8](https://pypi.org/project/fory-compiler/1.7.8/)의
  pinned metadata를 provenance에 기록했지만, 설치·실행과 generated output hash는
  이 작업에서 검증하지 않았다.

## 남은 blocker와 후속 조건

| 상태 | 현재 값 | PASS 전환 조건 |
|---|---|---|
| native decode budget | `BLOCKED_DECODE_BUDGET_UNENFORCED` | decoded-byte/reference/record telemetry 또는 동등한 검증 가능한 public contract와 exact/+1 증거 |
| xlang decode budget | `BLOCKED_DECODE_BUDGET_UNENFORCED` | 위와 동일하며 xlang mode에서 별도 검증 |
| Fory IDL | `DEFERRED_NOT_PROBED` | `fory-compiler==1.7.8` 실행, generated Rust output hash, runtime compatibility read-back |
| 5개 언어 matrix | 미실행 | Rust/Go/Kotlin/Java/Python directed pair와 canonical value equality 증거 |

checked-in FDL은 compiler가 없는 상태의 후보 source다. compiler가 설치된 뒤
syntax 또는 generated mapping이 실패하면 schema를 수정하고 이 review를 새 exact
head에서 다시 실행해야 한다.

## 검증 증거

- `cargo fmt --all -- --check` — PASS
- `cargo test -p fory-evaluation --locked --tests` — PASS
- `cargo test --release -p fory-evaluation --locked --tests` — PASS
- `cargo test --workspace --locked` — PASS
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` — PASS
- `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --locked` — PASS
- `cargo metadata --format-version 1 --locked --no-deps` — PASS
- `cargo tree -p bluetape-rs-serialization --no-default-features -e features --locked`에서
  Fory production dependency 없음 — PASS
- `shasum -a 256 --check benchmark/fory-evaluation/provenance/expected-sources.sha256` — PASS
- release CLI smoke 결과: `BLOCKED` native/xlang, `DEFERRED_NOT_PROBED` IDL,
  `BLOCKED` budget — PASS
- `command -v foryc` 없음, `import fory_compiler`는 `ModuleNotFoundError` — 확인
- `git diff --check` — PASS

## Writer DoD

| 항목 | 상태 | 증거 |
|---|---|---|
| SPW-01 audience·purpose·evidence lock | PASS | Issue/branch/base, source paths, official URLs, unresolved claims를 고정했다. |
| SPW-02 review artifact contract | PASS | scope, 6-lens findings, disposition, gaps, verdict, verification과 후속 조건을 포함했다. |
| SPW-03 Korean technical register | PASS | 한국어 설명과 명령·API·상태 토큰을 분리하고 용어 audit 대상 문서로 작성했다. |
| SPW-04 technical traceability | PASS | 구현 변경, provenance 값, CLI 상태와 각 검증 명령을 source path/claim에 연결했다. |
| SPW-05 read-back | PASS | final Markdown read-back, `git diff --check`, Korean terminology audit을 완료한다. |

## Verdict

**APPROVE — 독립 rerun 기준 P0=0, P1=0, P2=1(compiler/generated output
deferred).**

수리 목표는 Issue #115 전체 완료가 아니라 선행 blocker의 증거 경계를 좁히는
것이다. compiler/generated output, 5개 언어 matrix, 전체 decode telemetry가 없는
상태에서는 `BLOCKED`와 `DEFERRED_NOT_PROBED`를 해제하지 않는다.

## DoD Status

- 완료: issue-scoped worktree의 raw encoded-input cap과 Fory guard read-back
- 완료: canonical FDL field/type alignment, schema regression test, pinned provenance
- 완료: Rust focused/workspace quality 및 release CLI 상태 검증
- 완료: 독립 rerun receipt, `P0=0/P1=0`, exact/+1 regression, 전체 품질 게이트
- 완료: Lore 구현 커밋 `3690859243621ece76763d0480c0fd1485d64beb` exact head pin
- 보류: PR/merge/release와 Fory compiler/5개 언어 실행
