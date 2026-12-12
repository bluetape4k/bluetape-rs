# Issue #110 Step 3-R 구현 계획 통합 리뷰

## 리뷰 범위

- 대상: Issue #110의 `serde_json` JSON adapter 구현 계획
- 기준 트리: `origin/develop` / `dadf71b8880939be52890a40f4c52b7e8e6305f3`
- 승인 설계: `docs/superpowers/specs/2026-12-10-json-serialization-adapter-design.md`
- 계획: `docs/superpowers/plans/2026-12-10-json-serialization-adapter-plan.md`
- 검토 범위: 파일/task 순서, TDD와 검증 증거, 승인 설계 추적성, Step 3-P 위험,
  문서·feature 경계, 호출자와 운영 계약
- 검토 방식: 계획·설계·저장소 경로의 문서 정적 검토. Rust 구현 diff와 Cargo
  테스트는 아직 없으며 실행하지 않았다.

## 최종 판정

**PASS — 최신 여섯 관점과 main-session integration에서 P0=0, P1=0.** 첫 검토에서
발견한 호출자 관점 P1과 비차단 개선사항을 계획에 반영한 뒤 같은 관점으로 다시
검토했다. 별도 사용자 계획 승인은 아직 필요하며, 이 리뷰는 이를 대신하지 않는다.

| 관점 | 최초 판정 | 최초 P0/P1/P2/P3 | 수정 후 재검토 | 재검토 P0/P1/P2/P3 | 핵심 확인 |
| --- | --- | --- | --- | --- | --- |
| 성능·테스트 | PASS | 0/0/1/0 | PASS | 0/0/0/0 | UTF-8 선검사 비용과 #118 동일 fixture/provenance 기준을 명시 |
| 안정성·호환성 | PASS | 0/0/1/0 | PASS | 0/0/0/0 | blocking/polling/backpressure/Testcontainers 포함 runtime N/A를 구체화하고 hostile-input 검증 유지 |
| 보안·신뢰 경계 | PASS | 0/0/0/0 | PASS | 0/0/0/0 | feature/trust, 입력 순서, 크기 한계, hostile case, 오류 redaction 추적 |
| 운영·롤아웃 | PASS | 0/0/2/0 | PASS | 0/0/0/0 | pure adapter의 readiness/runbook/rollout N/A와 telemetry 허용·금지 필드 기록 |
| 개발자/API | PASS | 0/0/2/0 | PASS | 0/0/0/0 | target 고정 `compile_fail` doctest와 `--doc` 실행 경로, 설계 상태 metadata 확인 |
| 사용자·호출자 | REQUEST CHANGES | 0/1/1/0 | PASS | 0/0/0/0 | 반환 JSON의 민감정보·제어 문자 경고, redaction/escaping과 자동 log 금지 추가 |

## 최초 검토 발견사항과 처분

1. **호출자 P1:** 성공 결과 문자열은 민감정보나 terminal control character를 담을
   수 있다. Task 6 Rustdoc과 Task 7 양언어 crate README에 log/terminal 출력 전
   caller redaction 또는 escaping을 요구하고, library 자동 logging은 하지 않는다고
   계획했다.
2. **호출자 P2:** 설계 문서의 상태가 이전 Step 2-R 대기 상태로 남아 있었다. 설계
   header를 `Step 2-R PASS 및 사용자 승인`으로 정정하고 계획·리뷰에서 교차 확인했다.
3. **개발자/API P2:** `JsonSerializer<T>`가 다른 target으로 decode되지 않는 계약의
   compile-time 증거가 부족했다. Task 6에 `compile_fail` doctest와 실제 doctest
   명령을 추가했다.
4. **운영 P2:** health/readiness, rollout, runbook 제외 근거와 telemetry 필드 제한이
   부족했다. pure synchronous adapter의 구체 N/A와 low-cardinality allowlist 및
   payload/type label 금지를 Task 7과 Step 3-P에 연결했다.
5. **안정성 P2:** runtime N/A가 넓게 표현되어 있었다. blocking calls,
   polling/backpressure, external IO, Testcontainers, resource shutdown 등을 열거하고
   hostile-input·recursion·redaction 검증은 계속 요구한다.
6. **성능 P2:** invalid UTF-8의 payload-free 오류를 위한 선검사 비용이 눈에 띄지
   않았다. 이 비용을 의도된 계약으로 적고 최적화는 #118 동일 fixture와 provenance가
   있을 때만 판단하도록 제한했다.

## main-session integration 및 Step 3-P

- 계획의 8개 순서형 task가 feature-off/feature-on probes, direct/root API, errors,
  size boundary, Rustdoc, README locale parity, WIP/CHANGELOG/readiness, 전체 검증을
  승인 설계 요구와 연결한다.
- Step 3-P 위험표의 각 행에 조기 신호, 완화/검증, 구현 task, 복구 또는 재검토
  지점을 연결했다. 대상은 default feature 누출, metadata/type 우회, 오류 유출,
  namespace 재사용, size와 allocation 혼동, UTF-8 선검사 비용, telemetry 누출,
  benchmark provenance, runtime 운영 오인, CI 등록 누락이다.
- cache eviction, source rebuild, alert, migration/rollback의 실제 실행은 caller
  경계다. 이 adapter에 storage lifecycle이나 자동 fallback을 추가하는 계획은 없다.
- #118 benchmark 수치와 harness 변경을 포함하지 않는다. 비교가 별도 승인될 때만
  canonical fixture와 provenance를 사용한다.
- main-session integration: **PASS — P0=0, P1=0.** 계획 요구 추적표와 Task 1–8,
  파일 맵, 위험표, 사용자 승인 경계 사이에서 필수 요구 누락이나 상충을 찾지 못했다.

## SPW 및 검증 경계

- SPW-01: PASS — issue, 승인 설계, 기준 트리, 독자와 범위를 고정했다.
- SPW-02: PASS — dependency 순서, exact paths, TDD, 검증, 문서, rollback과 DoD가
  task에 연결된다.
- SPW-03: PASS — 한국어 자연스러움 및 용어 감사를 최종 계획·리뷰 문서에 실행해
  findings=0을 확인했다.
- SPW-04: PASS — API, feature, 명령, 파일 경로와 N/A 주장을 설계 및 현재 tree에
  대조했다.
- SPW-05: PASS — 계획과 본 리뷰를 끝까지 다시 읽어 표, 코드 fence, 판정, 승인 상태를
  확인했다.
- 구현·테스트·CI: 실행하지 않음. 이번 게이트는 계획 문서 검토이며 코드 변경이 없다.

재검토의 API·호출자 lane은 native 결과를 확인한 뒤 workflow receipt에
2026-12-10 15:20:39Z 및 15:21:16Z에 terminal 처리했다. 이는 해당 lane의 command
deadline 15:14:22Z 및 15:15:20Z 이후다. native 결과의 실제 생성 시각은 현재
증거에서 복구할 수 없으므로 기한 내 완료라고 주장하지 않는다. 최종 PASS 판정과
empty write-scope 결과는 각각의 native 응답과 workflow receipt에 기록했다.

## DoD Status

- 상태: `PASS — Step 3-R 및 Step 3-P 계획 검토`
- 완료: 여섯 관점의 최신 판정, main-session integration, Step 3-P 위험-to-task
  연결, SPW-01~05, P0=0/P1=0
- 대기: 별도 사용자 계획 승인, 이후 계획 commit과 Step 4 구현
- 변경 범위: 계획·설계 상태·리뷰 문서만; Rust source, Cargo manifest, tests는 미변경
- 미실행: Cargo tests, clippy, Rustdoc, CI
