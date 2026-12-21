# Issue #120 공통 SerDe fixture·scenario matrix — Step 3-R

## 검토 범위와 기준점

- 검토일: 2026-12-20
- issue worktree: `.worktrees/feat-issue-120-serde-fixture-matrix`
- branch: `feat/issue-120-serde-fixture-matrix`
- 현재 HEAD: `3b59d143a616bcc2e97d7365b7893a3ae56a1a5b`
- pinned baseline: `26b42454dbaee1b7a9a507f0a399df3c464a4025`
- Step 2-R pinned commit: `bfcb78356966296d17e84f220f229748dd4b95a8`
- Step 2-R blob hash: `0ffe8491a9061f83031ebd97e2844c1d8017f510`
- plan working blob: `6679359b22316c4e5d94921f65a553692383aceb`
- Korean plan working blob: `151e4edf587ad1cecce4cb08cc5db6bc0098690e`
- design working blob: `861ba0703e0eaf69b3124c0587b4eb13a73a52a8`

검토 대상은 승인된 설계서, English exact-execution appendix, 한국어 reader-facing
계획, immutable Step 2-R evidence다. 이번 gate에서 fixture·manifest·matrix 실제
생성, runner 구현, benchmark 측정, report 발행, tag, crates.io publish, GitHub
Release는 실행하지 않는다.

## 독립 관점 최종 판정

| 관점 | 판정 | P0 | P1 | P2 | P3 | 핵심 확인 |
|---|---:|---:|---:|---:|---:|---|
| performance | PASS | 0 | 0 | 0 | 0 | 5 timed scenario와 setup 제외, stage-sum equality, 3 repetition/row-count 경계 |
| security | PASS | 0 | 0 | 0 | 0 | redaction fail-closed, secret quarantine 0700·24시간, raw body hash preimage, no public marker |
| stability | PASS | 0 | 0 | 0 | 0 | scientific notation 거부, Step 2-R HEAD/index/working hash, baseline 12 artifact 불변, recovery/allowlist |
| operations | PASS | 0 | 0 | 0 | 0 | atomic `COMPLETED.json`, retention/locator/hash, README link gate, release boundary |
| developer/API | PASS | 0 | 0 | 0 | 0 | #121 파일 경계, benchmark-only `serde_json`, adapter selection mismatch 거부, typed conformance command |
| user-caller | PASS | 0 | 0 | 0 | 0 | 한국어 전체 companion, 정책별 conformance read-back, manifest hash 위치, JVM/Go/Rust 명령 |

통합 판정: **PASS — P0=0, P1=0, P2=0, P3=0**.

## 검토 중 발견되어 수리한 항목

### 1. conformance policy 결과의 정보 손실

초기 계획의 fixture object가 `schema_policy_result` 하나만 가질 때에는
`v2→v1`의 strict reject와 lenient accept/data loss를 동시에 read-back할 수 없었다.
이를 `schema_policy_results` 방향·정책별 배열로 교체했다.

- 각 fixture object는 정확히 9개만 유지한다.
- 일반 fixture는 `not-applicable` policy result 하나를 가진다.
- v1 fixture는 `v1-to-v2` strict/lenient 두 결과를 가진다.
- v2 fixture는 `v2-to-v1` strict-reject(`unknown_field`, loss 없음)와
  lenient-accept(`data_loss=true`) 두 결과를 가진다.
- validator는 네 방향·정책·결과·loss 조합을 모두 assert한다.

따라서 #122는 누락된 policy를 추정하지 않고 전체 schema-evolution truth table을
직접 읽을 수 있다.

### 2. 언어 경계

계획 본문을 한국어로만 요약하면 세부 실행 계약을 독자가 검증하기 어려웠고,
English 명령 부록만 남기면 workspace의 user-collaboration 언어 계약을 위반할
위험이 있었다. 두 산출물을 분리했다.

- `...-plan-ko.md`: 목표, 범위, task, 정책, lifecycle, rollback, acceptance를
  한국어로 설명하는 reader-facing canonical plan
- `...-plan.md`: 명령·path·field·상수·validator를 그대로 실행할 수 있는 exact
  execution appendix

두 파일의 역할과 scope/changed-path allowlist를 계획에 명시했다.

### 3. hash 의미의 혼동

한국어 companion의 manifest 설명을 수정해 manifest 행에는
`record_sha256`와 `logical_utf8_bytes`만 기록하고, 전체 manifest bytes의
`manifest_sha256`는 result·metadata·conformance에 기록한다고 분리했다.
`fixture_source_sha256`는 JSONL 전체 bytes, `record_sha256`는 마지막 LF를 뺀
canonical record line bytes라는 preimage도 유지된다.

### 4. baseline diff 검사 범위

Step 2-R 문서의 immutable blob은 pinned commit/tree/index/working hash로 검증한다.
기존 historical 문서의 EOF whitespace를 새 계획 gate가 실패시키지 않도록
`git diff --check "$BASELINE_REF" HEAD`는 implementation-contract 경로로
한정하고, 현재 worktree/staged diff는 별도로 검사한다. Step 2-R 파일 자체는
수정하지 않는다.

## 증거와 재현 명령

다음 검증은 현재 issue worktree에서 수행했다.

```text
python_blocks=0 syntax=pass
bash_blocks=6 syntax=pass
korean_companion_bytes=12799 check=pass
diff_check=pass
step2r_immutable=pass
```

`python_blocks=0`은 계획의 Python code가 bash heredoc 안에 포함되어 별도 fenced
Python block이 없다는 의미이며, 6개 bash block은 `bash -n`으로 모두 통과했다.
Step 2-R 검증은 pinned commit의 blob과 HEAD, index, working tree hash가 모두
일치하는지 확인했다. README/WIP link, baseline 12 artifact hash, JSONL/manifest/
matrix validator와 Cargo workspace smoke 명령은 #121 구현 handoff에 포함되어
있으며, 이번 계획 gate에서 실제 benchmark 결과로 가장하지 않는다.

## SPW gate와 acceptance traceability

| Gate | 계획 근거 | 판정 |
|---|---|---|
| SPW-01 scope | 9 fixture, 150-row matrix, README/WIP만 추가; production/release 제외 | PASS |
| SPW-02 dependency | benchmark-only `serde_json`; 기존 production/default feature 불변 | PASS |
| SPW-03 tests | canonical/hash/matrix/conformance/lifecycle/feature smoke exact command 고정 | PASS |
| SPW-04 docs | root/nested README link, WIP issue 순서, 한국어 plan companion | PASS |
| SPW-05 release boundary | report는 #122 문서, cumulative crates.io/GitHub Release는 별도 closeout | PASS |

Acceptance coverage:

- 9개 fixture ID와 expanded 16/8/8/128 값: Task 1
- logical size와 record/source/manifest hash: Task 2
- 15 mapping × (6 ordinary + 4 schema) = 150: Task 3
- `TrustedInternal` private-cache 한정과 unavailable/unsafe 차단: Task 3
- typed Rust/Go/JVM conformance 및 4개 policy 결과: Task 4
- timing·resource·redaction·quarantine·atomic marker·retention: Task 4
- baseline immutability, changed-path allowlist, recovery bundle: Task 5/rollback
- README locale, WIP 순서, publication/release 분리: Task 4

## DoD Status

- [x] 설계 승인본과 Step 2-R pinned evidence를 읽고 plan을 작성했다.
- [x] 6개 독립 관점이 모두 최종 PASS를 반환했다.
- [x] P0=0, P1=0을 확인했다.
- [x] 한국어 reader-facing plan과 exact execution appendix를 분리했다.
- [x] schema-policy truth table의 네 결과를 conformance schema에 보존했다.
- [x] local syntax/diff/immutable checks를 fresh output으로 확인했다.
- [ ] fixture·manifest·matrix 실제 생성과 #121 runner 구현 — 다음 issue 범위
- [ ] accepted report/#122, tuning/#123, crates.io/GitHub Release — 후속 closeout 범위

최종 상태: **DONE (Step 3-R plan gate)**. 다음 단계는 이 계획을 승인된 issue-scoped
worktree에서 구현하는 것이며, 구현 전에는 이 문서가 benchmark 실행 또는 release
완료를 의미하지 않는다.
