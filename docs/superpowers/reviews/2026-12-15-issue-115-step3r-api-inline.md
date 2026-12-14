# Issue #115 Step 3-R API·계약 관점 inline fallback review

- 기준 exact HEAD: workflow receipt의 `reviewed_head`가 최종 checkout에 결속함
- 대상: `docs/superpowers/plans/2026-12-14-fory-cross-language-evaluation-plan.md`
- provenance: native API reviewer를 사용할 수 없어 수행한 `inline fallback review`

## 검토 범위와 근거

- 파일·책임 지도는 Rust runner, checked-in IDL/registry/vector source, provenance,
  research, bilingual reader docs의 경계를 분리한다(계획 43–56행).
- public Rustdoc은 evaluation-only 범위, trusted/untrusted input, `BLOCKED`,
  errors와 budget을 가르치도록 고정되어 있고, Result/error boundary와 API
  compatibility probe 실패를 조용히 완화하지 않는다(계획 131–145, 156–198행).
- IDL subset, schema revision, writer/reader hash, expected outcome과 다섯 언어
  runner의 lockfile/no-network contract가 typed evidence와 연결된다(계획 209–268행).
- `evidence-v1` rows/sources schema는 canonical command, status, expected/observed
  result, digest, source pointer를 양방향 exact-equal로 검증하고 source command도
  typed result에 포함한다(계획 740–795행). unknown field, duplicate key, malformed
  pointer와 cross-row mutation은 명시적으로 거부된다.
- Task 7은 benchmark README, root README, WIP, research note에 설치 전제·명령·
  artifact 해석·BLOCKED/FAIL·cleanup·비목표를 요구한다(계획 971–983행).

## 판정

public API/스키마 경계, compatibility fallback, evidence pointer와 reader-facing
문서 계약이 계획에 명시되어 있다. 구현 시 실제 Fory API signature와 generated
output을 compile probe로 확인해야 하며, 그 증거 없이는 PASS를 보고할 수 없다. 이번
계획 리뷰에서 P0/P1 API 결함은 찾지 못했다.

Inline verdict: PASS; P0=0, P1=0.
