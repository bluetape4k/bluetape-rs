# Issue #115 xlang/IDL 구현 lesson

기준일: 2026-12-19 KST
대상 commit: `33a889273a22d2d7f23db14fa8c330d17b5abf69`
범위: benchmark-only Fory xlang/IDL evidence

## 배경

Issue #115의 남은 범위는 Fory production adapter가 아니라 다섯 언어
cross-language/IDL 평가였다. 초기 구현은 checked-in schema와 600-row matrix를
만들었지만, 수리 전 review에서 provenance·canonical key·non-metric oracle와
ambient toolchain 경계가 충분히 고정되지 않았다는 P1을 받았다.

## 결정

외부 언어 runner를 추측하거나 현재 `PATH`의 도구를 실행하지 않고, 다음 계약을
저장소에 고정했다.

- runner executable path, version, source lock과 SHA-256이 없으면
  `not-provisioned`로 남긴다.
- FDL compiler는 checked-in source/generated-output receipt만 확인하고,
  compiler receipt 성공을 runtime round-trip 성공으로 해석하지 않는다.
- 모든 metric row는 `row-v1` canonical key와 blocker evidence SHA-256을
  갖고, xlang/IDL 각각 300행을 채우지 못하면 전체 mode를 `BLOCKED`로 둔다.
- evolution 48행, reference 12행, malformed 32행, security 5개 key는
  metric ranking과 분리한 exact oracle로 검증한다.

## 결과와 검증

사전 PR exact head에서 `cargo test --workspace --locked`, Clippy, Rustdoc,
format/diff check, source checksum과 CLI smoke가 통과했다. CLI는 600개 unique
row key와 evidence digest를 출력하고, IDL receipt는 `available=true`이지만 모든
언어 runner가 `not-provisioned`라 matrix 상태는 `BLOCKED`로 유지한다.
production serialization graph는 변경하지 않았다.

## 놓친 점과 다음 guard

수리 전 구현에서 다음 항목을 먼저 검증하지 않아 native reviewer의 P1을
유발했다.

1. provenance command가 실제 checked-in schema 경로와 일치하는지 확인하지 않았다.
2. security probe의 exact key set과 matrix raw/manifest provenance를 테스트하지
   않았다.
3. row identity와 blocker evidence를 문자열 설명에만 두고 canonical digest로
   묶지 않았다.
4. runner/compiler 확인을 ambient `PATH` 실행으로 설계했다.

## P1 수리에서 고정한 guard

PR #150의 Step 7-R에서 canonical evidence document와 non-metric exact oracle가
P1로 차단된 뒤, 다음 guard를 구현했다.

1. `benchmark/evidence.json`을 canonical-json-v1로 생성하고 metric 600개와
   non-metric 373개를 하나의 key/source inventory로 묶는다.
2. RFC 6901 pointer와 uppercase percent-encoding을 row/source key derivation에
   공통 적용하고, evidence object와 typed source result의 status, blocker,
   command, stream digest를 exact-equal로 검증한다.
3. evolution schema hash를 실제 v1/v2 FDL artifact에서 계산하고,
   `malformed-vectors.tsv`의 32개 tuple을 독립 expected set과 순서까지 비교해
   shape-only oracle을 제거한다.
4. CLI test는 evidence JSON 973개 row/source, manifest union 973개 key,
   non-metric 373개 gate row와 field mutation 거부를 read-back한다.

앞으로는 inventory·runner receipt·artifact manifest를 먼저 schema로 고정하고,
실제 runner가 없는 상태에서는 `PASS`를 만들 수 없는 테스트를 추가한다. 실제
runner provision 단계에서는 private staging directory와 atomic rename을
추가해 artifact partial write 위험도 함께 줄인다.

## PR에서 드러난 추가 miss와 guard

PR #150의 exact head `33a889273a22d2d7f23db14fa8c330d17b5abf69`에서 로컬 Clippy가
통과했더라도 GitHub의 required `Clippy` job은
`benchmark/fory-evaluation/src/matrix.rs:574`의 `clippy::format_collect`를
`-D warnings`로 실패시켰다. 로컬 toolchain과 hosted runner의 lint set이 다를 수
있음을 확인했으므로, digest 문자열은 iterator `format!` 수집 대신 `String`에
직접 기록하도록 수리하고 exact head CI를 다시 확인한다. 앞으로는 PR 생성 직후
required check 결론을 반드시 read-back하고, `git diff --check origin/develop...HEAD`
도 committed range에 대해 실행한다.

## Lesson DoD

| 항목 | 결과 | 근거 |
| --- | --- | --- |
| SPW-01 | PASS | 배경, 대상 commit, scope와 source-backed blocker를 고정 |
| SPW-02 | PASS | context, decision, outcome, verification, miss와 future guard를 포함 |
| SPW-03 | PASS | 한국어 기술 문체와 고정된 상태·식별자 token을 유지 |
| SPW-04 | PASS | 수리 전 native findings와 수리 후 테스트/CLI 결과를 대조 |
| SPW-05 | PASS | 최종 Markdown read-back과 남은 위험을 기록 |

KO-01~KO-07: PASS. 사실·명령·숫자·식별자를 보존하고 자연스러움 및
terminology audit을 통과했다.
