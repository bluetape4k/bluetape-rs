# JSON 어댑터 리뷰에서 얻은 교훈

기준일: 2026-12-11 KST
범위: Issue #110 opt-in JSON adapter의 API, hostile-input, 문서와 검증 계약

## 자원 한계를 구체적으로 설명한다

최종 직렬화 bytes 또는 입력 문자열 길이에 적용하는 제한은 전체 메모리나 CPU
예산이 아니다. Intermediate allocation, decode 결과 크기, 처리 시간, parser depth를
제한하지 않는다면 README와 readiness 문서도 그 경계를 그대로 설명해야 한다.
Parser의 기본 recursion guard도 유지한다.

`TrustedInternal` 같은 metadata 이름은 인증이나 무결성 검증을 뜻하지 않는다.
Untrusted input의 transport 인증, 무결성, 상위 size/time budget은 caller가 맡는다.

## 필요한 검증 계약을 좁은 target으로 고정한다

- Raw invalid UTF-8은 `String` target으로 검사해 byte-oriented DTO가 우연히 거부하는
  동작과 혼동하지 않는다.
- Oversize 테스트에는 escaped valid JSON과 escaped malformed JSON을 함께 넣고,
  parser 오류 대신 size limit 오류가 먼저 반환되는지 확인한다.
- Unicode 경계에서는 문자 수와 UTF-8 byte 수를 구분한다. 예를 들어 JSON 문자열
  `"é"`는 4 bytes다.
- Parser 깊이는 adapter가 보장하는 typed error와 no-panic 계약을 검사한다. Parser의
  구현 내부 임계값을 공개 API 계약으로 승격하지 않는다.

## 반복 decode 비용은 측정 후 바꾼다

Payload-free invalid UTF-8 오류를 위해 먼저 `from_utf8`을 호출하면 이어지는
`serde_json::from_slice`도 입력을 검사할 수 있다. `expected_metadata()`가 policy의
owned string을 매번 복사하는 비용도 있다. Shared trait 계약을 바꾸거나 빠른 경로를
추가하기 전에 Issue #118 canonical fixture와 provenance로 비용을 측정한다.
측정 전에는 성능 우위를 주장하지 않는다.

## 실행 가능한 README 예제는 독립적으로 붙여 넣을 수 있게 쓴다

Rustdoc의 숨김 `#` 문장은 일반 Markdown README에서 숨지 않는다. 완전한 프로그램으로
제시하는 fallible Rust 예시는 필요한 `use`, `fn main`, 반환형과 `Ok(())`를 포함한다.
DTO derive가 필요하다면 focused crate 설치 예제에 caller의 `serde` derive dependency도
적는다. Root facade와 focused crate 모두 bytes envelope API와 unenveloped inspection
helper의 역할을 각각 보여준다.

## SPW-01~05 기록

- **SPW-01 — 독자와 목적:** 처음 쓰는 Rust API caller 및 maintainer를 대상으로,
  JSON adapter 경계에서 재발하기 쉬운 실수를 기록했다.
- **SPW-02 — 구조:** 자원·신뢰 경계, 검증 target, 성능 판단, README 예제 규칙을
  실행 가능한 원칙과 함께 나눴다.
- **SPW-03 — 용어:** PASS — 설명은 한국어로 쓰고 `String`, `UTF-8`, feature/API와
  Issue 번호는 식별자로 유지했다. 2026-12-11 terminology audit에서 대상 9개 문서,
  `findings=0`을 확인했다.
- **SPW-04 — 근거:** 최종 test 이름과 README/Rustdoc 변경을 소스와 대조하고,
  성능 수치를 주장하지 않는다.
- **SPW-05 — 재독:** PASS — 최종 수정 뒤 제목, 표, bullet, code fence, 용어와
  내부 경로를 문서 끝까지 읽어 확인했다.
