# Issue #110 `serde_json` 어댑터 설계 통합 리뷰

## 리뷰 범위

- 대상: [Issue #110](https://github.com/bluetape4k/bluetape-rs/issues/110)의
  `serde_json` JSON serializer/deserializer adapter 설계
- 기준 트리: `origin/develop` / `dadf71b8880939be52890a40f4c52b7e8e6305f3`
- 설계 문서:
  `docs/superpowers/specs/2026-12-10-json-serialization-adapter-design.md`
- 리뷰 단계: `bluetape-workflow` Step 2-R, 여섯 독립 관점
- 리뷰 방식: 문서와 저장소 계약의 정적 재검토. 구현, Cargo test, CI,
  clippy, Rustdoc 실행은 이 단계의 범위가 아니다.

## 최종 판정

**PASS — P0=0, P1=0.** 여섯 관점의 초기 지적을 설계 문서에 반영한 뒤
최종 read-back을 완료했다. 남은 P2는 구현 단계에서 contract test와 Rustdoc로
고정할 비차단 항목이며, 사용자 승인이라는 별도 게이트를 대체하지 않는다.

| 관점 | 독립 리뷰어 | 초기 판정 | 보정 후 판정 | P0/P1/P2 | 핵심 확인 사항 |
| --- | --- | --- | --- | --- | --- |
| 성능·테스트 | `json_design_perf` | REQUEST CHANGES | PASS | 0/0/2 | 문자열 입력 사전 크기 검사, #118 동일 fixture·metric·provenance |
| 안정성·호환성 | `json_design_stability` | COMMENT | PASS | 0/0/0 | parser reason 통일, 실제 default feature tree, decode 선행/encode 후행 크기 검사 |
| 보안·신뢰 경계 | `json_design_security` | REQUEST CHANGES | PASS | 0/0/3 | namespace 분리, UTF-8·resource 경계, `Data` 의미와 오류 redaction |
| 운영·롤아웃 | `json_design_ops` | FAIL | PASS | 0/0/0 | rollback/cache-miss 조치, operation별 size 결과, 관측성·문서 parity·`--locked` |
| 개발자/API | `json_design_api` | REQUEST CHANGES | PASS | 0/0/3 | canonical content type, config/API 계약, feature-off probe, trait Rustdoc |
| 사용자·호출자 | `json_design_user` | CHANGES_REQUIRED | PASS | 0/0/1 | `default_config`, compact inspection 출력, 호출자 조치와 수용 기준 추적 |

## 반영된 설계 보정

1. 생성자는 `application/json`, `json`, `serde_json`, envelope version 1과
   허용 trust profile을 검증하고, `default_config()`로 기존
   `application/octet-stream` 기본값을 우회하지 않도록 했다.
2. envelope decode는 metadata와 UTF-8을 먼저 검사하고 parser를 호출하며,
   encode와 unenveloped string helper는 각각의 입력/출력 크기 초과 결과를
   별도 operation으로 분류한다.
3. `Syntax`, `Data`, `Eof`, `Io`, invalid UTF-8의 정적 reason과 redaction
   정책을 표·API·테스트 계약에서 일치시켰다.
4. `json-v1-<type-schema>` namespace, rollback, migration 승인, 다른 format
   fallback 금지를 명시했다. decode cache miss와 encode/inspection 실패의
   caller action도 분리했다.
5. root default feature가 JSON을 끌어오지 않는지와
   `serialization-json` 선택 시에만 `serde_json`이 포함되는지 확인하는
   실제 feature/tree 명령을 고정했다.
6. #118 비교는 동일 fixture ID, `serialization-0.5.0-v1`, iteration,
   encode/decode metric, bytes-only provenance를 사용하도록 제한했다.
7. focused/root README, crate/root Rustdoc, `traits.rs` Rustdoc, EN/KR
   benchmark README, readiness artifact, `WIP.md`의 parity 대상을 명시했다.

## 잔여 P2와 처분

- `BinarySerializer<T>`라는 기존 convenience trait 명칭이 JSON adapter에도
  적용되는 의미 부채가 있다. JSON bytes envelope semantics를 해당 Rustdoc에
  명시하고, 구현 단계 contract test에서 bound를 고정한다.
- UTF-8 중복 scan 또는 불필요한 copy를 최적화할 수 있는 여지가 있다. 이는
  정확한 선행 검증과 redaction을 우선한 구현 후 최적화 항목이며, #118
  benchmark evidence 없이 성능을 주장하지 않는다.
- 보안 리뷰의 추가 P2(무결성·관측성·최종 allocation 한계)는 설계에 caller
  budget, low-cardinality fields, authenticated envelope 비제공 범위를
  명시해 비차단으로 처분했다.

## 게이트와 증거

- SPW-01: PASS — Issue, 저장소 계약, official `serde_json` 근거와 독자를
  고정했다.
- SPW-02: PASS — API, 오류, feature, size, namespace, 테스트, 문서, rollback,
  acceptance와 DoD가 하나의 spec에 연결된다.
- SPW-03: PASS — 한국어 technical register 및 Rust 용어 감사 통과.
- SPW-04: PASS — Postcard adapter, 0.5.x 설계, live Issue, official docs의
  claim-to-source를 대조했다.
- SPW-05: PASS — 여섯 관점 최종 read-back과 사용자 설계 승인을 반영하고
  Markdown 출력 및 DoD 상태를 다시 확인했다.

## 검증 경계와 다음 단계

이 문서 리뷰에서는 소스 파일을 변경하지 않았고 테스트나 CI를 실행하지 않았다.
사용자가 설계를 승인했다. 다음 단계는 Step 3 계획 작성과 같은 여섯 관점의
계획 리뷰다. 구현 전까지는 JSON adapter가 존재하거나 feature가 동작한다고
주장하지 않는다.

## DoD Status

- 상태: `PASS — Step 2 설계 게이트`
- 완료: Step 2-R 여섯 관점 review, P0=0, P1=0, 통합 증적 작성,
  사용자 설계 승인
- 미완료: Step 3 계획 및 계획 리뷰, 구현·테스트·PR
- 변경: 설계 문서와 본 리뷰 artifact만 변경; Rust 소스·Cargo manifest는 아직
  변경하지 않음
