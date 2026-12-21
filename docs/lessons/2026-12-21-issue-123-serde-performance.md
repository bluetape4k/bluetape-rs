# Issue #123 SerDe benchmark parser와 exact-head 증거를 fail-closed로 유지하기

## 배경

Issue #123은 `PostcardSerializer`의 `PayloadMetadataPolicy`를 생성 시 캐시해
deserialize 경로에서 재사용하고, before/after benchmark로 효과를 검증하는
작업이었다. 구현 자체보다 benchmark parser와 artifact provenance가 성능
주장을 지탱하는 계약이므로, 구현·측정·문서·review를 같은 issue 범위에서
검증했다.

## 놓친 가정과 발견

초기 review는 benchmark 결과를 행 단위로 읽은 뒤 dictionary로 투영하면
중복 키가 자연스럽게 드러날 것이라고 가정한 점을 지적했다. 실제로는 마지막
행이 앞선 행을 덮어쓸 수 있어 duplicate/missing timed key와 schema-policy
duplicate를 먼저 거부해야 했다. 또한 `float()`로 읽은 byte count는 `nan`,
음수, 소수도 통과할 수 있어 bytes invariant를 정수 계약으로 고정해야 했다.

문서-only publication commit 뒤에는 review 문서의 measurement HEAD와 현재
publication HEAD가 달라지는 traceability P2도 확인했다. 코드가 변하지 않았다는
사실만으로는 부족하므로 final receipt에 publication SHA를 다시 결속해야 했다.

## 결정

- physical row cardinality, `(direction, policy)` uniqueness, schema-policy
  uniqueness를 dictionary 변환보다 먼저 검증한다.
- byte count는 non-negative integer 정규식으로만 허용하고 `nan`, `inf`, 음수,
  fractional value를 fail-closed로 거부한다.
- duplicate/missing row, non-finite timing, bytes mutation, conformance
  mutation, schema-policy duplicate를 영속 regression test로 유지한다.
- baseline/candidate raw JSONL의 hash와 `repository-commit` retention을
  보존하고, docs-only publication head도 native review와 receipt에서 다시
  읽는다.

## 결과와 검증

- baseline median `458.500 ns/op` → candidate median `388.902 ns/op`
- roundtrip 개선율 `15.179%`; `encoded_bytes=51`, `compressed_bytes=55`
- v3 contract-smoke 6회, raw JSONL SHA-256 cross-check 18개, sealed validation
  모두 PASS
- parser regression `2/2`, targeted Postcard `18/18`, contracts `15/15`
- `cargo test --workspace --locked`, clippy `-D warnings`, cargo doc, fmt,
  `git diff --check` 모두 PASS
- Step 6-R native review와 verifier는 이전 publication head
  `26ae6639ad70318b510bdd59d37088402d3b7222`에서 P0/P1=0을 확인했고, 해당
  receipt는 sequence 24에서 completed 되었다. 이 lesson은 그 receipt 뒤의
  docs-only 기록이며, 현재 PR-delivery receipt가 최종 head를 별도로 결속한다.

## 다음 작업의 guard

새 benchmark parser는 `rows -> dict` 같은 lossy projection 전에 cardinality와
uniqueness를 검사해야 한다. 숫자 필드는 허용 문법과 범위를 명시하고, 각
검증 실패를 mutation test로 고정한다. 결과를 PR에 올릴 때는 measurement
commit, publication commit, raw artifact locator, review head를 분리해 기록하고
최종 SHA를 receipt와 live PR에서 다시 확인한다.

## 범위 경계

이 lesson은 단일 macOS `aarch64`의 Rust 내부 cache benchmark에 대한 것이다.
Go/JVM/Fory 호환성, production workload ranking, release readiness, global
serializer default는 이 결과로 주장하지 않는다.

## SPW writer DoD

| 항목 | 결과 | 근거 |
|---|---|---|
| SPW-01 audience·purpose·evidence | PASS | Issue #123, parser, v3 artifacts, Step 6-R review와 receipt를 원본으로 고정 |
| SPW-02 lesson contract | PASS | 배경·놓친 가정·결정·결과·검증·재발 방지 guard를 분리 |
| SPW-03 Korean technical register | PASS | 자연스러움 checklist를 적용하고 명령·식별자·수치를 보존 |
| SPW-04 traceability | PASS | parser 수리, v3 측정, `26ae663…` publication-head P2 보정을 review와 receipt에 연결하고 현재 lesson head와 구분 |
| SPW-05 read-back | PASS | 최종 Markdown의 headings, 목록, 숫자, 범위 경계를 다시 확인 |

## Korean naturalness checklist

`KO-01`~`KO-07`을 적용했다. 기술 토큰과 수치는 변경하지 않았고, 중요성이나
효율성 같은 추상적 표현 대신 parser 동작·실패 입력·검증 결과를 서술했다.

GNO canonical indexing은 PR merge 후 canonical checkout을 동기화한 뒤 CG-18에서
수행한다.
