# Issue #115 Apache Fory 평가 설계 Step 2-R 통합 리뷰

날짜: 2026-12-14 KST  
대상: `docs/superpowers/specs/2026-12-14-fory-cross-language-evaluation-design.md`  
기준 범위: `origin/develop` `c6347ccbfd34556aea8ad71225c635484dbbfd6c`에서 작성된 설계  
결정: evaluation-first, production Fory adapter 보류  

## 리뷰 실행과 fallback 경계

Step 2-R의 여섯 독립 렌즈(performance, stability, security, operator/Ops,
developer/API, user/caller)를 네이티브 read-only lane으로 예약·시작·startup
ack까지 수행했다. 네이티브 lane은 bounded probe와 interrupt/replacement
recovery 뒤에도 결과를 반환하지 않았다. receipt에는 각 lane의
`stall_suspected → probe_sent → agent_interrupted` 및 replacement lineage를
기록했다.

따라서 아래 판정은 독립 reviewer의 PASS가 아니라, workflow가 허용한
main-session inline fallback 판정이다. native 결과가 도착했다고 추정하지
않으며, 원래 review evidence와 fallback 경계를 함께 보존한다.

## 통합 리뷰 표

| 렌즈 | 확인한 근거 | 필수 수정 | 판정 |
| --- | --- | --- | --- |
| performance | 여섯 canonical fixture, native/xlang 분리, setup과 steady-state 분리, encoded bytes와 `ns_op`/`throughput_mib_s`, warm-up/iteration provenance, cross-machine ranking 금지 | 구현 계획에서 warm-up·iteration·CPU/runtime capture command를 고정하고 baseline과 같은 환경의 rerun만 비교 | P0=0, P1=0; 계획 단계로 한정된 P2 관찰 |
| stability | native를 Rust-only로 제한, xlang/IDL directed matrix를 분리, schema evolution·reference·malformed·truncated·wrong identity와 정확한 FAIL/BLOCKED 규칙, partial pair 대체 금지 | IDL compiler와 language runner가 재현되지 않으면 mode를 BLOCKED로 남기는 실행 증거를 계획에 포함 | P0=0, P1=0; 설계 경계 PASS |
| security | production dependency/feature graph 제외, `publish = false`, `register_by_name` allowlist, 16 MiB wrapper cap, oversized/random/truncated/wrong identity 경계, raw payload redaction, silent fallback 금지 | parser 전 cap과 decoded allocation budget의 실제 검증·negative test를 구현 계획에 고정 | P0=0, P1=0; 설계 경계 PASS |
| operator/Ops | version ledger/provenance, bounded temporary directory, raw artifact 경로, commit/toolchain/platform/CPU/timestamp 기록, rollback·namespace·caller ownership, production release 비목표 | Fory/IDL compiler/package/runtime의 실제 version command와 cleanup/retention을 계획에서 명시 | P0=0, P1=0; 운영 실행 세부는 계획 단계 |
| developer/API | `benchmark/fory-evaluation`으로 production crate와 분리, Rust 2024/MSRV, typed fixture와 mode adapter 경계, generated output의 production 연결 금지, 기존 serialization metadata/config contract 재사용 | 정확한 Cargo member/Cargo.toml/runner/error artifact 파일과 compile/test 명령을 계획에서 고정 | P0=0, P1=0; 구현 파일 목록은 계획 단계 |
| user/caller | Issue #115 traceability, 후보 비교와 defer 조건, 다섯 언어 directed matrix, compatibility/evolution/trust와 benchmark ranking 분리, Korean report와 raw provenance, 명시적 stop conditions | 최종 report가 PASS/FAIL/BLOCKED, blocker, 재현 command를 newcomer가 구분하도록 계획의 report template에 반영 | P0=0, P1=0; 문서 계약 PASS |

## Main-session integration 판정

- 후보 비교는 production adapter 즉시 추가, evaluation-only harness, 문서-only
  세 가지를 포함하고 evaluation-only를 선택했다.
- native Rust mode를 cross-language 근거로 잘못 해석하는 혼동을 제거했다.
- xlang object와 IDL subset의 directed matrix를 분리하고, 각 pair의 실패가
  다른 pair 성공으로 대체되지 않도록 고정했다.
- benchmark 순위, compatibility, schema evolution, malformed/trust, rollout
  safety를 별도 판정 축으로 유지했다.
- Fory compiler/version·language runtime·generated output 재현성이 없을 때
  BLOCKED로 기록하고 production adoption으로 진행하지 않는 stop condition을
  확인했다.
- 현재 설계는 production API, published crate metadata, default serializer,
  Protobuf/Avro replacement, global registry를 변경하지 않는다.

## Writer gate (SPW)

| ID | 확인 결과 |
| --- | --- |
| SPW-01 | PASS — 독자, Issue #115 목적, local path, official URL, `fory 1.7.8`, MSRV와 unknown/BLOCKED 경계를 확인했다. |
| SPW-02 | PASS — 문제, 제약, 대안, 선택, 범위, architecture/data flow, failure mode, compatibility, acceptance, stop condition을 확인했다. |
| SPW-03 | PASS — 한국어 기술 문체와 exact API/command/version token을 유지했으며 `audit-korean-terms.mjs` 결과가 empty findings였다. |
| SPW-04 | PASS — issue body, local fixture/benchmark source, Cargo metadata, Apache Fory official source를 대조했다. |
| SPW-05 | PASS — spec과 이 review artifact를 `git diff --check` 및 commit 후 read-back으로 확인한다. |

## 최종 verdict

`P0=0, P1=0`이다. P2 관찰은 implementation plan의 exact command/file
mapping으로 흡수하며, 설계의 선택·경계·stop condition을 바꾸는 수정은 없다.
Step 3 plan은 이 review artifact를 commit하고 사용자가 written spec을 검토한
뒤에만 시작한다.

Inline verdict: PASS; P0=0, P1=0.
