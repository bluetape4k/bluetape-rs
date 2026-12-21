# 이슈 #120 공통 SerDe fixture·manifest·matrix Step 6-R 검토

날짜: 2026-12-20 KST
이슈: [#120 공통 SerDe fixture·manifest·scenario matrix](https://github.com/bluetape4k/bluetape-rs/issues/120)
작업 트리: `.worktrees/feat-issue-120-serde-fixture-matrix`
기준선: `26b42454dbaee1b7a9a507f0a399df3c464a4025`
검토 기준 HEAD: `df5d1cb219c3e21dd9f182b090317ecb1786005e` + 현재 구현 diff
게이트: Step 6-R 구현 diff 7-Tier review

## 검토 범위

- `docs/benchmark/serde-cross-repo-fixtures-v1.jsonl`
- `docs/benchmark/serde-cross-repo-fixtures-manifest.csv`
- `docs/benchmark/serde-cross-repo-scenario-matrix.csv`
- `README.md`, `README.ko.md`
- `benchmark/serialization-benchmark/README.md`, `benchmark/serialization-benchmark/README.ko.md`
- `WIP.md`
- 승인된 Issue #120 설계·실행 계획·Step 3-R 산출물과 현재 diff

Issue #120은 contract-only 범위다. Rust production crate, benchmark runner,
result report/ranking, default serializer, dependency graph, crates.io 및
GitHub Release는 이번 Step 6-R 범위에 포함하지 않는다.

## 검토 레인과 liveness 처리

| 레인 | 결과 | 근거 |
|---|---:|---|
| native `code-reviewer` | `BLOCKED` | startup acknowledgement 뒤 command deadline까지 verdict가 없었다. bounded probe 후 `interrupt-result`를 기록했고, liveness fallback으로 inline 검토를 수행했다. |
| native `verifier` | `BLOCKED` | startup acknowledgement 뒤 command deadline까지 verdict가 없었다. bounded probe 후 `interrupt-result`를 기록했고, liveness fallback으로 inline 검토를 수행했다. |
| main-session inline 7-Tier | `PASS` | 아래 전체 tier, hash/CSV/JSONL/docs 검증과 P0/P1 disposition을 직접 재확인했다. |

workflow receipt `20261219T153205Z-0bc966bc`에는 lane stall/probe/interrupt/block
전이가 sequence `21..28`로 기록되어 있다. native lane이 수정한 파일은 없으며
inline fallback은 `bluetape-workflow` liveness contract에 따른다.

## 7-Tier 결과

| Tier | 확인 내용 | 결과 | 근거 |
|---|---|---:|---|
| 1. 요구사항·범위 | 9개 canonical record, 9행 manifest, 15 mapping × 10 scenario = 150행 matrix, contract-only release boundary가 Issue #120 계획과 일치하는가 | Pass | JSONL/manifest/matrix validator; 승인된 plan/spec/Step 3-R 대조 |
| 2. 소스·변경 계약 | canonical JSONL의 완전 전개, NFC/UTF-8 logical size, record hash 및 manifest hash가 결정적인가 | Pass | `records=9`, `manifest_rows=9`, `baseline_unchanged=true`; 세 artifact SHA 재계산 |
| 3. 테스트·검증 | CSV RFC4180 구조, mapping coverage, cross-field invariant, 문서 링크와 diff hygiene가 검증되는가 | Pass | `matrix_rows=150`, `mapping_coverage=15/15`, `matrix_invariants=pass`, `git diff --check` |
| 4. CI·도구체인 | 이번 단계가 runner/CI 결과를 생성했다고 과장하지 않고 후속 #121 handoff를 분리하는가 | Pass | README/WIP가 #121 runner와 #122 report를 분리하고 local evidence만 기록 |
| 5. API·ABI·아키텍처 | production Rust API, feature graph, dependency, 기본 serializer 결정이 변경되지 않고 source와 result contract가 분리되는가 | Pass | 변경 파일에 production source/Cargo 없음; design `6.2` metric contract 링크 유지 |
| 6. lifecycle·security | historical 0.5.0 artifact immutability, credential/absolute-path 부재, unavailable gap의 fail-closed 의미가 보존되는가 | Pass | pinned baseline blob 비교 통과; artifact scan/link validator 통과; matrix `status=unavailable` 유지 |
| 7. 역사·문서·릴리스 | EN/KR README parity, WIP 순서, publish/release boundary와 신규 기여자 handoff가 정확한가 | Pass | `audit-korean-terms.mjs` findings 없음; root/nested README 및 WIP read-back |

## 검증 근거

```text
records=9
manifest_rows=9
baseline_unchanged=true
jsonl_sha256=3d6b2ca9af171b9898fde66dd335b1e67030f8dc8f0520065dad604c4fca7527
manifest_sha256=1d307af6d7108e764a5e3f2fa87eb1d038e558a36648fe5a7c885f82edca928e
matrix_rows=150
mapping_coverage=15/15
matrix_invariants=pass
relative_links_and_release_boundary=pass
git diff --check=pass
audit-korean-terms findings=[]
```

추가로 JSONL 각 line의 `record_sha256`, Unicode/numeric payload block 8개 각각
256 UTF-8 bytes, medium cache record 128개, CSV column count/RFC4180 parse와
manifest logical byte size를 재계산했다. 현재 구현 변경은 위 계약 파일과 5개
문서 파일로 제한되며, 이 review artifact가 검토 근거로 추가된다. 기존 0.5.0/0.5.2/0.5.3 serialization artifact의
pinned baseline blob SHA는 변경되지 않았다.

## 발견 사항과 disposition

| 우선순위 | 상태 | 내용 |
|---|---:|---|
| P0 | 0 | credential-like 값, 절대 home 경로, executable/runtime 변경, 무결성 우회 또는 release side effect 없음 |
| P1 | 0 | fixture/manifest/matrix 계약을 막는 누락이나 source/result 경계 위반 없음 |
| P2 | 0 | 이번 diff에서 즉시 수정할 비차단 결함 없음 |
| P3 | 0 | 추적할 문서·표현 결함 없음 |

후속 범위는 findings가 아니다. #121이 각 언어 runner의 typed conformance,
`metadata.json`/`COMPLETED.json`, raw hash와 세 repetition을 구현해야 하며,
#122가 accepted report와 recommendation을 생성하기 전에는 matrix의
`pending`/`unavailable` cell을 결과나 winner로 해석할 수 없다. Cargo test,
benchmark 실행, cross-repository conformance, PR/CI Step 7-R, merge, publish 및
GitHub Release는 이 contract-only 변경에서 실행하지 않았다.

## SPW 문서 검토

| SPW | 결과 | 근거 |
|---|---:|---|
| SPW-01 정확성 | Pass | EN/KR 링크와 7개 scenario, hash/row-count/immutability 설명을 read-back했다. |
| SPW-02 독자 경로 | Pass | root README → JSONL/manifest → matrix → runner handoff 순서가 WIP와 nested README에 있다. |
| SPW-03 한국어 자연스러움 | Pass | `audit-korean-terms.mjs --json README.ko.md benchmark/serialization-benchmark/README.ko.md WIP.md`에서 findings가 없다. |
| SPW-04 locale parity | Pass | EN/KR root 및 benchmark README가 동일한 artifact·release-boundary 정보를 가리킨다. |
| SPW-05 명령·경로 안전성 | Pass | repository-relative links만 사용하고, 측정 report/runner/release를 현재 이슈에서 생성했다고 주장하지 않는다. |

## 게이트 판정

native reviewer lanes는 liveness fallback으로 종료됐지만, inline 7-Tier 검토와
fresh artifact/document evidence가 모든 요구 tier를 통과했다.

**Step 6-R: PASS — P0=0, P1=0.**

## DoD 상태

| 항목 | 상태 |
|---|---|
| Issue #120 fixture·manifest·matrix 구현 | 완료 |
| root/nested README 및 WIP 공개 | 완료 |
| 결정적 hash/row-count/baseline 검증 | 완료 |
| Step 6-R 7-Tier review | 완료 (inline fallback) |
| P0/P1 disposition | `P0=0`, `P1=0` |
| PR 생성 및 Step 7-R | 대기 — 사용자 요청 범위 밖 |
| #121 runner / #122 report / release | 대기 — 후속 이슈·별도 승인 |
