# Issue #116 Step 3-P 위험 예측

검토일: 2026-12-13  
계획 기준 head: `d33ebb7c3fa5390cc6abc9ad509427c19f29b595`  
설계 기준 head: `d01ce5d9add4352a3a71d510e6f9510b48894199`  
Step 3-R 통합 receipt: `20261213T115416Z-f28b1ba0`

## 적용 여부

Step 3-P는 이번 Type-A 변경에 적용한다. 기존 cache-first serialization 계약에
새 optional dependency와 public API를 추가하고, Protobuf parser 앞의 입력
경계, `google.protobuf.Any` type URL, six-fixture benchmark와 rollout namespace를
함께 다루므로 다음 위험 신호와 rollback/rerun 지점을 Step 4 구현에 연결한다.
이 문서는 계획의 기술 결정을 바꾸지 않고 Task 8의 위험 matrix를 구현 task별
실행 evidence로 확장한다.

## 위험 예측 및 구현 연결

| ID | 구현 task | 위험 신호 | 예방·완화 | 중단/rollback | rerun evidence |
|---|---|---|---|---|---|
| R-01 | Task 1 | no-feature graph에 `prost`/`prost-types`가 나타나거나 root default가 변함 | optional edge, additive facade, feature-off compile probe를 먼저 실행 | dependency/feature commit을 중단하고 Task 1만 되돌림 | metadata/tree 3종, locked check, unavailable-import probe |
| R-02 | Task 2-3 | 기존 Serde/Postcard/JSON contract 또는 no-Serde Protobuf fixture가 compile되지 않음 | 공통 trait를 유지하고 adapter-specific method와 typed metadata/error만 추가 | API 구현을 되돌리고 기존 contract suite를 먼저 복구 | core/root focused tests, existing workspace tests, Rustdoc |
| R-03 | Task 3/5 | oversized input이 parser까지 도달하거나 error에 payload/URL/source가 노출됨 | metadata-first validation, 16 MiB pre-parser cap, static redaction, default recursion limit 유지 | adapter task를 되돌리고 malformed/size/redaction tests를 재실행 | negative tests, Display/Debug/source inspection, feature-off graph |
| R-04 | Task 4-5/7 | Any wrong URL 또는 caller namespace 변경이 known target으로 decode됨 | `Name` bound와 exact `T::type_url()` 비교, dynamic registry/fallback 금지, namespace runbook | Any implementation/docs task를 되돌리고 mismatch test부터 복구 | Any success/mismatch/other-target tests, Rustdoc and rollout read-back |
| R-05 | Task 6 | 0.5.0 파일 diff, fixture checksum 불일치, cold/warm provenance 누락 또는 과도한 nondeterminism | 0.5.2 별도 경로, checked-in six-fixture mapping, metadata 비용 포함, bounded target dirs | benchmark 산출물을 덮어쓰지 말고 해당 artifact commit을 되돌림 | baseline diff, cold/warm matrix, CSV/Markdown/raw SHA-256 |
| R-06 | Task 7 | root/crate locale feature 이름·Rustdoc·WIP/CHANGELOG가 서로 다름 | 파일 단위 parity table, Korean terminology audit, diff check, reader-facing caveat 유지 | 문서 task만 되돌리고 parity/audit를 처음부터 실행 | Rustdoc, five README/docs paths, audit-korean-terms, diff check |
| R-07 | Task 1/3/5 | locked `prost` 0.14.6 signature 또는 lockfile drift가 계획 snippet과 다름 | implementation 직전에 registry/source와 lockfile을 재확인하고 derive는 caller/fixture surface에 한정 | Cargo/dependency task를 중단하고 version/source evidence를 갱신 | cargo metadata/tree, focused compile, exact `Message`/`Name`/`Any` signature |

## 공통 중단 규칙

- P0/P1은 다음 task로 진행하지 않고 해당 위험의 rollback 지점으로 돌아가
  원시 실패 출력과 수정 이유를 기록한다. retry-green만으로 이전 실패를 지우지
  않는다.
- 0.5.0 benchmark baseline과 fixture manifest는 어떤 rerun에서도 덮어쓰지
  않는다. 새 결과는 `serialization-0.5.2-*` 경로에만 생성한다.
- parser, Any, feature graph, public docs 중 하나라도 승인된 plan/spec의
  API·보안·namespace 의미를 바꾸면 구현을 멈추고 plan repair 및 영향 범위의
  Step 3-R 재검토를 수행한다.
- PR, merge, publish, tag, release dispatch는 이 위험 예측 범위에 없으며
  별도 authority gate 없이는 실행하지 않는다.

## 적용하지 않는 위험과 근거

실제 DB/Testcontainers, network service, async cancellation, streaming EOF,
multi-thread lifecycle은 이번 변경이 기존 crate의 synchronous pure serializer와
checked-in benchmark fixture만 추가하므로 N/A다. 근거는 계획 Task 8의 source/
module graph와 그에 대응하는 focused/workspace/doc 명령이며, 구현 중 async,
container, network dependency가 유입되면 이 N/A를 즉시 철회하고 새 위험을
추가한다.

## Step 3-P DoD

- [x] high-complexity/cache/security/performance trigger를 적용했다.
- [x] Task 1-7에 위험 신호, 예방, 중단/rollback, rerun evidence를 연결했다.
- [x] P0/P1 중단 규칙과 plan repair/3-R 재검토 경계를 명시했다.
- [x] baseline 보존과 외부 side effect 경계를 명시했다.
- [x] implementation 전 fresh locked dependency/source 확인을 남겼다.

## SPW self-check

| SPW gate | 결과 | evidence |
|---|---|---|
| SPW-01 문제·사용자·범위 | PASS | Issue #116, 승인 plan/spec head, Type-A Step 3-P 범위 |
| SPW-02 기준선·source ledger | PASS | Task 8 risk matrix, 0.5.0 baseline, feature/Any/benchmark anchors |
| SPW-03 선택지·trade-off·거부안 | PASS | additive feature, static target, exact Any, separate artifact rollback decisions |
| SPW-04 API·보안·호환성·실패 | PASS | R-02/R-03/R-04/R-07 signals and redaction/feature/namespace controls |
| SPW-05 테스트·benchmark·DoD | PASS | each risk has rerun command/evidence, baseline checksum, docs audit and DoD |

## Step 3-P verdict

**PASS — implementation may begin under the approved plan.**

이 예측은 구현 완료나 테스트 통과를 주장하지 않는다. Step 4는 위 위험 ID를
각 TDD task의 evidence와 rollback decision에 계속 연결해야 한다.
