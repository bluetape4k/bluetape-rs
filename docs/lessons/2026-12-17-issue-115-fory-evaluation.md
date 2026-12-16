# Issue #115 Fory 평가 수리에서 얻은 교훈

## 맥락

Issue #115는 Rust 내부 cache 우선 방향을 검증하기 위한 Fory 1.7.8 평가
harness다. `benchmark/fory-evaluation`을 production `bluetape-rs` feature graph와
분리하고, canonical fixture·typed native/xlang probe·fail-closed artifact 상태를
한정된 실행 범위로 고정했다. 이 작업은 cross-language 또는 IDL 완료를 주장하는
작업이 아니라, 다음 평가 단계가 신뢰할 수 있는 Rust 기준선을 만드는 작업이다.

## 결정과 결과

- Fory 의존성은 `fory-evaluation` benchmark crate에만 두고 production graph에는
  연결하지 않았다.
- setup 시간은 probe 생성까지만 기록하고 preflight roundtrip은 별도로 실행했다.
- decode 결과 자체를 `black_box`로 소비해 release 최적화가 benchmark work를
  제거하지 못하게 했다.
- 필수 git/rustc/cargo/CPU/clock provenance가 없으면 `unknown`/`0`으로
  대체하지 않고 실행을 중단한다.
- summary median/p95는 승인된 nearest-rank `ceil(q*n)-1` 규칙을 공통 helper와
  even-sample 회귀 테스트로 고정했다.
- 관측할 수 없는 decoded-byte/reference/depth budget은 PASS로 완화하지 않고
  `BLOCKED_DECODE_BUDGET_UNENFORCED`, IDL compiler는 `DEFERRED_NOT_PROBED`로
  남겼다.

## 예상 밖의 문제

첫 수리 후 독립 code-review가 setup/preflight 혼입, decode 결과 제거,
provenance fallback을 P1으로 찾았다. 이를 수정한 다음 재검토에서 percentile
index arithmetic가 30개 표본 nearest-rank 계약과 다르다는 P1이 추가로 나왔다.
검토를 통과시키기 위해 기존 결과를 재사용하지 않고 exact head를 갱신해 새
native lane과 release smoke를 다시 실행했다.

## 재발 방지 규칙

1. benchmark summary의 percentile 정의를 문서·코드·회귀 테스트에 같은 helper로
   연결하고, 짝수 표본 경계를 반드시 확인한다.
2. setup/preflight/steady-state를 별도 시간 영역으로 두고 release profile에서
   실제 encode/decode 소비를 확인한다.
3. provenance는 required input으로 취급하며 command 실패를 성공 artifact로
   마스킹하지 않는다.
4. P1 수리 뒤에는 이전 lane verdict를 승계하지 말고 새 exact head에서 독립
   `code-reviewer`와 `verifier`를 receipt에 등록한다.
5. `BLOCKED`/`DEFERRED`는 구현 완료가 아니라 관측 한계를 나타내므로, 후속
   IDL/compiler와 resource telemetry 작업의 시작 조건으로 보존한다.

## 검증 근거

- 구현 exact head: `001cc5579bc43bade532c62085d727c0d890e212`
- 기준 base: `c6347ccbfd34556aea8ad71225c635484dbbfd6c`
- receipt: 원본 blocked run `20261216T152137Z-162be430`은 보존하고,
  완료된 recovery run `20261216T173539Z-cdeba984`, sequence 1–25를 사용했다.
- `cargo test --workspace --locked`, release focused test, workspace clippy와
  Rustdoc warnings-denied, fmt, metadata, fixture ledger checksum, production tree,
  release CLI artifact validation
- `docs/review/2026-12-17-issue-115-step6r-repair.md`

## Writer DoD

| 항목 | 결과 | 근거 |
|---|---|---|
| SPW-01 audience·purpose·evidence | PASS | 후속 benchmark 작성자와 release maintainer를 독자로 지정했다. |
| SPW-02 lesson contract | PASS | 맥락, 결정·결과, 예상 밖 문제, 재발 방지와 검증을 분리했다. |
| SPW-03 Korean technical register | PASS | 설명은 한국어로 쓰고 API, command, status, version은 원문을 보존했다. |
| SPW-04 traceability | PASS | 각 교훈을 exact head, receipt와 검증 명령에 연결했다. |
| SPW-05 read-back | PASS | 최종 문서 read-back, `git diff --check`, terminology audit을 실행했고 통과했다. |
