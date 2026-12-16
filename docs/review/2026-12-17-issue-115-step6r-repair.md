# Issue #115 Step 6-R 구현 수리 리뷰

## DoD 보고

- 대상: `origin/develop` base `c6347ccbfd34556aea8ad71225c635484dbbfd6c`
- exact head: `001cc5579bc43bade532c62085d727c0d890e212`
- worktree: `.worktrees/feat-issue-115-fory-evaluation`
- 범위: `benchmark/fory-evaluation`의 Fory 1.7.8 typed probe, 측정 loop,
  artifact writer, provenance와 테스트
- workflow receipt: 원본 blocked run `20261216T152137Z-162be430`은 보존하고,
  완료된 recovery run `20261216T173539Z-cdeba984`의 sequence 1–25를 기준으로
  재고정했다.
- 목적: 승인된 Issue #115 계획의 구현이 setup/steady-state 계측, fail-closed
  capability, provenance와 재현 가능한 summary 계약을 실제로 지키는지 판정
- 사람 리뷰: `N/A (single-developer lane)`; native `code-reviewer`와 `verifier`
  독립 lane, exact-head CI 대체 검증과 receipt read-back은 유지했다.

## 6-lens 결과

| 관점 | 근거 | 판정 | P0 | P1 | 핵심 결과 |
|---|---|---:|---:|---:|---|
| 성능·재현성 | r5 `code-reviewer` | PASS | 0 | 0 | setup은 probe 생성까지만 포함하고, warm-up/30 samples와 nearest-rank median·p95를 고정했다. |
| 안정성·자원 | r5 `verifier` | PASS | 0 | 0 | focused/workspace/release test와 observed artifact/temp cap 검증이 통과했다. |
| 보안·provenance | r5 `code-reviewer` | PASS | 0 | 0 | git/rustc/cargo/CPU/clock 실패는 `ProvenanceUnavailable`로 중단하며 production graph에 Fory가 없다. |
| 운영·release | r5 `verifier` | PASS | 0 | 0 | release CLI가 25행 CSV, valid JSON manifest, raw p95와 필수 provenance를 생성했다. |
| 개발자·API | r5 `code-reviewer` | PASS | 0 | 0 | typed fixture 경계, `black_box` decode 소비, public nearest-rank helper와 회귀 테스트가 일치한다. |
| 사용자·호출자 | r5 `code-reviewer`/`verifier` | PASS | 0 | 0 | 성공으로 오인할 수 없는 `BLOCKED`/`DEFERRED` 상태와 실행 command/provenance를 artifact에 남긴다. |

## 수리 수렴 기록

이전 r3 검토의 P1 세 건은 setup/preflight 분리, decode 결과 `black_box` 소비,
필수 provenance fail-closed로 수리했다. r4 검토에서 30개 표본의 median/p95가
승인된 nearest-rank `ceil(q*n)-1` 계약과 어긋날 수 있다는 P1을 추가로 발견했고,
`nearest_rank` helper와 even-sample 회귀 테스트를 추가한 뒤 r5에서 재검토했다.

최종 r5 code-review는 `APPROVE`, `P0=0`, `P1=0`, `P2=4`였고 verifier도
`PASS`, `P0=0`, `P1=0`, `P2=3`으로 exact head를 확인했다. 독립 lane은 파일을
변경하지 않았다.

## 잔여 P2와 명시적 경계

- fixture source/manifest digest는 checked-in FNV-1a ledger이며 암호학적 무결성
  보장으로 확장하지 않는다.
- artifact write는 아직 비원자적이며, 완전한 control-character encoder와
  unavailable-command negative test는 후속 hardening으로 남긴다.
- registry read-back은 deferred 상태다.
- Fory IDL compiler(`foryc`)는 별도 도구라 실행하지 않았고
  `DEFERRED_NOT_PROBED`로 남긴다.
- Fory 1.7.8에서 decoded bytes/reference/depth telemetry를 입증할 API가 없어
  native/xlang는 `BLOCKED_DECODE_BUDGET_UNENFORCED`다. 이를 PASS나 full ORM/
  cross-language 지원으로 해석하지 않는다.
- PR 생성, CI/GitHub read-back, merge, release와 publish는 이번 Step 6-R 범위가
  아니며 별도 승인 gate로 남긴다.

## 검증 증거

- `cargo test -p fory-evaluation --locked --tests` — PASS
- `cargo test --release -p fory-evaluation --locked --tests` — PASS
- `cargo test --workspace --locked` — PASS, workspace doctest 포함
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` — PASS
- `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --locked` — PASS
- `cargo fmt --all -- --check` — PASS
- `cargo metadata --format-version 1 --locked --no-deps` — PASS
- `git diff --check` — PASS
- `shasum -a 256 --check benchmark/fory-evaluation/provenance/expected-sources.sha256` — PASS
- `cargo tree -p bluetape-rs --no-default-features -e features --locked`에서
  `fory`/`fory-evaluation` production edge 없음 — PASS
- release CLI smoke: native/xlang `BLOCKED_DECODE_BUDGET_UNENFORCED`, IDL
  `DEFERRED_NOT_PROBED`, CSV 25행, JSON parse 성공, provenance와 `p95_ns` 존재 — PASS
- receipt recovery lane evidence: code-review `P0=0/P1=0`, verifier
  `P0=0/P1=0`, main integration과 seven required checks 및 component evidence
  완료; 원본 blocked receipt의 직접 취소 lane 기록도 보존했다.

## Writer DoD

| 항목 | 결과 | 근거 |
|---|---|---|
| SPW-01 audience·evidence lock | PASS | Issue #115, exact base/head, 완료된 recovery receipt와 두 native lane을 고정하고 원본 blocked receipt를 연결했다. |
| SPW-02 review artifact contract | PASS | DoD, six-lens 표, 수리 수렴, 잔여 위험과 verdict를 분리했다. |
| SPW-03 Korean technical register | PASS | 독자-facing 설명은 한국어로 쓰고 command/API/status 토큰은 보존했다. |
| SPW-04 source/claim traceability | PASS | 각 결론을 lane evidence와 fresh verification command에 연결했다. |
| SPW-05 read-back | PASS | 문서 변경 후 `git diff --check`와 Korean terminology audit을 실행했고 통과했다. |

## Verdict

**Step 6-R: PASS — P0=0, P1=0.**

현재 exact head는 Issue #115 구현의 PR 전 수리 리뷰를 통과했다. benchmark 결과는
관측 가능한 Rust 내부 probe와 fail-closed 경계만 주장하며, IDL compiler와 decode
resource telemetry의 부재는 artifact 상태에 명시적으로 남아 있다. PR/Step 7-R은
사용자가 별도로 승인한 뒤 시작한다.

## DoD Status

- 완료: r5 독립 code-review/verifier, P0=0/P1=0, 전체 품질 게이트와 release smoke
- 완료: nearest-rank percentile 계약과 even-sample 회귀 테스트
- 완료: provenance, setup/preflight, decode black_box, artifact cap 수리
- 보류: PR 생성, Step 7-R, merge, release/publish
