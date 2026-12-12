# 이슈 #111 binary adapter 구현 계획 Step 3-R 검토

날짜: 2026-12-05
범위: 이슈 #111, 마일스톤 `0.5.0`, Rust 내부 cache용 `postcard` adapter
계획: `docs/superpowers/plans/2026-12-05-binary-serialization-adapter-plan.md`
사양: `docs/superpowers/specs/2026-12-05-binary-serialization-adapter-design.md`
검토 HEAD: `53a2583`

## 검토 방식

승인된 설계와 구현 계획을 기준으로 성능/런타임 안정성, 안정성/실패 경로,
보안/신뢰 경계, 운영자/Ops, 개발자/API, 사용자/호출자 여섯 개의 독립적인
읽기 전용 관점 레인을 수행하고 주 세션에서 결과를 통합했다. 레인은 계획을
수정하거나 고비용 Cargo 명령을 실행하지 않았다. 최종 문서 수정은 주 세션이
각 finding을 적용한 뒤 `git diff --check`, 용어 감사, 미완성 표식 및 shell
reserved-name 검사를 다시 실행하는 방식으로 수렴했다.

구현 코드는 아직 작성하지 않았다. 따라서 이 artifact의 PASS는 계획의 실행
가능성과 검증 경계를 뜻하며, adapter 동작 또는 CI green을 뜻하지 않는다.

## 초기 발견과 적용한 수정

| 우선순위 | 영역 | 초기 finding | 적용한 수정 |
|---|---|---|---|
| P1 | 계획 artifact | Markdown hard-break trailing whitespace가 plan commit의 `git diff --check`를 깨뜨림 | trailing whitespace 제거 후 commit diff 재검증 |
| P1 | feature-off | feature-gated `postcard.rs` 안에 feature-off 테스트를 넣어 실행되지 않음 | 별도 `feature_off.rs`와 zsh 호환 negative compile probe 추가 |
| P1 | root facade | 직접 crate test가 root facade 경로를 증명하지 못함 | root `tests/serialization_postcard.rs`, root Rustdoc, exact commands 추가 |
| P1 | CI 사실관계 | CI/nightly docs job도 `--all-features`라고 기술함 | check/test/clippy/coverage와 docs job의 실제 flags를 구분 |
| P1 | fixture 정확성 | `u32`의 `[0x01]`을 truncated로 지정함 | `[0x80]` truncated, `[0x80; 10]` bad varint로 고정 |
| P2 | 보안/진단 | custom Serde sentinel만으로 redacted source 삭제를 증명할 수 없음 | `AdapterFailure` kind/source assertion을 기존 contract test와 연결 |
| P2 | feature graph | Cargo.lock과 root default-off dependency 부재의 증거가 불충분함 | Cargo.lock 파일 추적, `cargo tree --no-default-features` 부재 검사 추가 |
| P2 | size boundary | exact encoded size assertion이 구현자 판단에 남음 | encoded length를 custom max로 고정하고 metadata equality assertion 추가 |
| P2 | 호출자 문서 | mismatch action이 일반적인 “action”으로만 기술됨 | Rustdoc/README에 payload-free cache miss, caller-owned evict/rebuild/alert를 명시 |
| P2 | API 실행성 | compile-fail Rustdoc과 파일 ownership이 모호함 | exact snippet과 모든 test 파일 ownership을 계획에 고정 |

## 최종 레인 판정

| 레인 | P0 | P1 | P2 | P3 | 판정 |
|---|---:|---:|---:|---:|---|
| 성능/런타임 안정성 | 0 | 0 | 0 | 0 | PASS |
| 안정성/실패 경로 | 0 | 0 | 0 | 0 | PASS |
| 보안/신뢰 경계 | 0 | 0 | 0 | 0 | PASS |
| 운영자/Ops | 0 | 0 | 0 | 0 | PASS |
| 개발자/API | 0 | 0 | 0 | 0 | PASS |
| 사용자/호출자 | 0 | 0 | 0 | 0 | PASS |
| 주 세션 통합 | 0 | 0 | 0 | 0 | PASS |

최종 통합 결과는 `P0=0 P1=0`이며, 적용 가능한 P2/P3도 남기지 않았다.
성능·안정성·보안 레인의 마지막 독립 보고 뒤에 추가된 변경은 문서 계획과
검증 명령에 한정되었고, 주 세션이 각 변경을 해당 risk signal과 대조해
재확인했다. 독립 레인의 원래 finding과 수정 근거는 위 표에 보존했다.

## 계획 완전성 확인

- spec의 후보 선택, `postcard ~1.1.3`, `alloc` opt-in, root default 보존,
  direct/root feature 경로가 작업 1과 작업 3에 연결됐다.
- `PostcardSerializer<T>`의 constructor bound, config validation,
  `to_allocvec`/`metadata_for_size`/`SerializedPayload::new` encode 순서,
  metadata-first `take_from_bytes` decode 순서가 작업 2–3에 연결됐다.
- struct/enum/bytes round-trip, exact size, malformed/truncated/bad
  varint/UTF-8/enum/option, empty unit-like 값, trailing bytes, version,
  metadata mismatch, trust profile, redaction, incompatible target type가
  구체적인 test name과 fixture로 고정됐다.
- README 양 언어, root facade Rustdoc, crate Rustdoc, WIP/roadmap parity가
  작업 4에 연결됐다. Rustdoc과 한국어 reader-facing prose의 범위도 명시됐다.
- `cargo fmt --all --check`, workspace test, clippy, all-feature docs,
  doctest, feature-off/on matrix, feature graph, coverage, nightly/CI flag
  확인, `git diff --check`가 작업 5에 연결됐다.
- `postcard-v1`, mixed-version namespace isolation, rollback/no fallback/no
  auto migration, payload-free cache miss action, #118 benchmark evidence
  보류가 작업 4–6에 연결됐다.
- Testcontainers, Spring, Exposed, coroutine cancellation은 이 동기식
  in-process adapter에 적용되지 않는 `N/A` 검토 항목으로 명시됐다.

## 문서 품질 검증

다음 검증을 계획 artifact와 review artifact에 실행했다.

```bash
node /Users/debop/.codex/skills/bluetape-writer/scripts/audit-korean-terms.mjs \
  docs/superpowers/plans/2026-12-05-binary-serialization-adapter-plan.md \
  docs/superpowers/reviews/2026-12-05-issue-111-binary-adapter-plan-review.md
git diff --check HEAD^ HEAD
git diff --check
```

용어 감사는 두 파일에서 findings `0`으로 통과해야 하며, plan commit의
whitespace check와 working tree diff check도 통과해야 한다. 미완성 표식
토큰과 zsh reserved variable pattern 검사는 findings `0`이다.

SPW-01부터 SPW-05까지 다음처럼 적용했다.

- **SPW-01:** 대상은 Rust maintainer와 adapter 구현자이며, 승인된 설계를
  실행 가능한 red-green 계획으로 바꾸었다.
- **SPW-02:** dependency, API, 오류, 테스트, 문서, CI, rollback, #118
  evidence, workflow gate를 계획과 추적성 표에 포함했다.
- **SPW-03:** 한국어 계획/review prose와 Rustdoc/README 언어 경계를 기록하고
  API/feature/command/URL/identifier는 원문을 보존했다.
- **SPW-04:** 후보/로컬 계약과 계획 검증 주장을 승인 사양, 현재 저장소,
  workflow 파일 및 독립 review finding에 연결했다.
- **SPW-05:** 최종 HEAD `53a2583`, feature 이름, test fixture, commands,
  receipt handoff, 별도 `plan-approval` gate를 다시 읽어 충돌이 없음을
  확인했다.

## 남은 gate와 제한

- workflow receipt에는 이 review artifact commit 후 `plan-review`
  `check-result`를 추가해야 한다. 최신 receipt checksum을 `--expected-head`로
  사용하고, exact Git HEAD와 `P0=0 P1=0` evidence를 기록한다.
- 사용자의 계획 승인은 설계 승인과 별도다. `plan-review` 기록만으로
  `plan-approval` 또는 구현 권한을 추론하지 않는다.
- #118의 shared fixture/benchmark evidence가 없으면 throughput/compactness
  우위와 issue close/readiness를 주장하지 않는다.
- production adapter, Cargo.lock 실제 갱신, Rust test/Clippy/doc 결과는
  계획 승인 후 구현 단계에서 새 HEAD 기준으로 검증한다.

## 최종 판정

Step 3-R 계획 검토는 `PASS`, `P0=0`, `P1=0`이다. 계획 artifact와 review
artifact를 commit하고 workflow `plan-review` receipt를 기록한 뒤, 사용자
계획 승인 전까지 구현을 보류한다.
