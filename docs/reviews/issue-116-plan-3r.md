# Issue #116 구현 계획 Step 3-R 통합 리뷰

검토일: 2026-12-13  
검토 대상 계획: `docs/superpowers/plans/2026-12-13-protobuf-serialization-adapter-plan.md`  
계획 기준 head: `d33ebb7c3fa5390cc6abc9ad509427c19f29b595`  
설계 기준 head: `d01ce5d9add4352a3a71d510e6f9510b48894199`  
검토용 inline report head: `76d0284d2648f349fb1111bc91c8c253086d20dc`

## 범위와 provenance

이 리뷰는 Issue #116, milestone `0.5.2`의 승인된 Type-A 구현 계획에 대한
Step 3-R이다. Task 1-8의 dependency/feature graph, RED/GREEN 테스트 경계,
typed Protobuf 및 opt-in Any API, six-fixture benchmark, Rustdoc/README/WIP/
CHANGELOG, rollout/rollback, 전체 검증 순서를 계획 원문과 Step 2-R 설계에
대조했다. 구현 코드나 benchmark를 실행 완료로 간주하지 않는다.

네이티브 `code-mode-host`는 다음 오류로 여섯 독립 lane 모두에서 사용할 수
없었다.

`/opt/homebrew/Caskroom/codex/0.177.3/bin/codex-code-mode-host: host executable was not found`

첫 receipt `20261213T111234Z-afb78b09`는 native 실패를 bounded recovery 전에
terminalize한 lifecycle 오류를 `run-cancel`로 보존했다. corrected receipt
`20261213T113706Z-14970518`에서는 각 dispatched review lane에
`stall_suspected → probe_sent → agent_interrupted → lane_failed`를 기록한 뒤,
정확한 Git head의 tracked inline report로 `lane-resolve`했다. 따라서 아래
결과는 독립 reviewer attestation이 아니라 workflow가 허용한 main-session
inline fallback이다.

## 통합 verdict

**PASS — P0=0, P1=0, P2=0, P3=0**

계획은 승인된 설계의 API/보안/호환성 결정을 Task 1-8과 검증 명령으로
추적한다. `prost`/`prost-types` optional isolation, 기존 Serde trait 보존,
metadata-first typed decode, pre-parser 16 MiB cap, Any exact type URL과
payload-free error, six-fixture 동일 조건 benchmark, 0.5.0 baseline 보존,
writer→reader→miss/rebuild→rollback runbook이 모두 구현 전 증거 항목으로
고정되어 있다. 현재 계획 단계에서 P0/P1 차단 결함은 확인되지 않았다.

실제 `cargo`/clippy/doc/benchmark 결과, locked `prost` source signature,
generated fixture compile과 0.5.2 artifact checksum은 구현 이후의 별도
검증 게이트로 남는다. 이 계획 리뷰 PASS는 구현 완료나 publish 승인을 뜻하지
않는다.

## 관점별 결과

| 관점 | native lane | fallback report | 판정 |
|---|---|---|---|
| Performance | `review-performance` failed after bounded recovery | `docs/reviews/issue-116-plan-3r-performance-inline.md` | P0=0, P1=0 |
| Stability | `review-stability` failed after bounded recovery | `docs/reviews/issue-116-plan-3r-stability-inline.md` | P0=0, P1=0 |
| Security | `review-security` failed after bounded recovery | `docs/reviews/issue-116-plan-3r-security-inline.md` | P0=0, P1=0 |
| Ops | `review-ops` failed after bounded recovery | `docs/reviews/issue-116-plan-3r-ops-inline.md` | P0=0, P1=0 |
| Developer/API | `review-api` failed after bounded recovery | `docs/reviews/issue-116-plan-3r-api-inline.md` | P0=0, P1=0 |
| User/Caller | `review-user` failed after bounded recovery | `docs/reviews/issue-116-plan-3r-user-inline.md` | P0=0, P1=0 |

각 fallback report는 계획과 설계의 파일/행 근거, 확인한 경계, 구현 후 남은
검증을 분리하고 다음 문구를 포함한다.

`Inline verdict: PASS; P0=0, P1=0.`

## 추적성 확인

| 계획 경계 | 통합 확인 |
|---|---|
| Task 1 dependency/feature graph | focused `protobuf`/`protobuf-any`, root facade, no-feature tree와 unavailable-import probe가 순서대로 고정됨 |
| Task 2-5 TDD/API | no-Serde fixture, metadata-first error tests, Any `Name`/URL mismatch, feature-off isolation과 GREEN commands가 분리됨 |
| Task 6 benchmark | six canonical fixtures, metadata 포함 비교, Any diagnostic 제외, cold/warm build와 0.5.2 CSV/Markdown/raw checksum이 고정됨 |
| Task 7 public contract | root/crate locale README, Rustdoc, WIP rollout, Korean CHANGELOG, parity/audit 명령이 파일 단위로 연결됨 |
| Task 8 handoff | focused/workspace/all-features test, clippy, doc, benchmark provenance와 P0/P1 handoff가 후속 evidence로 명시됨 |

## 정규화된 findings

현재 계획에서 별도로 남길 P0/P1/P2/P3 finding은 없다. 다음은 finding이
아니라 구현 단계에서 반드시 read-back해야 하는 검증 경계다.

- `prost` 0.14.6의 locked `Message`/`Name`/`Any` 실제 signature와 feature edge를
  구현 전에 확인한다.
- malformed/truncated/oversized/wrong metadata 및 Any mismatch의
  payload-free `SerializationError`를 실제 Display/Debug/source까지 검증한다.
- 16 MiB는 parser 전 byte cap일 뿐 decoded allocation/CPU/depth hard bound가
  아니라는 Rustdoc과 caller-owned outer budget을 유지한다.
- six-fixture field/tag/presence/value와 FNV/source checksum, cold/warm
  provenance, 0.5.0 baseline diff와 artifact SHA-256을 실행 후 read-back한다.
- writer 전환 → 검증된 reader 전환 → 의도적 miss/rebuild → checksum/metadata/
  type URL 불일치 rollback trigger의 순서를 `WIP.md`와 report에 보존한다.

## SPW self-check

| SPW gate | 상태 | evidence |
|---|---|---|
| SPW-01 문제·사용자·범위 | 완료 | 승인된 Issue #116 plan/spec와 milestone `0.5.2` 범위 |
| SPW-02 기준선·source ledger | 완료 | plan §1-3, Step 2-R 설계 source ledger, baseline 보존 규칙 |
| SPW-03 선택지·trade-off·거부안 | 완료 | `prost` 채택, registry/gRPC/대체 runtime 제외와 API boundary |
| SPW-04 API·보안·호환성·실패 | 완료 | 여섯 관점 fallback report와 metadata/Any/rollback traceability |
| SPW-05 테스트·benchmark·DoD | 완료 | Task 2-8 명령, six-fixture matrix, artifact/checksum/read-back, P0/P1 gate |

## Receipt evidence

- corrected receipt run: `20261213T113706Z-14970518`
- main-integration lane 시작 전 마지막 receipt checksum:
  `1d7c39156cdf5609d6b3886d2b1bcadb516e76ccecf7ec0bd568b2d75763db7d`
- 여섯 native 실패는 원본 `lane_failed` 상태를 보존하고, bounded recovery
  sequence와 exact-head inline report bytes로 각각 `lane-resolve`되었다.
- 이 통합 report는 main-integration lane의 changed path이며, 이후
  `lane-complete`, `integrated-3r` check, component evidence, main verification
  및 completion receipt에서 최종 checksum을 추가로 기록한다.

## Closeout receipt reread

closeout receipt `20261213T115416Z-f28b1ba0`의 scoped main-integration lane은
이 report와 여섯 inline report를 다시 읽었다. 이전 corrected receipt
`20261213T113706Z-14970518`의 여섯 `lane-resolve` 결과와 native-host 실패
provenance는 변경하지 않았고, 이번 closeout에서도 신규 P0/P1 finding은 없다.
이 문단의 변경은 report owner scope 안에서 수행한 최종 closeout read-back이다.

## 다음 gate

Step 3-R은 이 통합 report와 receipt completion evidence가 닫힌 뒤 PASS 상태로
종료된다. 그 다음은 사용자 승인된 계획에 따른 TDD 구현이며, 구현 전에는
이 review의 PASS를 PR/CI/merge/publish 승인으로 확장하지 않는다.
