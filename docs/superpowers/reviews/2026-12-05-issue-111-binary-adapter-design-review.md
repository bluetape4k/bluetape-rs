# 이슈 #111 binary serialization adapter 설계 7-Tier 검토

날짜: 2026-12-05
게이트: Step 2-R 설계 검토
사양: `docs/superpowers/specs/2026-12-05-binary-serialization-adapter-design.md`
이슈: [#111 첫 binary serialization adapter 선택 및 추가](https://github.com/bluetape4k/bluetape-rs/issues/111)
마일스톤: `0.5.0`
워크트리: `.worktrees/feat-serialization-adapter-111`
브랜치: `feat/serialization-adapter-111`
검토 HEAD: `108c072` (`설계 문서 상태를 검토 완료로 갱신한다`)
판정: `Step 2-R PASS`, `P0=0`, `P1=0`; material redline에 대한 사용자 설계 승인 대기

## 검토 범위와 근거

이번 검토는 설계 문서와 현재 `crates/serialization` 계약만 대상으로 했다.
생산 adapter, `Cargo.lock` 변경, runtime test, clippy, Rustdoc build, #118
benchmark evidence는 아직 구현/후속 단계다.

- live issue #111은 `OPEN`, assignee `debop`, milestone `0.5.0`이며 Rust 내부
  cache용 첫 adapter 선택, opt-in feature, typed error/metadata/trust 계약,
  round-trip·malformed·empty·mismatch·size test, docs와 #118 fixture evidence를
  완료 조건으로 둔다.
- 현재 계약 근거는 `crates/serialization/src/traits.rs:37-90`,
  `config.rs:20-183`, `metadata.rs:163-290`, `error.rs:55-85,106-215`다.
- 설계 근거 원장은 `postcard` 1.1.3 문서, `take_from_bytes` 동작, Postcard 1.1
  wire specification, `rmp-serde`, `ciborium`, `bincode` 공식 자료를 링크한다.
- benchmark follow-up [#118](https://github.com/bluetape4k/bluetape-rs/issues/118)은
  현재 `OPEN`이며 동일 fixture size/time/throughput/caveat report가 아직 없다.

검토는 `architect`, `code-reviewer`, `verifier`, `writer` 역할의 독립 읽기 전용
레인과 현재 세션 통합으로 수행했다. 경계/호환성, 보안, 안정성/Ops, 성능,
개발자/API, 사용자/호출자 관점을 각각 확인하고, 마지막에 7개 Tier로 중복을
제거하고 심각도를 정규화했다.

## 7-Tier 최종 결과

| Tier | 검토 관점 | 근거 | P0 | P1 | P2 | 결과 |
|---|---|---|---:|---:|---:|---|
| 1 | 요구사항·근거 추적성 | 이슈 #111 범위, 후보표, 공식 근거 원장, #118 종료 의존성 | 0 | 0 | 1 | PASS |
| 2 | API·아키텍처 경계 | `PostcardSerializer<T>`, feature-gated export, `new_default()`, workspace dependency, metadata policy | 0 | 0 | 0 | PASS |
| 3 | 정확성·경계 동작 | metadata 선검증, size 일치, `take_from_bytes` 후행 바이트 거부, empty/malformed 계약 | 0 | 0 | 0 | PASS |
| 4 | 호환성·의존성·ABI | Rust 2024/MSRV 1.85, `~1.1.3`, envelope version 1, root default 불변 | 0 | 0 | 0 | PASS |
| 5 | 보안·신뢰·수명주기 | payload-free 오류, trusted target, unsafe/allowlisted 거부, namespace/rollback | 0 | 0 | 1 | PASS |
| 6 | 테스트·CI·운영 준비 | red-green 목록, feature matrix, locked commands, docs parity, #118 blocking evidence | 0 | 0 | 1 | PASS |
| 7 | 문서·이력·유지보수성 | 한국어 문체, README 4개·WIP·Rustdoc 산출물, SPW gate, rejected rationale | 0 | 0 | 0 | PASS |

최종 통합 결과는 `P0=0`, `P1=0`이다. 따라서 Step 2-R 자체는 통과하지만,
material redline(버전 exact boundary, trust profile 집합, mixed-version 운영
계약)을 반영한 설계에 대한 사용자의 별도 승인이 아직 필요하다.

## 초기 P1 발견과 수렴 조치

| 초기 발견 | 근거 | 설계 조치 | 최종 상태 |
|---|---|---|---|
| mixed-version cache의 namespace·mismatch·rollback 계약 부재 | 초안의 후속 위험만으로는 기존 계약의 운영 요구를 충족하지 못함 | `운영·혼합 버전·롤백 계약`에서 versioned namespace, silent fallback 금지, payload-free cache miss, opt-in rollout/rollback을 명시했다(`설계:239-256`). | P1 해소 |
| 16 MiB encode 한도가 hard allocation bound처럼 읽힘 | `to_allocvec`가 결과 크기 검사보다 먼저 전체 버퍼를 만든다 | 결과 바이트 한도와 실제 allocation/CPU 제한을 분리하고 oversized encode 회귀 테스트·Rustdoc을 요구했다(`설계:206-214,274-275`). | P1 해소; 구현 시 P2 추적 |
| envelope version의 하위 허용 의미론과 schema migration 경계 불명확 | 기존 `PayloadMetadataPolicy`는 `max_supported_version` 의미론을 사용함 | 첫 adapter는 version 1만 지원하고 non-1 config, version 2 payload를 거부하며 이후 schema는 새 adapter ID/namespace 검토로 보낸다(`설계:177-184,267-269`). | P1 해소 |
| 의존성 요구사항과 구현 scope의 추적성 부족 | caret 요구사항과 #118 완료 증거의 관계가 모호함 | `~1.1.3` 및 workspace dependency source를 고정하고, #118 evidence를 이슈 종료 전 필수 링크로 지정했다(`설계:99-113,321-328`). | P1 해소 |

## 독립 레인 판정

| 레인 | 역할 | 최종 판정 | 남은 P2/P3 처리 |
|---|---|---|---|
| 경계·호환성 | `architect` | PASS, `P0=0 P1=0` | 공개 경로와 canonical constructor를 설계에 고정함 |
| 보안 | `code-reviewer` | PASS, `P0=0 P1=0` | 깊이/CPU/사용자 정의 `Deserialize` boundedness는 trusted-internal-only Rustdoc 및 별도 bounded decoder 후속으로 제한 |
| 안정성 | `verifier` | PASS, `P0=0 P1=0` | cache miss를 최소 caller 통합 계약으로 고정함 |
| 운영자/Ops | `verifier` | PASS, `P0=0 P1=0` | #118 report 부재는 설계 결함이 아닌 외부 종료 의존성으로 추적 |
| 성능 | `code-reviewer` | PASS, `P0=0 P1=0` | 정량 size/time/throughput는 #118 동일 fixture evidence까지 주장하지 않음 |
| 개발자/API | `code-reviewer` | PASS, `P0=0 P1=0` | `new_default() -> Result`, trust profile 집합, version 0/1/2 test를 명시함 |
| 사용자/호출자 | `writer` | PASS, `P0=0 P1=0` | direct/root facade import, feature, README 경로와 rollback 안내를 고정함 |

## P2/P3 처리와 남은 경계

- #118 benchmark report는 현재 공개되지 않았으므로 성능 우위를 주장하지 않는다.
  구현은 가능하지만 #111 최종 종료는 #118의 동일 fixture evidence 링크가 생긴
  뒤에만 허용한다.
- Postcard의 16 MiB 결과 크기 검사는 hard allocation/depth/CPU bound가 아니다.
  adapter Rustdoc은 `StaticallyTyped` 또는 private-cache용 `TrustedInternal`만
  허용하고, `AllowListedTypes`, `UnsafeLegacyCompatibility`, untrusted input,
  bounded decoder를 이번 범위 밖으로 유지해야 한다.
- 구조적으로 우연히 호환되는 잘못된 Rust type을 wire-level identity로 식별하지
  않는다. caller는 type/schema version을 cache namespace에 포함해야 한다.
- feature-off 기본 build와 root default에는 `postcard`가 끌려오지 않아야 하며,
  feature-on 직접 crate/root facade 경로는 compile/doctest로 증명해야 한다.

## SPW-01..05 통합 검토

| 항목 | 결과 | 근거 |
|---|---|---|
| SPW-01 대상·목적 | PASS | Rust maintainers와 adapter 구현자를 대상으로 후보 선택·구현 경계를 고정했다. |
| SPW-02 구조·완결성 | PASS | 문제, 기준선, 후보, API/feature, 오류, 운영, 테스트, 비목표, 수용 기준과 근거 원장을 포함한다. |
| SPW-03 한국어 자연성·용어 | PASS | 기술 문장은 한국어로 유지하고 code token, crate, command, URL은 원문을 보존했다. `audit-korean-terms.mjs`에서 findings 0. |
| SPW-04 근거 추적성 | PASS | live issue, local source line, official source, #118 상태와 각 결정/리스크를 연결했다. |
| SPW-05 저장 후 재독 | PASS | 저장 후 exact head, title/status, feature, version, trust set, test contract, docs paths, links와 review table을 다시 읽었다. |

## 검증 증거

| 명령/확인 | 결과 |
|---|---|
| `gh issue view 111 --repo bluetape4k/bluetape-rs ...` | PASS; `OPEN`, milestone `0.5.0`, assignee `debop` |
| `gh issue view 118 --repo bluetape4k/bluetape-rs ...` | PASS; `OPEN`, benchmark evidence 미발행 |
| `git rev-parse HEAD` | PASS; `108c072` |
| `git diff --check` | PASS |
| `node /Users/debop/.codex/skills/bluetape-writer/scripts/audit-korean-terms.mjs docs/superpowers/specs/2026-12-05-binary-serialization-adapter-design.md` | PASS; findings 0 |
| `cargo build/test/clippy/doc` | 아직 미실행; production code가 없어 구현/계획 단계에서 수행 |

## Step DoD

- [x] 여섯 독립 관점과 추가 운영자/Ops 확인, 주 통합을 완료했다.
- [x] 초기 P1을 설계 문서에서 수정하고 affected lane을 재실행했다.
- [x] 최종 `P0=0`, `P1=0`을 확인했다.
- [x] SPW-01..05와 한국어 자연성 감사를 완료했다.
- [x] #118 미발행 evidence, bounded-resource 한계, 구현/검증 미실행을 P2 또는
      후속 경계로 기록했다.
- [ ] material redline에 대한 사용자 설계 승인.
- [ ] Step 3 구현 계획 작성·검토.
- [ ] production adapter 구현과 test/CI/doc 검증.

다음 단계는 이 리뷰에서 고정한 설계를 사용자의 별도 승인에 연결한 뒤,
`writing-plans`로 구현 계획을 작성하는 것이다. 설계 승인 전에는 production
code를 변경하지 않는다.

## 문서 상태

이 검토 문서는 Step 2-R의 통합 결과를 기록한다. 설계 문서의 상태는 사용자
승인 전까지 `초안, Step 2-R 검토 완료·사용자 승인 대기`로 유지한다.
