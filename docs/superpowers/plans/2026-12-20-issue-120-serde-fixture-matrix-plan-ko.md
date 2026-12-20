# Issue #120 공통 SerDe fixture·scenario matrix 실행 계획

> 이 문서는 독자와 기여자를 위한 한국어 계획서다. 정확한 명령, 파일 경로,
> 필드명, 검증 코드와 기계 판독 상수는 같은 디렉터리의
> `2026-12-20-issue-120-serde-fixture-matrix-plan.md` 실행 부록에 고정한다.

## 목표와 완료 조건

milestone 0.5.5의 Issue #120에서 Rust production API를 바꾸지 않고 Rust·Go·JVM이
같은 논리 payload와 scenario를 읽을 수 있는 versioned SerDe 계약을 만든다. 완료
산출물은 다음 네 가지다.

1. UTF-8 NFC canonical JSONL fixture source
2. record hash와 전체 파일 hash를 포함하는 CSV manifest
3. equivalent·nearest·unavailable를 명시하는 150행 scenario matrix
4. 두 README locale과 `WIP.md`의 계약 안내

이번 이슈는 runner, 측정 report, 승자·기본 serializer 결정, crates.io publish,
GitHub Release를 수행하지 않는다. runner는 #121, accepted report와 추천은 #122,
증거 기반 tuning은 #123, cumulative crates.io publication과 GitHub Release는 별도
release closeout이 소유한다.

## 범위와 파일

생성 파일:

- `docs/benchmark/serde-cross-repo-fixtures-v1.jsonl`
- `docs/benchmark/serde-cross-repo-fixtures-manifest.csv`
- `docs/benchmark/serde-cross-repo-scenario-matrix.csv`
- `docs/superpowers/plans/2026-12-20-issue-120-serde-fixture-matrix-plan-ko.md`
- `docs/review/2026-12-20-issue-120-serde-fixture-matrix-step-3r.md`

수정 파일:

- `README.md`
- `README.ko.md`
- `benchmark/serialization-benchmark/README.md`
- `benchmark/serialization-benchmark/README.ko.md`
- `WIP.md`
- `docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md`
- `docs/superpowers/plans/2026-12-20-issue-120-serde-fixture-matrix-plan.md`

읽기 전용 파일은 `docs/review/2026-12-20-issue-120-serde-fixture-matrix-step-2r.md`다.
기존 `docs/benchmark/serialization-fixtures.tsv`, 기존 manifest, 0.5.0·0.5.2·0.5.3
raw/report, `Cargo.toml`, Rust production crate, sibling repository, tag와 release
상태는 변경하지 않는다.

## 고정 계약 상수

- `manifest_schema_version = 1.0`
- `fixture_set_version = serialization-cross-repo-0.5.5-v1`
- `result_schema_version = serialization-benchmark-0.5.5-v1`
- `max_input_bytes = 16777216`
- `max_decompressed_bytes = 16777216`
- `repetitions = 3`
- fixture ID prefix는 `serde-`

JSONL은 UTF-8 NFC, LF-only, BOM 없음, trailing whitespace 없음, 한 줄 한 compact
object, lexicographic object key, list 순서 보존, sorted map key, printable non-ASCII
문자 literal을 사용한다. decimal exponent, `NaN`, `Infinity`, 중복 key와 임의의
printable `\u` escape는 거부한다. record hash는 마지막 LF를 제외한 한 줄을 해시하고,
manifest hash는 모든 LF를 포함한 전체 파일 bytes를 해시한다.

## Task 1 — canonical JSONL fixture

정확히 다음 9개 record를 완전한 값으로 저장한다.

- `serde-small-nested-v1`
- `serde-collection-list-v1`
- `serde-unicode-text-v1`
- `serde-numeric-heavy-v1`
- `serde-optional-null-v1-absent`
- `serde-optional-null-v1-null`
- `serde-medium-cache-v1`
- `serde-schema-evolution-v1`
- `serde-schema-evolution-v2`

모든 record는 `manifest_schema_version`, `fixture_set_version`, `fixture_id`,
`family`, `variant`, `size_class`, `canonical_fields`, `generation`, `equality`,
`notes`를 가진다. collection은 16개 object를 list 순서로 materialize하고, Unicode와
numeric은 각각 256 UTF-8 byte block 8개를 기록한다. medium cache는 `field-000`부터
`field-127`까지 128개 record를 모두 기록하며 `tags` 순서는
`[cache,internal,0.5.0]`으로 고정한다. absent와 explicit null은 서로 다른 record로
유지한다.

`small` logical payload는 `0..=2048` bytes, `medium`은 `2049..=131072` bytes다.
encoded wire size는 fixture source가 아니라 #121 result metric이다. canonicalizer는
중복 key와 non-finite 값을 거부하고, compact 재출력 bytes가 원문과 일치하는지
확인한다.

schema-evolution은 mutable fixture가 아니다. v1과 v2를 별도 checksum record로
보존하고 다음 truth table을 고정한다.

| 입력 → decoder | strict | lenient |
|---|---|---|
| v1 → v2 | accept, `region=""`, `legacy_label` absent, loss 없음 | 같은 결과 |
| v2 → v1 | `unknown_field`로 reject, loss 없음 | 두 additive field를 버리고 accept, `data_loss=true` |

## Task 2 — checksum manifest

manifest 행에는 `record_sha256`과 `logical_utf8_bytes`를 기록하고, manifest 전체 hash인
`manifest_sha256`는 result·metadata·conformance에 기록한다. record hash는 canonical
JSONL record line에서 마지막 LF를 뺀 bytes, `fixture_source_sha256`는 JSONL 전체 bytes,
`manifest_sha256`는 manifest 전체 bytes다.
모든 record ID와 `record_sha256`는 unique여야 하며, canonical JSONL line과 byte length가
manifest에 재현되어야 한다.

0.5.0 baseline 12개 artifact는 exact path와 SHA-256으로 보존하고, baseline blob
검사는 `origin/develop`과 issue worktree에서 같은 tree·index·working hash를 비교한다.
baseline artifact에 대한 재생성·정렬·정규화는 허용하지 않는다.

## Task 3 — 150행 scenario matrix

15개 implementation mapping 각각에 대해 ordinary 6행과 schema-policy 4행을 만들고,
총 150행을 RFC 4180 CSV로 검증한다. header는 실행 부록의 18개 field를 그대로
사용한다. 초기 모든 행은 `status=unavailable`이며, equivalent와 nearest는
`#121 exact runner command pending`, unavailable은
`#121 adapter availability check pending`을 command reference로 기록한다.

`comparison_class`, `verification_state`, `trust_profile`, `input_boundary`,
`status`, `gap_reason`의 조합은 설계서 truth table과 일치해야 한다. `TrustedInternal`은
명시적인 `private-cache`/cache-internal equivalent에만 허용하고 shared 또는
untrusted default 근거로 사용하지 않는다. `UnsafeLegacyCompatibility`는 이 matrix에서
제외하고, 향후 evidence가 생겨도 `non-comparable` 또는 `rejected`만 허용한다.

source matrix의 `adapter`는 immutable mapping-family label이다. #121은 process batch마다
concrete `adapter_selection` 하나를 선택해 metadata에 기록하며, 같은
`comparison_batch_id`의 repetition 사이 selection이 다르면 aggregate를 거부한다.
`matrix_cell_id`는 `fixture_set_version|ecosystem|format|adapter|fixture_id|variant|scenario`
join의 lowercase SHA-256이며 `manifest_schema_version`은 포함하지 않는다. 정책
identity는 result의 `direction` token인 `v1-to-v2/strict`, `v1-to-v2/lenient`,
`v2-to-v1/strict`, `v2-to-v1/lenient`로 보존한다.

## Task 4 — README·WIP와 #121 handoff

두 README locale에는 새 JSONL, manifest, matrix와 설계서 metric contract 링크를
추가한다. root README는 `docs/...` 상대 경로, nested README는 `../../docs/...` 상대
경로를 사용한다. 계약-only 산출물이며 report는 exact commit, runtime, host,
command, raw hash, 3-repetition evidence가 있을 때 #122가 문서로 만들고 README에
연결한다는 점을 명시한다.

`WIP.md`에는 다음 순서를 기록한다.

`#120 fixture contract → #121 runner → #122 accepted report/recommendation → #123 evidence-based tuning`

#121 handoff는 다음 파일 경계를 따른다.

- `benchmark/serialization-benchmark/Cargo.toml`: benchmark-only `serde_json`
- `benchmark/serialization-benchmark/src/lib.rs`: canonicalizer, manifest/hash/row validator, result schema, timer, atomic staging
- `benchmark/serialization-benchmark/src/main.rs`: CLI와 run orchestration
- `benchmark/serialization-benchmark/tests/serde_cross_repo_contract.rs`: 계약·hash·row·resource·redaction·lifecycle 테스트

production crate, 기존 six-fixture constructor, sibling repository와 default feature는
건드리지 않는다. runner는 unknown major version을 거부하고 documented additive minor
field만 무시하며 metadata/report에 기록한다. environment variable 이름만 남기고
값·token·password·credential·absolute home path는 redaction한다.

### typed cross-language conformance

Rust·Go·JVM은 각각 typed mapping으로 9개 fixture를 읽고 repository-relative path
`artifacts/serde-cross-repo/<ecosystem>/<run_id>/conformance.json`에 결과를 쓴다.
top-level key는 `schema_version`, `ecosystem`, `run_id`, `fixture_source_sha256`,
`manifest_sha256`, `fixtures`다. `fixtures`는 정확히 9개 object이고 각 object는
`fixture_id`, `variant`, `native_type`, `adapter_selection`, `logical_equality`,
`absent_result`, `schema_policy_results`를 가진다.

`schema_policy_results`는 방향·정책별 배열이다. 각 item은 `direction`, `policy`,
`result`, `data_loss`, `error_category`를 가진다. 일반 fixture는 not-applicable 한
item 하나를 둔다. v1 fixture는 v1→v2 strict/lenient 두 item, v2 fixture는 v2→v1
strict-reject(unknown_field, loss 없음)와 lenient-accept(data_loss=true) 두 item을
둔다. 따라서 #122가 단일 scalar를 추정하지 않고 네 policy outcome을 read-back할 수
있다.

검증 command는 다음과 같다.

```bash
cargo test -p serialization-benchmark --locked --test serde_cross_repo_contract -- --nocapture
go test ./serialization -run '^TestCrossRepoSerdeContract$' -count=1
./gradlew :serializer-benchmark:test --tests io.bluetape4k.benchmark.serializer.CrossRepoSerdeContractTest
```

각 command는 `conformance=pass`, `fixtures=9`, `typed_mappings=9`,
`logical_equality=pass`를 출력하고 종료 코드 0이어야 한다.

### timing·artifact lifecycle

측정 대상은 5개 timed scenario뿐이다. setup은 timer에서 제외하고 `total_ns`는 같은
stage interval 합으로 계산해 stage-sum equality를 보장한다. truncation과 unknown
field/version은 correctness-only라 timing/numeric field를 채우지 않는다.

각 run은 staging에서 hash·expected row·redaction을 먼저 검증한 뒤 metadata, raw,
result를 쓰고 `COMPLETED.json`을 마지막에 atomic rename한다. `artifact_state`는
`draft → accepted|rejected` 한 번만 전이하며 accepted/rejected artifact는 immutable이다.
`COMPLETED.json`이 없거나 `artifact_state`가 accepted가 아니면 report/README에 링크하지
않는다. accepted report는 `retention_state=repository-commit|release-asset`와 immutable
locator/hash가 있는 body만 소비한다. `local-only`는 incomplete evidence다.

credential-like scan이 일어나면 raw body를 공개 경로에 보존하지 않는다.
`/tmp/issue-120-secret-quarantine.<suffix>/`를 mode `0700`으로 만들고 탐지 시각 +24시간
`quarantine_expires_at_utc`를 기록한다. runner 시작 시 만료 디렉터리를 지우고
`quarantine_deleted_at_utc`만 sanitized metadata로 남긴다. secret quarantine에는
`COMPLETED.json`, durable retention, release/report/README link를 만들지 않는다.

## Task 5 — 검증과 rollback

검증 순서는 JSONL canonicalizer → manifest/hash → 150행 matrix → README/WIP link와
release-boundary scan → baseline immutable check → Rust workspace formatting/test/
clippy/doc 명령이다. 이번 단계는 문서와 계획만 다루므로 구현 대상 Cargo test를
실행했다고 주장하지 않고, 계획에 명시한 exact command와 expected evidence를
handoff로 남긴다.

변경 전 `PRE_REPAIR_SHA`를 외부에서 고정하고 recovery bundle에 staged/unstaged/
untracked/status, bundle hash, 필요 시 새 stash ref를 저장한다. baseline ancestry와
changed-path allowlist를 확인한 뒤에만 issue range을 revert한다. rollback 후에도
baseline blob, JSONL/manifest, matrix, 문서 link 검증을 다시 실행하고 recovery
directory를 복구 가능 상태로 남긴다.

## 승인 기준 추적성

- fixture 완전성: 9개 ID, expanded list/block/cache record, absent/null 분리
- deterministic hash: record·JSONL·manifest hash의 preimage 명시
- scenario coverage: 15 mapping × (6 ordinary + 4 schema) = 150행
- policy evidence: v1→v2 두 정책과 v2→v1 두 정책의 결과·loss·error read-back
- trust boundary: `TrustedInternal` private-cache 한정, unsafe/unavailable 차단
- lifecycle: redaction, quarantine, `COMPLETED.json`, retention, immutable body
- docs: 두 README locale, `WIP.md`, 한국어 reader-facing plan
- release boundary: crates.io/GitHub Release를 이번 issue에서 실행하지 않음

Step 3-R은 위 항목을 performance, security, stability, operations, developer/API,
user-caller 관점에서 독립 검토한다. P0/P1이 하나라도 남으면 구현으로 진행하지
않고 이 계획과 review를 다시 고친다. 최종 DoD는 `P0=0, P1=0`, fresh syntax/diff
검증, workflow `plan`·`plan-review`·`risk` receipt다.
