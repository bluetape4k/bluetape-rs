# Issue #120 Shared SerDe Fixture and Scenario Matrix Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Publish a versioned, language-neutral SerDe fixture contract and scenario matrix for milestone 0.5.5 without changing production APIs, existing 0.5.0 benchmark artifacts, or sibling repositories.

**Architecture:** Keep the existing `serialization-0.5.0-v1` TSV and its raw/report artifacts immutable. Add a separate UTF-8 NFC JSONL source for the 0.5.5 logical payloads, a checksum-bearing CSV manifest, and a scenario/mapping CSV that records equivalent, nearest, and unavailable cells. Expose the contract from both README locales and `WIP.md`; defer the executable runner to #121, the accepted report to #122, and evidence-based tuning to #123.

**Tech Stack:** UTF-8 JSON Lines, CSV, SHA-256, Python 3 standard-library validation commands, Markdown, existing Cargo workspace smoke checks, and the approved Rust/Go/JVM mapping evidence.

## 사용자용 한국어 요약

이 계획은 milestone 0.5.5의 #120에서 Rust production API나 기존 0.5.0
benchmark artifact를 바꾸지 않고, Rust·Go·JVM이 같은 논리 payload와 scenario를
읽을 수 있는 versioned SerDe 계약을 고정한다. 산출물은 canonical JSONL, checksum
manifest, 150행 scenario matrix, README/WIP 안내이며, 실제 runner·report·tuning과
crates.io/GitHub Release는 각각 #121/#122/#123과 별도 release closeout의 범위다.

실행 순서는 fixture 완전성 검증 → manifest/hash 검증 → mapping/trust 경계 검증 →
언어별 typed conformance → 문서·artifact lifecycle 검증이다. 측정값은 이 계획에서
만들지 않으며, `COMPLETED.json`, redaction, immutable raw hash, 세 repetition
근거가 없는 결과는 공개·추천 대상이 아니다. 아래 상세 단계의 command, path,
field name, identifier는 후속 자동 검증과 구현 handoff를 위해 영어 표기를 그대로
보존한다.

---

## 범위와 파일 맵 (Scope and file map)

Create only these benchmark-contract artifacts:

- Create: `docs/benchmark/serde-cross-repo-fixtures-v1.jsonl` — canonical logical fixture records for the seven fixture families, including absent/null and schema-evolution variants.
- Create: `docs/benchmark/serde-cross-repo-fixtures-manifest.csv` — one checksum-bearing row per JSONL record.
- Create: `docs/benchmark/serde-cross-repo-scenario-matrix.csv` — one row per implementation mapping and scenario, with explicit fixture scope; #121 expands the scope with manifest records and result `matrix_cell_id` values.
- Modify: `README.md` — English root benchmark-contract section and links.
- Modify: `README.ko.md` — Korean root benchmark-contract section and links.
- Modify: `benchmark/serialization-benchmark/README.md` — English harness instructions and contract/report boundary.
- Modify: `benchmark/serialization-benchmark/README.ko.md` — Korean harness instructions and contract/report boundary.
- Modify: `WIP.md` — milestone 0.5.5 issue order and release boundary.
- Modify: `docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md` — record the user approval and the explicit secret-contamination quarantine exception.
- Create: `docs/superpowers/plans/2026-12-20-issue-120-serde-fixture-matrix-plan.md` — this implementation plan.
- Create: `docs/superpowers/plans/2026-12-20-issue-120-serde-fixture-matrix-plan-ko.md` — the reader-facing Korean plan; the file above remains the exact execution appendix for commands, paths, and machine-checked constants.
- Create: `docs/review/2026-12-20-issue-120-serde-fixture-matrix-step-3r.md` — Korean Step 3-R plan review and gate evidence.
- Read: `docs/review/2026-12-20-issue-120-serde-fixture-matrix-step-2r.md` — approved design-review evidence; do not rewrite it in this step.

Do not modify `docs/benchmark/serialization-fixtures.tsv`, `docs/benchmark/serialization-fixtures-manifest.csv`, any `0.5.0`/`0.5.2`/`0.5.3` raw or report artifact, `Cargo.toml`, Rust production crates, sibling repositories, release tags, crates.io state, or GitHub Release state.

## 결정론적 계약 상수 (Deterministic contract constants)

The implementation uses these exact constants from the approved design:

```text
manifest_schema_version = 1.0
fixture_set_version = serialization-cross-repo-0.5.5-v1
result_schema_version = serialization-benchmark-0.5.5-v1
max_input_bytes = 16777216
max_decompressed_bytes = 16777216
repetitions = 3
fixture_id prefix = serde-
```

JSONL rules are UTF-8 NFC, LF-only, no BOM, no trailing whitespace, one compact object per line, lexicographic object keys, ordered lists, sorted map keys, no insignificant whitespace, no scientific notation for decimal numbers, literal printable non-ASCII, and JSON escapes only for quotes, backslashes, controls, and `\u00xx` controls. A record SHA-256 excludes its final LF; the manifest SHA-256 covers the exact file bytes including all LF characters.

## Task 1: canonical JSONL source 작성

**Files:**

- Create: `docs/benchmark/serde-cross-repo-fixtures-v1.jsonl`
- Test: the validation command in Step 5 below

- [ ] **Step 1: Add the nine canonical records.**

Write exactly nine records: `serde-small-nested-v1`, `serde-collection-list-v1`, `serde-unicode-text-v1`, `serde-numeric-heavy-v1`, `serde-optional-null-v1-absent`, `serde-optional-null-v1-null`, `serde-medium-cache-v1`, `serde-schema-evolution-v1`, and `serde-schema-evolution-v2`. Every record has `manifest_schema_version`, `fixture_set_version`, `fixture_id`, `family`, `variant`, `size_class`, `canonical_fields`, `generation`, `equality`, and a concrete `notes` sentence. Use these canonical values:

```text
serde-small-nested-v1:
  id=42, name=cache-entry, child.enabled=true, child.tags=[cache,v0.5],
  warmup_iterations=100, iterations=500
serde-collection-list-v1:
  items is the ordered list [{id:i,value:format("item-{i:02}")}] for i=0..15;
  materialize all sixteen objects in list order and do not encode it as a map;
  warmup_iterations=100, iterations=500
serde-unicode-text-v1:
  title=직렬화 기준선 — cache-first
  paragraphs=["한국어 캐시 경계를 고정합니다.",
              "日本語のシリアライズ境界を検証します。",
              "中文缓存数据保持原始顺序。",
              "emoji boundary 🚀🦀 remains literal.",
              "café keeps its composed accent.",
              "UTF-8 bytes are measured separately from code points.",
              "The fixture uses no locale-dependent formatting.",
              "The fixture uses UTC-independent text only.",
              "A repeated cache key remains deterministic.",
              "Nested values are compared by typed deep equality.",
              "The report records the manifest hash.",
              "The final sentence closes the fixed twelve-item list."],
  payload_blocks=[format_unicode_block(i) for i=0..7], each block exactly 256 UTF-8 bytes,
  warmup_iterations=20, iterations=80
serde-numeric-heavy-v1:
  signed=[-1,0,1,-2147483648,2147483647,-9876543210]
  unsigned=[0,1,127,128,255,256,4294967295,9876543210]
  decimal_strings=["0.0","0.5","1.0","1.5","10.25","1000.125"]
  minor_units=[0,50,100,150,1025,1000125],
  payload_blocks=[format_numeric_block(i) for i=0..7], each block exactly 256 UTF-8 bytes,
  warmup_iterations=20, iterations=80
serde-optional-null-v1-absent:
  present="present-value", mixed=["first",null,"third",null], nested.enabled=false,
  nested.tags=[], and no `absent` key, warmup_iterations=100, iterations=500
serde-optional-null-v1-null:
  present="present-value", absent=null, mixed=["first",null,"third",null],
  nested.enabled=false, nested.tags=[], warmup_iterations=100, iterations=500
serde-medium-cache-v1:
  namespace="postcard-v1", cache_key="account:42:profile",
  tags=["cache","internal","0.5.0"] in the approved list order,
  records is the ordered list [{key:format("field-{i:03}"),
  value:format("value-{i:03}-deterministic-payload"),version:1}] for i=0..127;
  materialize all 128 objects in the checked-in record; warmup_iterations=20,
  iterations=80
serde-schema-evolution-v1:
  {id:42,name:"cache-entry",tags:["cache","v1"]},
  warmup_iterations=100, iterations=500
serde-schema-evolution-v2:
  {id:42,name:"cache-entry",tags:["cache","v1"],region:"ap-northeast-2",
   legacy_label:"cache-entry"}, warmup_iterations=100, iterations=500
```

The ranges above are deterministic expansion instructions: the checked-in JSONL must contain the complete 16-item list, eight Unicode padding blocks, eight numeric padding blocks, and all 128 cache records, with no shorthand or omitted value. Define `format_unicode_block(i)` as the first 256 UTF-8 bytes of `unicode-block-{i:02}-` followed by the repeating ASCII sequence `0123456789abcdef`; define `format_numeric_block(i)` the same way with prefix `numeric-block-{i:02}-`. `generation` must record `ordered_collections=true`, `randomness="none"`, `timezone="UTC"`, `item_count=16` for the collection record, `payload_block_count=8`, `payload_block_bytes=256` for the Unicode and numeric records, `payload_block_template` for each prefix, `record_count=128`, `key_template="field-{index:03}"`, and `value_template="value-{index:03}-deterministic-payload"` for the cache record, together with the exact `warmup_iterations`/`iterations` pair shown for each record. The pair is `(100,500)` for small and schema-evolution records and `(20,80)` for Unicode, numeric, and medium-cache records. `notes` is descriptive only and is never used for correctness.

- [ ] **Step 2: Canonicalize each record before saving.**

Parse every object with a duplicate-key rejecting parser and a `parse_constant` hook that rejects `NaN` and `Infinity`, recursively sort object keys, retain list order, emit compact UTF-8 JSON, and compare the emitted bytes byte-for-byte with the source line. Reject a line when a printable character is represented with `\u`, when a decimal uses exponent notation, or when the line contains trailing spaces. Require exactly the approved top-level field set and the approved version/ID allowlist. End the file with one LF and no extra blank record.

- [ ] **Step 3: Confirm logical size classes.**

Compute the UTF-8 byte length of each `canonical_fields` value after compact canonicalization. Reject a `small` record outside `0..=2048` bytes and a `medium` record outside `2049..=131072` bytes. Keep encoded wire size out of this source; it belongs to result rows in #121.

## Task 2: checksum manifest 추가

**Files:**

- Create: `docs/benchmark/serde-cross-repo-fixtures-manifest.csv`
- Test: the checksum and row-count validation in Step 5 below

- [ ] **Step 1: Write the fixed CSV header.**

Use this physical one-line header:

```text
manifest_schema_version,fixture_set_version,fixture_id,variant,family,size_class,canonical_source,record_sha256,logical_utf8_bytes,equality,expected_decode_policy,notes
```

- [ ] **Step 2: Add one row per JSONL record.**

Use `canonical_source=docs/benchmark/serde-cross-repo-fixtures-v1.jsonl`, the exact record ID and variant, `typed-deep-equal` for ordinary fixtures, `absent-preserved` or `null-preserved` for the two optional records, and `strict-and-lenient-policy` for both schema records. Set `expected_decode_policy` to `deep_equal`, `absent-key-remains-absent`, `explicit-null-remains-null`, `v1-missing-region-defaults-empty`, and `v2-unknown-fields-rejected-or-dropped-with-data-loss` respectively. Compute `logical_utf8_bytes` from the compact NFC JSON bytes of `canonical_fields`, and write a lowercase SHA-256 of the full canonical record line excluding its final LF in `record_sha256`.

- [ ] **Step 3: Preserve the 0.5.0 baseline.**

Before committing the new manifest, pin the current `origin/develop` baseline as `BASELINE_REF=26b42454dbaee1b7a9a507f0a399df3c464a4025` and compare every existing 0.5.0, 0.5.2, and 0.5.3 serialization CSV, Markdown, and raw artifact by blob SHA:

```bash
set -euo pipefail
BASELINE_REF=26b42454dbaee1b7a9a507f0a399df3c464a4025
for artifact_path in $(git ls-tree -r --name-only "$BASELINE_REF" docs/benchmark \
  | rg '(^|/)serialization-0\.5\.(0|2|3)(-[^/]+)?\.(csv|md)$|(^|/)raw/serialization-0\.5\.(0|2|3)(-[^/]+)?\.txt$|(^|/)serialization-fixtures(-manifest)?\.csv$|(^|/)serialization-fixtures\.tsv(\.md)?$'); do
  test "$(git rev-parse "$BASELINE_REF:$artifact_path")" = "$(git rev-parse "HEAD:$artifact_path")"
done
```

Expected result: exit code `0`; the pinned baseline inventory contains twelve historical serialization artifacts (three CSV, three Markdown, three raw text, the fixture TSV, its Markdown companion, and its manifest), every artifact has the same blob SHA at the pinned baseline and current HEAD, and the new manifest is additive and cannot rewrite the historical baseline through an already-committed change.

## Task 3: scenario·implementation matrix 공개

**Files:**

- Create: `docs/benchmark/serde-cross-repo-scenario-matrix.csv`
- Test: the enum, mapping, scope, and row-count validation in Step 5 below

- [ ] **Step 1: Write the fixed CSV header.**

Use this physical one-line header:

```text
mapping_id,ecosystem,repository,format,adapter,fixture_scope,scenario,direction,decode_policy,correctness_expectation,comparison_class,verification_state,trust_profile,input_boundary,status,gap_reason,command_reference,evidence_reference
```

- [ ] **Step 2: Expand the approved mapping table across all scenarios.**

Materialize one row for each of the fifteen mapping rows below and each of six ordinary scenarios: `encode`, `decode`, `roundtrip`, `serialize_then_compress`, `decompress_then_decode`, and `invalid_truncated_input`. Add four explicit `unknown_field_or_version` rows per mapping for `v1-to-v2/strict`, `v1-to-v2/lenient`, `v2-to-v1/strict`, and `v2-to-v1/lenient`. The checked-in matrix therefore has exactly `15 * (6 + 4) = 150` data rows. Ordinary rows use `fixture_scope=all`, `direction=n/a`, `decode_policy=n/a`, and `correctness_expectation=n/a`; schema-evolution rows use `fixture_scope=schema-evolution-v1-v2`, the explicit direction/policy pair, and one of the four exact truth-table expectations. Sort rows by the stable mapping ID list, then scenario order, then direction order, then policy order. The mapping values are fixed as follows:

Use these stable `mapping_id` values in the same order as the mapping table: `rust-cache-binary-postcard`, `rust-json-serde`, `rust-protobuf-prost`, `rust-avro-apache`, `rust-fory-unavailable`, `go-cache-binary-versioned`, `go-json-serializer`, `go-protobuf-unavailable`, `go-avro-unavailable`, `go-fory-unavailable`, `jvm-json-jackson`, `jvm-protobuf-owned`, `jvm-avro-owned`, `jvm-cache-binary-family`, and `jvm-fory-fast`.

Write these exact `correctness_expectation` values: both `v1-to-v2/strict` and `v1-to-v2/lenient` use `accept;region_default_empty;legacy_label_absent;data_loss=false`; `v2-to-v1/strict` uses `reject;unknown_field;data_loss=false`; and `v2-to-v1/lenient` uses `accept;unknown_fields_dropped;data_loss=true`.

```text
Rust / cache_binary / PostcardSerializer / equivalent / pending /
  TrustedInternal / private-cache / unavailable / exact runner command pending
Rust / json / JsonSerializer / equivalent / pending /
  NoDynamicTypeLoading / typed-static / unavailable / exact runner command pending
Rust / protobuf / ProtobufSerializer+prost::Message / equivalent / pending /
  NoDynamicTypeLoading / typed-static / unavailable / exact runner command pending
Rust / avro / AvroSerializer / equivalent / pending /
  AllowListedTypes / shared-allowlisted / unavailable / explicit schema command pending
Rust / fory / no production adapter / unavailable / blocked /
  TrustedInternal / private-cache / unavailable / production adapter intentionally excluded
Go / cache_binary / BytesSerializer or VersionedSerializer / nearest / pending /
  TrustedInternal / private-cache / unavailable / wire envelope differs
Go / json / serialization.JSONSerializer / equivalent / pending /
  NoDynamicTypeLoading / typed-static / unavailable / exact runner command pending
Go / protobuf / no owned adapter in current #399 surface / unavailable / blocked /
  NoDynamicTypeLoading / typed-static / unavailable / no owned adapter
Go / avro / no owned adapter in current #399 surface / unavailable / blocked /
  AllowListedTypes / shared-allowlisted / unavailable / no owned adapter
Go / fory / no owned adapter in current #399 surface / unavailable / blocked /
  TrustedInternal / private-cache / unavailable / no owned adapter
JVM / json / Jackson serializer / nearest / pending /
  NoDynamicTypeLoading / typed-static / unavailable / field naming and JMH shape differ
JVM / protobuf / owned Protobuf module / nearest / pending /
  NoDynamicTypeLoading / typed-static / unavailable / generated types differ
JVM / avro / owned Avro module / nearest / pending /
  AllowListedTypes / shared-allowlisted / unavailable / runtime/schema versions differ
JVM / cache_binary / BinarySerializers.Fory, Kryo, or JDK / nearest / pending /
  TrustedInternal / private-cache / unavailable / trust and wire mode differ
JVM / fory / BinarySerializers.Fory and ForyBinarySerializer.fast() / nearest / pending /
  TrustedInternal / private-cache / unavailable / FastFory mode is not standard Fory compatibility
```

For every row, set `status=unavailable` and a non-empty `gap_reason` until #121 supplies exact commands and evidence. Use `command_reference=#121 exact runner command pending` for `equivalent`/`nearest` rows and `command_reference=#121 adapter availability check pending` for `unavailable` rows; use `evidence_reference=docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#63-비교-cell-상태` for every initial row. Enforce these cross-field invariants while writing and validating the CSV: `comparison_class=unavailable` implies `verification_state=blocked`; `comparison_class in {equivalent,nearest}` implies `verification_state=pending`; `verification_state=pending` never has `status=accepted`; ordinary rows with `fixture_scope=all` never use a schema-only direction or policy; schema rows use exactly one of the four direction/policy pairs and exactly one of `accept;region_default_empty;legacy_label_absent;data_loss=false`, `accept;region_default_empty;legacy_label_absent;data_loss=false`, `reject;unknown_field;data_loss=false`, or `accept;unknown_fields_dropped;data_loss=true`; correctness-only scenarios never receive timing or numeric result fields in downstream result rows; and any future `UnsafeLegacyCompatibility` row is restricted to `status in {non-comparable,rejected}`. Do not change `comparison_class` to make an unavailable or nearest implementation look equivalent. The source matrix owns mapping/scope cells; #121 expands `fixture_scope=all` with manifest records and computes `matrix_cell_id` exactly as the approved schema defines: lowercase SHA-256 of the canonical `|` join of `fixture_set_version` (the approved manifest version `serialization-cross-repo-0.5.5-v1`), ecosystem, format, adapter, fixture ID, variant, and the base scenario name. `manifest_schema_version=1.0` remains envelope metadata and is not part of this hash. The approved result schema intentionally has no `matrix_schema_version` or `matrix_sha256` column: the source matrix file and its exact commit are provenance, while the stable base cell ID is policy-independent and schema-policy identity remains in the result `direction` token. Strict/lenient and forward/backward policy rows intentionally share that base scenario cell ID, while the result CSV preserves their identity by writing the combined `direction` token `v1-to-v2/strict`, `v1-to-v2/lenient`, `v2-to-v1/strict`, or `v2-to-v1/lenient`; the source `decode_policy` is not a new result-schema column. Assert that the 150 mapping rows are unique by `mapping_id + scenario + direction + decode_policy`, that both reference columns are non-empty, that `evidence_reference` resolves to a repository-relative design/review path with an optional fragment, and that neither reference contains an absolute home path or credential-like value.

- [ ] **Step 3: Encode correctness and trust boundaries.**

The approved `adapter` strings are immutable mapping-family labels, even when one label names alternatives such as `BytesSerializer or VersionedSerializer` or `Fory, Kryo, or JDK`. #121 must select exactly one concrete adapter per process batch, record that selection in `metadata.json` (`adapter_selection`) and the exact command/`serializer_set`, and never mix alternatives inside one result batch. If no concrete selection is made or verified, the source row remains `unavailable` with no numeric result. `matrix_cell_id` continues to use the approved mapping-family adapter label; concrete selection is provenance, not a new source mapping or hash formula.

Keep malformed/truncated and unknown-field/version scenarios as correctness evidence only. The #121 handoff must test `len-1`, `floor(len/2)`, and zero-offset truncations, deduplicate the `len=1` case, test zero-length input separately, and fail closed before timing; a format that legitimately accepts empty input records `not-applicable` with a reason and no numeric row. The handoff must also reject input or decompressed output over `16 MiB` before the timer and record `resource_limit_exceeded` without allocating or emitting numeric metrics. Keep `UnsafeLegacyCompatibility` out of this matrix; if a future evidence row measures it, its status must be `non-comparable` or `rejected`, never `accepted` or a recommendation candidate. Use no numeric benchmark columns in this source matrix.

## Task 4: 프로젝트 문서에 계약 노출

**Files:**

- Modify: `README.md`
- Modify: `README.ko.md`
- Modify: `benchmark/serialization-benchmark/README.md`
- Modify: `benchmark/serialization-benchmark/README.ko.md`
- Modify: `WIP.md`

- [ ] **Step 1: Add root README links.**

Add a milestone 0.5.5 benchmark-contract subsection near the existing serialization benchmark links. Link the JSONL source, manifest CSV, and scenario matrix CSV, link the approved result schema at `docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#62-공통-metric` (section 6.2), state that these are contract-only artifacts, and state that measured reports are created by #121/#122 only after exact commit, runtime, host, command, raw hash, and three-repetition evidence are present. Keep the English README English and the Korean README Korean; preserve commands, paths, identifiers, and URLs verbatim.

- [ ] **Step 2: Add harness README instructions.**

Document the three new source paths, the seven scenarios, the `equivalent`/`nearest`/`unavailable` distinction, the immutable 0.5.0 baseline, and the fact that `serialization-benchmark` remains `publish = false`. State that #120 adds no runner output, no result ranking, and no default serializer decision; #121 owns the benchmark-only consumer and #122 owns the report/recommendation. The #121 handoff must reject an unknown major `manifest_schema_version`, permit only documented additive minor fields, record ignored optional fields in metadata/report, keep `manifest_schema_version` separate from `fixture_set_version`, add `serde_json` only to the benchmark crate, leave the existing six-fixture constructors and all production dependency/features unchanged, and independently recompute the manifest hash in each sibling runner. It must require repository-relative paths, record environment variable names without values, redact token/password/credential-like values and absolute home paths, persist `redaction_status=clean|rejected`, and fail closed when any scan matches. A scan match transitions the run to `status=rejected` and `artifact_state=rejected`, retains the raw body with the reason and replacement run ID, and forbids `COMPLETED.json` and report/README links. A clean run must verify manifest/hash/expected-row counts in staging, write `metadata.json` and raw/result artifacts, atomically rename `COMPLETED.json` last, and record `artifact_state=draft|accepted|rejected`. For the current 15-mapping expansion, the expected result-row count is exactly 870 logical rows per full 15-mapping repetition (`15 * 6 * 9 + 15 * 4`), 290 rows per producer per repetition, 870 rows per producer across three repetitions, and 2,610 raw rows for all three producers across all three repetitions. The expected-row check must state its scope explicitly at producer staging, producer aggregate, and all-producer aggregate. The four schema-policy rows map v1→v2 to the v1 input and v2→v1 to the v2 input, and the result `direction` field carries the combined policy token. The handoff must measure only the five timed scenarios (`encode`, `decode`, `roundtrip`, `serialize_then_compress`, `decompress_then_decode`) with one monotonic timer around the timed stages, exclude setup, derive `total_ns` from the same stage intervals so the required stage-sum equality is exact, and leave `invalid_truncated_input` and `unknown_field_or_version` as correctness-only rows with empty timing/numeric fields. Treat three independent repetitions as a local snapshot until #122 supplies durable evidence. #122 may use only `comparison_class=equivalent`, `verification_state=verified`, `status=accepted`, a durable `retention_state`, and an explicitly permitted trust/input profile for strict ranking. `TrustedInternal` is eligible only for an explicitly labeled `private-cache`/cache-internal equivalent comparison and can never support a shared or untrusted default claim; `nearest`, `unavailable`, `UnsafeLegacyCompatibility`, local-only artifacts, and correctness-only rows remain diagnostic or gap evidence and cannot become a winner or recommendation. A strict ranking or public report/README link additionally requires `artifact_state=accepted`, `redaction_status=clean`, `COMPLETED.json` present, expected-row and manifest/raw-hash checks passing, and an immutable locator matching the recorded body hash; draft, rejected, or markerless artifacts are rejected regardless of row `status`. The handoff must record `retention_state=repository-commit|release-asset|local-only` with an immutable locator and SHA-256; #122 may consume only the first two durable states, while `local-only` remains `incomplete evidence` and cannot enter a public comparison table. The raw artifact boundary is explicit: `raw_output_path` points to the immutable measurement body, not a metadata/result wrapper, and `raw_sha256` hashes exactly those body bytes. A directory without `COMPLETED.json` cannot be linked from a report or README.

- [ ] **Step 3: Update `WIP.md` ordering and release boundary.**

신규 기여자 빠른 경로는 다음 순서를 따른다. (1) root README에서 세 fixture
source와 결과 schema 링크를 먼저 읽는다. (2) JSONL과 manifest에서 `fixture_id`,
`variant`, logical size, 두 hash의 의미를 확인한다. (3) scenario matrix에서
`mapping_id`와 `comparison_class`/`trust_profile`/`input_boundary`를 선택하고,
`status=unavailable`이면 runner나 report를 추정하지 않는다. (4) 자신의 언어
runner에서 conformance command를 실행해 typed mapping과 logical equality를
확인한다. (5) contract-only 단계에서는 benchmark 실행 결과를 공개하거나
crate/release를 publish하지 않는다. Rust, Go, JVM 기여자는 각 README locale의
같은 순서를 따르며, 구체 adapter 선택은 metadata의 `adapter_selection`으로
확인한다.

The hash handoff must distinguish the exact manifest CSV bytes from the canonical JSONL source bytes: result-schema `manifest_sha256` is the full `serde-cross-repo-fixtures-manifest.csv` byte hash, metadata also records `fixture_source_sha256` for the full JSONL byte hash, and every runner validates and reports both before timing. Per-record `record_sha256` remains the canonical record-line hash excluding its final LF.

The #121 implementation handoff is file-specific: add the benchmark-only `serde_json` dependency in `benchmark/serialization-benchmark/Cargo.toml`; place the strict JSONL/CSV canonicalizer, manifest/hash/row validator, result-schema renderer, stage timer, and atomic staging lifecycle in `benchmark/serialization-benchmark/src/lib.rs`; keep CLI argument and run orchestration changes in `benchmark/serialization-benchmark/src/main.rs`; and add focused contract tests in `benchmark/serialization-benchmark/tests/serde_cross_repo_contract.rs` covering the nine vectors, duplicate-key/non-finite rejection, hashes, 150/870 row counts, hostile truncation/resource limits, stage-sum equality, redaction/quarantine, `COMPLETED.json` transitions, and rejection when the same `comparison_batch_id` uses different `adapter_selection` values across repetitions. Production crates, existing six-fixture constructors, sibling repositories, and default features remain untouched. The source mapping-family `adapter` label stays stable, while each process metadata records one concrete `adapter_selection`; a repetition or aggregate with a selection mismatch is rejected rather than combined.

Cross-language conformance is an explicit #121 handoff, not an assumption from Rust-only tests. Rust maps the nine JSONL records into typed serde structs; Go adds `serialization/cross_repo_contract_test.go` and maps them into typed package structs plus an ordered `map[string]any` only for canonical-field inspection; JVM adds `benchmark/serializer-benchmark/src/test/kotlin/io/bluetape4k/benchmark/serializer/CrossRepoSerdeContractTest.kt` and maps them into the benchmark module's typed DTO/tree model. Each runner must emit `conformance.json` at the repository-relative path `artifacts/serde-cross-repo/<ecosystem>/<run_id>/conformance.json` with this exact top-level object schema: `schema_version`, `ecosystem`, `run_id`, `fixture_source_sha256`, `manifest_sha256`, and `fixtures`; `fixtures` is an array of exactly nine objects containing `fixture_id`, `variant`, `native_type`, `adapter_selection`, `logical_equality` (`pass|fail`), `absent_result` (`absent|explicit-null|not-applicable`), and `schema_policy_results`. Each `schema_policy_results` value is an array of policy-result objects with exactly `direction` (`v1-to-v2|v2-to-v1|not-applicable`), `policy` (`strict|lenient|not-applicable`), `result` (`strict-accept|strict-reject|lenient-accept|not-applicable`), `data_loss` (`true|false|not-applicable`), and `error_category` (`unknown_field|not-applicable`). Non-schema fixtures carry one `not-applicable` object. `serde-schema-evolution-v1` carries two `v1-to-v2` objects: strict and lenient both accept, default `region` to an empty string, keep `legacy_label` absent, and set `data_loss=false`. `serde-schema-evolution-v2` carries two `v2-to-v1` objects: strict is `strict-reject` with `error_category=unknown_field` and `data_loss=false`; lenient is `lenient-accept`, drops `region` and `legacy_label`, and sets `data_loss=true`. The validator must assert these four direction/policy/result/data-loss combinations, so #122 can read back the full truth table without inferring a missing policy from one scalar field. Wire bytes need not match across formats. The exact conformance commands are `cargo test -p serialization-benchmark --locked --test serde_cross_repo_contract -- --nocapture`, `go test ./serialization -run '^TestCrossRepoSerdeContract$' -count=1` from the `bluetape-go` root, and `./gradlew :serializer-benchmark:test --tests io.bluetape4k.benchmark.serializer.CrossRepoSerdeContractTest` from the `bluetape4k-projects` root. Each command must exit `0` and print `conformance=pass`, `fixtures=9`, `typed_mappings=9`, and `logical_equality=pass`; the three `conformance.json` files are read back by #122 before any cross-ecosystem comparison claim.

The #121 feature-smoke commands are normative and must be implemented exactly before the runner is considered ready:

```bash
set -euo pipefail
cargo test -p serialization-benchmark --locked --test serde_cross_repo_contract -- --nocapture
cargo test -p serialization-benchmark --locked --features postcard --lib
cargo test -p serialization-benchmark --locked --features json --lib
cargo test -p serialization-benchmark --locked --features protobuf --lib
cargo test -p serialization-benchmark --locked --features avro --lib
cargo run -p serialization-benchmark --locked --features postcard -- --contract-smoke --output-dir target/serde-cross-repo-smoke/postcard
cargo run -p serialization-benchmark --locked --features json -- --contract-smoke --output-dir target/serde-cross-repo-smoke/json
cargo run -p serialization-benchmark --locked --features protobuf -- --contract-smoke --output-dir target/serde-cross-repo-smoke/protobuf
cargo run -p serialization-benchmark --locked --features avro -- --contract-smoke --output-dir target/serde-cross-repo-smoke/avro
test -f target/serde-cross-repo-smoke/postcard/COMPLETED.json
test -f target/serde-cross-repo-smoke/json/COMPLETED.json
test -f target/serde-cross-repo-smoke/protobuf/COMPLETED.json
test -f target/serde-cross-repo-smoke/avro/COMPLETED.json
python3 - <<'PY'
import json, pathlib, re

paths = [
    pathlib.Path('target/serde-cross-repo-smoke/postcard/COMPLETED.json'),
    pathlib.Path('target/serde-cross-repo-smoke/json/COMPLETED.json'),
    pathlib.Path('target/serde-cross-repo-smoke/protobuf/COMPLETED.json'),
    pathlib.Path('target/serde-cross-repo-smoke/avro/COMPLETED.json'),
]
for path in paths:
    completed = json.loads(path.read_text(encoding='utf-8'))
    assert completed['artifact_state'] == 'accepted'
    assert completed['redaction_status'] == 'clean'
    assert completed['result_rows'] == 58
    assert completed['repetition_count'] == 3
    assert completed['adapter_selection']
    assert re.fullmatch(r'[0-9a-f]{64}', completed['manifest_sha256'])
    assert re.fullmatch(r'[0-9a-f]{64}', completed['fixture_source_sha256'])
print('completed_artifacts=4')
print('completed_artifacts_verified=pass')
PY
```

Every `cargo test` command must exit `0`; the `--nocapture` contract test must additionally print `producer_rows_per_repetition=290`, `aggregate_rows_per_repetition=870`, and `aggregate_rows_three_repetitions=2610`. Each `cargo run -- --contract-smoke` command must exit `0` and print `contract_smoke=pass`, a lowercase 64-hex `manifest_sha256`, a lowercase 64-hex `fixture_source_sha256`, `matrix_rows=150`, and `mapping_rows_per_repetition=58` for the one concrete mapping selected by that feature. The final Python assertion must print `completed_artifacts=4` and `completed_artifacts_verified=pass`; each `COMPLETED.json` must assert `artifact_state=accepted`, `redaction_status=clean`, `result_rows=58`, expected-row/hash agreement, one concrete `adapter_selection` per batch, and the same selection across all three repetitions. The contract test must aggregate the four concrete Rust mappings plus the explicit Fory-unavailable row to `producer_rows_per_repetition=290` before combining Rust, Go, and JVM producer evidence.

If the secret scan matches, retain the raw body only in an access-controlled quarantine outside public report/README paths; the public/repository artifact retains only sanitized metadata with the reason, scan evidence, and replacement `run_id`. Create the quarantine at `QUARANTINE_DIR=$(mktemp -d /tmp/issue-120-secret-quarantine.XXXXXX)`, set mode `0700`, record `quarantine_expires_at_utc` exactly 24 hours after detection, and make the runner startup cleanup scan this root for expired directories, delete each raw body, verify `test ! -e "$QUARANTINE_DIR"`, and record only sanitized `quarantine_deleted_at_utc` evidence. The rejected artifact remains non-public and has no durable `retention_state`; ordinary non-secret failures may retain their raw body under the rejected-artifact policy. Here, “retains the raw body” in the runner handoff means this quarantine-only retention, never a public run artifact.

The same handoff section must state that `artifact_state` transitions exactly once from `draft` to `accepted` or `rejected`; accepted and rejected artifacts are immutable, cannot be overwritten or re-transitioned, and a replacement run uses a new `run_id`.

The aggregate matrix handoff must record `copied=false|true` alongside `retention_state=repository-commit|release-asset|local-only`, with an immutable locator and SHA-256 for the retained body.

The recommendation handoff must allow `TrustedInternal` only for the explicitly labeled `private-cache`/cache-internal profile; it must never turn that profile into a shared or untrusted default claim. `nearest`, `unavailable`, `UnsafeLegacyCompatibility`, `local-only`, and correctness-only rows remain diagnostic or gap evidence.

The runner handoff must execute each comparison batch in independent processes on the same `host_fingerprint`, OS/arch/CPU, and bounded `window_start_utc..window_end_utc`; preserve all three raw repetitions and their `run_order`; summarize accepted `ns_op`/throughput plus non-empty stage timings with median/min/max spread; show allocation/GC only within the same ecosystem/runtime/source/scope; and mark any batch with fewer than three repetitions as `incomplete evidence` excluded from same-condition tables.

Under the 0.5.5 section, state the order `#120 fixture contract → #121 runner → #122 accepted report/recommendation → #123 evidence-based tuning`. State that the report is a document linked from README, while cumulative crates.io publication and the GitHub Release are separate release-closeout work after milestone acceptance. Do not claim that this issue publishes a crate or release.

## Task 5: 전체 계약 검증

**Files:**

- Test: `docs/benchmark/serde-cross-repo-fixtures-v1.jsonl`
- Test: `docs/benchmark/serde-cross-repo-fixtures-manifest.csv`
- Test: `docs/benchmark/serde-cross-repo-scenario-matrix.csv`
- Test: all modified Markdown files

- [ ] **Step 1: Run the JSONL and manifest validator.**

Run this read-only validation from the repository root; it must print `records=9`, `manifest_rows=9`, `baseline_unchanged=true`, and a `jsonl_sha256=` value containing 64 lowercase hexadecimal characters:

```bash
python3 - <<'PY'
import csv, hashlib, json, pathlib, re, subprocess, unicodedata

BASELINE_REF = '26b42454dbaee1b7a9a507f0a399df3c464a4025'
REQUIRED_KEYS = {
    'manifest_schema_version', 'fixture_set_version', 'fixture_id', 'family',
    'variant', 'size_class', 'canonical_fields', 'generation', 'equality', 'notes'
}
EXPECTED_IDS = [
    'serde-small-nested-v1', 'serde-collection-list-v1',
    'serde-unicode-text-v1', 'serde-numeric-heavy-v1',
    'serde-optional-null-v1-absent', 'serde-optional-null-v1-null',
    'serde-medium-cache-v1', 'serde-schema-evolution-v1',
    'serde-schema-evolution-v2',
]

def no_dupes(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f'duplicate key: {key}')
        result[key] = value
    return result

def reject_constant(value):
    raise ValueError(f'non-finite number: {value}')

def reject_float(value):
    if 'e' in value.lower():
        raise ValueError(f'scientific notation is forbidden: {value}')
    return float(value)

def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True,
                      separators=(',', ':'), allow_nan=False)

def fixed_block(prefix, index):
    return (f'{prefix}-{index:02}-' + '0123456789abcdef' * 20)[:256]

root = pathlib.Path('.')
source = root / 'docs/benchmark/serde-cross-repo-fixtures-v1.jsonl'
manifest = root / 'docs/benchmark/serde-cross-repo-fixtures-manifest.csv'
raw = source.read_bytes()
assert raw and not raw.startswith(b'\xef\xbb\xbf') and b'\r' not in raw
lines = raw.splitlines(keepends=True)
assert len(lines) == 9 and all(line.endswith(b'\n') for line in lines)
records = []
for raw_line in lines:
    text = raw_line[:-1].decode('utf-8')
    assert text == text.rstrip()
    assert unicodedata.normalize('NFC', text) == text
    for match in re.finditer(r'\\u([0-9a-fA-F]{4})', text):
        assert int(match.group(1), 16) <= 0x1F
    record = json.loads(text, object_pairs_hook=no_dupes,
                        parse_constant=reject_constant, parse_float=reject_float)
    assert set(record) == REQUIRED_KEYS
    assert record['manifest_schema_version'] == '1.0'
    assert record['fixture_set_version'] == 'serialization-cross-repo-0.5.5-v1'
    assert isinstance(record['notes'], str) and record['notes'].strip()
    assert canonical(record) == text
    assert chr(46) * 3 not in text
    logical_bytes = len(canonical(record['canonical_fields']).encode('utf-8'))
    if record['size_class'] == 'small':
        assert 0 <= logical_bytes <= 2048
    elif record['size_class'] == 'medium':
        assert 2049 <= logical_bytes <= 131072
    else:
        raise AssertionError(f"unknown size class: {record['size_class']}")
    records.append(record)
ids = [record['fixture_id'] for record in records]
assert ids == EXPECTED_IDS and len(set(ids)) == len(EXPECTED_IDS)
expected_iterations = {
    'serde-small-nested-v1': (100, 500),
    'serde-collection-list-v1': (100, 500),
    'serde-unicode-text-v1': (20, 80),
    'serde-numeric-heavy-v1': (20, 80),
    'serde-optional-null-v1-absent': (100, 500),
    'serde-optional-null-v1-null': (100, 500),
    'serde-medium-cache-v1': (20, 80),
    'serde-schema-evolution-v1': (100, 500),
    'serde-schema-evolution-v2': (100, 500),
}
expected_meta = {
    'serde-small-nested-v1': ('nested_dto', 'v1', 'small', 'typed-deep-equal'),
    'serde-collection-list-v1': ('collection', 'v1', 'small', 'typed-deep-equal'),
    'serde-unicode-text-v1': ('unicode_text', 'v1', 'medium', 'typed-deep-equal'),
    'serde-numeric-heavy-v1': ('numeric', 'v1', 'medium', 'typed-deep-equal'),
    'serde-optional-null-v1-absent': ('optional', 'absent', 'small', 'absent-preserved'),
    'serde-optional-null-v1-null': ('optional', 'null', 'small', 'null-preserved'),
    'serde-medium-cache-v1': ('cache_payload', 'v1', 'medium', 'typed-deep-equal'),
    'serde-schema-evolution-v1': ('schema_evolution', 'v1', 'small', 'strict-and-lenient-policy'),
    'serde-schema-evolution-v2': ('schema_evolution', 'v2', 'small', 'strict-and-lenient-policy'),
}
for record in records:
    assert (record['family'], record['variant'], record['size_class'], record['equality']) == expected_meta[record['fixture_id']]
    assert record['generation']['encoding'] == 'utf-8'
    assert record['generation']['randomness'] == 'none'
    assert record['generation']['timezone'] == 'UTC'
    assert record['generation']['ordered_collections'] is True
    assert (record['generation']['warmup_iterations'], record['generation']['iterations']) == expected_iterations[record['fixture_id']]
    if record['fixture_id'] == 'serde-collection-list-v1':
        assert record['generation']['item_count'] == 16
    if record['fixture_id'] == 'serde-medium-cache-v1':
        assert record['generation']['record_count'] == 128
        assert record['generation']['key_template'] == 'field-{index:03}'
        assert record['generation']['value_template'] == 'value-{index:03}-deterministic-payload'
    if record['fixture_id'] in {'serde-unicode-text-v1', 'serde-numeric-heavy-v1'}:
        assert record['generation']['payload_block_count'] == 8
        assert record['generation']['payload_block_bytes'] == 256
        prefix = 'unicode-block' if record['fixture_id'] == 'serde-unicode-text-v1' else 'numeric-block'
        assert record['generation']['payload_block_template'] == f'{prefix}-{{index:02}}-0123456789abcdef'
        assert len(record['canonical_fields']['payload_blocks']) == 8
        assert all(len(block.encode('utf-8')) == 256 for block in record['canonical_fields']['payload_blocks'])
assert records[0]['canonical_fields'] == {
    'child': {'enabled': True, 'tags': ['cache', 'v0.5']},
    'id': 42, 'name': 'cache-entry',
}
assert records[1]['canonical_fields']['items'] == [
    {'id': index, 'value': f'item-{index:02}'} for index in range(16)
]
assert len(records[2]['canonical_fields']['paragraphs']) == 12
assert records[2]['canonical_fields']['title'] == '직렬화 기준선 — cache-first'
assert records[2]['canonical_fields']['paragraphs'] == [
    '한국어 캐시 경계를 고정합니다.',
    '日本語のシリアライズ境界を検証します。',
    '中文缓存数据保持原始顺序。',
    'emoji boundary 🚀🦀 remains literal.',
    'café keeps its composed accent.',
    'UTF-8 bytes are measured separately from code points.',
    'The fixture uses no locale-dependent formatting.',
    'The fixture uses UTC-independent text only.',
    'A repeated cache key remains deterministic.',
    'Nested values are compared by typed deep equality.',
    'The report records the manifest hash.',
    'The final sentence closes the fixed twelve-item list.',
]
assert records[2]['canonical_fields']['payload_blocks'] == [
    fixed_block('unicode-block', index) for index in range(8)
]
assert records[3]['canonical_fields'] == {
    'decimal_strings': ['0.0', '0.5', '1.0', '1.5', '10.25', '1000.125'],
    'minor_units': [0, 50, 100, 150, 1025, 1000125],
    'payload_blocks': [fixed_block('numeric-block', index) for index in range(8)],
    'signed': [-1, 0, 1, -2147483648, 2147483647, -9876543210],
    'unsigned': [0, 1, 127, 128, 255, 256, 4294967295, 9876543210],
}
assert 'absent' not in records[4]['canonical_fields']
assert records[4]['canonical_fields'] == {
    'mixed': ['first', None, 'third', None],
    'nested': {'enabled': False, 'tags': []},
    'present': 'present-value',
}
assert records[5]['canonical_fields']['absent'] is None
assert records[5]['canonical_fields'] == {
    'absent': None,
    'mixed': ['first', None, 'third', None],
    'nested': {'enabled': False, 'tags': []},
    'present': 'present-value',
}
cache_records = records[6]['canonical_fields']['records']
assert records[6]['canonical_fields']['namespace'] == 'postcard-v1'
assert records[6]['canonical_fields']['cache_key'] == 'account:42:profile'
assert records[6]['canonical_fields']['record_count'] == 128
assert records[6]['canonical_fields']['tags'] == ['cache', 'internal', '0.5.0']
assert cache_records == [
    {'key': f'field-{index:03}',
     'value': f'value-{index:03}-deterministic-payload', 'version': 1}
    for index in range(128)
]
assert records[7]['canonical_fields'] == {
    'id': 42, 'name': 'cache-entry', 'tags': ['cache', 'v1']
}
assert records[8]['canonical_fields'] == {
    'id': 42, 'legacy_label': 'cache-entry', 'name': 'cache-entry',
    'region': 'ap-northeast-2', 'tags': ['cache', 'v1']
}
with manifest.open(newline='', encoding='utf-8') as handle:
    rows = list(csv.DictReader(handle))
assert len(rows) == 9 and [row['fixture_id'] for row in rows] == ids
assert rows[0].keys() == {
    'manifest_schema_version', 'fixture_set_version', 'fixture_id', 'variant',
    'family', 'size_class', 'canonical_source', 'record_sha256',
    'logical_utf8_bytes', 'equality', 'expected_decode_policy', 'notes'
}
expected_policy = {
    'serde-optional-null-v1-absent': ('absent-preserved', 'absent-key-remains-absent'),
    'serde-optional-null-v1-null': ('null-preserved', 'explicit-null-remains-null'),
    'serde-schema-evolution-v1': ('strict-and-lenient-policy', 'v1-missing-region-defaults-empty'),
    'serde-schema-evolution-v2': ('strict-and-lenient-policy', 'v2-unknown-fields-rejected-or-dropped-with-data-loss'),
}
for line, row, record in zip(lines, rows, records):
    body = line[:-1]
    for field in ('manifest_schema_version', 'fixture_set_version', 'fixture_id', 'variant', 'family', 'size_class'):
        assert row[field] == str(record[field])
    assert hashlib.sha256(body).hexdigest() == row['record_sha256']
    logical = json.dumps(record['canonical_fields'], ensure_ascii=False, sort_keys=True, separators=(',', ':')).encode('utf-8')
    assert int(row['logical_utf8_bytes']) == len(logical)
    if row['fixture_id'] in expected_policy:
        assert (row['equality'], row['expected_decode_policy']) == expected_policy[row['fixture_id']]
    else:
        assert row['equality'] == 'typed-deep-equal'
        assert row['expected_decode_policy'] == 'deep_equal'
    assert row['canonical_source'] == 'docs/benchmark/serde-cross-repo-fixtures-v1.jsonl'
    assert row['notes'].strip() and chr(46) * 3 not in row['notes']
baseline_paths = [
    path for path in subprocess.check_output(
        ['git', 'ls-tree', '-r', '--name-only', BASELINE_REF, 'docs/benchmark'],
        text=True,
    ).splitlines()
    if re.search(
        r'(^|/)serialization-0\.5\.(0|2|3)(-[^/]+)?\.(csv|md)$|(^|/)raw/serialization-0\.5\.(0|2|3)(-[^/]+)?\.txt$|(^|/)serialization-fixtures(-manifest)?\.csv$|(^|/)serialization-fixtures\.tsv(\.md)?$',
        path,
    )
]
assert len(baseline_paths) == 12, baseline_paths
baseline_unchanged = subprocess.run(
    ['git', 'diff', '--quiet', BASELINE_REF, '--', *baseline_paths],
    check=False,
).returncode == 0
assert baseline_unchanged
print(f'records={len(records)}')
print(f'manifest_rows={len(rows)}')
print(f'baseline_unchanged={str(baseline_unchanged).lower()}')
print(f"jsonl_sha256={hashlib.sha256(raw).hexdigest()}")
print(f"manifest_sha256={hashlib.sha256(manifest.read_bytes()).hexdigest()}")
PY
```

- [ ] **Step 2: Run the scenario matrix validator.**

Parse the CSV with Python's `csv.DictReader` and RFC 4180 quoting; assert the exact 18-column header, 150 rows, the fifteen stable `mapping_id` values, ten rows per mapping, six ordinary scenarios plus four schema-policy rows, and the exact enum sets (`equivalent|nearest|unavailable`, `pending|verified|blocked`, `TrustedInternal|AllowListedTypes|NoDynamicTypeLoading|UnsafeLegacyCompatibility`, `private-cache|shared-allowlisted|typed-static|untrusted-rejected`, and `accepted|unavailable|not-applicable|non-comparable|rejected`). Assert every row matches its mapping allowlist for ecosystem, repository, format, adapter, comparison class, verification state, trust profile, input boundary, and initial `status=unavailable`; reject unknown mapping IDs and extra CSV columns. Assert that all gap reasons are non-empty, that no `accepted` row has `verification_state=pending`, that ordinary rows use `fixture_scope=all` with `direction=decode_policy=n/a`, and that schema rows use exactly the four direction/policy pairs and expectation strings. Assert that every value containing a comma, including the JVM adapter description, is RFC 4180 quoted and round-trips to one field. The source matrix does not contain `matrix_cell_id`; #121 must expand `fixture_scope=all` with manifest records and recompute the lowercase 64-hex ID from the approved canonical join. Strict/lenient and forward/backward rows share the base `unknown_field_or_version` cell ID, while the result CSV writes the combined direction token for each policy so result rows remain distinct without changing the approved result header or hash formula. Assert the v1→v2 strict/lenient truth table (accept, missing `region` defaults to `""`, `legacy_label` absent) and v2→v1 strict/lenient truth table (strict rejects `unknown_field`; lenient accepts with `data_loss=true`).

Run this exact structural validator:

```bash
python3 - <<'PY'
import csv, pathlib

path = pathlib.Path('docs/benchmark/serde-cross-repo-scenario-matrix.csv')
expected_header = [
    'mapping_id', 'ecosystem', 'repository', 'format', 'adapter',
    'fixture_scope', 'scenario', 'direction', 'decode_policy',
    'correctness_expectation', 'comparison_class', 'verification_state', 'trust_profile',
    'input_boundary', 'status', 'gap_reason', 'command_reference',
    'evidence_reference',
]
mapping_order = [
    'rust-cache-binary-postcard', 'rust-json-serde', 'rust-protobuf-prost',
    'rust-avro-apache', 'rust-fory-unavailable', 'go-cache-binary-versioned',
    'go-json-serializer', 'go-protobuf-unavailable', 'go-avro-unavailable',
    'go-fory-unavailable', 'jvm-json-jackson', 'jvm-protobuf-owned',
    'jvm-avro-owned', 'jvm-cache-binary-family', 'jvm-fory-fast',
]
mapping_ids = set(mapping_order)
expected_evidence_reference = 'docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#63-비교-cell-상태'
expected_mapping = {
    'rust-cache-binary-postcard': ('Rust', 'bluetape-rs', 'cache_binary', 'PostcardSerializer', 'equivalent', 'pending', 'TrustedInternal', 'private-cache'),
    'rust-json-serde': ('Rust', 'bluetape-rs', 'json', 'JsonSerializer', 'equivalent', 'pending', 'NoDynamicTypeLoading', 'typed-static'),
    'rust-protobuf-prost': ('Rust', 'bluetape-rs', 'protobuf', 'ProtobufSerializer+prost::Message', 'equivalent', 'pending', 'NoDynamicTypeLoading', 'typed-static'),
    'rust-avro-apache': ('Rust', 'bluetape-rs', 'avro', 'AvroSerializer', 'equivalent', 'pending', 'AllowListedTypes', 'shared-allowlisted'),
    'rust-fory-unavailable': ('Rust', 'bluetape-rs', 'fory', 'no production adapter', 'unavailable', 'blocked', 'TrustedInternal', 'private-cache'),
    'go-cache-binary-versioned': ('Go', 'bluetape-go', 'cache_binary', 'BytesSerializer or VersionedSerializer', 'nearest', 'pending', 'TrustedInternal', 'private-cache'),
    'go-json-serializer': ('Go', 'bluetape-go', 'json', 'serialization.JSONSerializer', 'equivalent', 'pending', 'NoDynamicTypeLoading', 'typed-static'),
    'go-protobuf-unavailable': ('Go', 'bluetape-go', 'protobuf', 'no owned adapter in current #399 surface', 'unavailable', 'blocked', 'NoDynamicTypeLoading', 'typed-static'),
    'go-avro-unavailable': ('Go', 'bluetape-go', 'avro', 'no owned adapter in current #399 surface', 'unavailable', 'blocked', 'AllowListedTypes', 'shared-allowlisted'),
    'go-fory-unavailable': ('Go', 'bluetape-go', 'fory', 'no owned adapter in current #399 surface', 'unavailable', 'blocked', 'TrustedInternal', 'private-cache'),
    'jvm-json-jackson': ('JVM', 'bluetape4k-projects', 'json', 'Jackson serializer', 'nearest', 'pending', 'NoDynamicTypeLoading', 'typed-static'),
    'jvm-protobuf-owned': ('JVM', 'bluetape4k-projects', 'protobuf', 'owned Protobuf module', 'nearest', 'pending', 'NoDynamicTypeLoading', 'typed-static'),
    'jvm-avro-owned': ('JVM', 'bluetape4k-projects', 'avro', 'owned Avro module', 'nearest', 'pending', 'AllowListedTypes', 'shared-allowlisted'),
    'jvm-cache-binary-family': ('JVM', 'bluetape4k-projects', 'cache_binary', 'BinarySerializers.Fory, Kryo, or JDK', 'nearest', 'pending', 'TrustedInternal', 'private-cache'),
    'jvm-fory-fast': ('JVM', 'bluetape4k-projects', 'fory', 'BinarySerializers.Fory and ForyBinarySerializer.fast()', 'nearest', 'pending', 'TrustedInternal', 'private-cache'),
}
ordinary = {
    'encode', 'decode', 'roundtrip', 'serialize_then_compress',
    'decompress_then_decode', 'invalid_truncated_input',
}
scenario_order = [
    'encode', 'decode', 'roundtrip', 'serialize_then_compress',
    'decompress_then_decode', 'invalid_truncated_input',
    'unknown_field_or_version',
]
schema_pairs = {
    ('v1-to-v2', 'strict'), ('v1-to-v2', 'lenient'),
    ('v2-to-v1', 'strict'), ('v2-to-v1', 'lenient'),
}
with path.open(newline='', encoding='utf-8') as handle:
    reader = csv.DictReader(handle)
    assert reader.fieldnames == expected_header
    rows = list(reader)
assert len(rows) == 150
raw_rows = path.read_text(encoding='utf-8').splitlines()[1:]
assert '"BinarySerializers.Fory, Kryo, or JDK"' in '\n'.join(raw_rows)
assert len(raw_rows) == len(rows)
seen = set()
for raw_line, row in zip(raw_rows, rows):
    parsed = next(csv.reader([raw_line]))
    assert len(parsed) == len(expected_header)
    assert set(row.keys()) == set(expected_header) and None not in row
    assert None not in row.values()
    for value in parsed:
        if ',' in value:
            assert f'"{value}"' in raw_line
    assert row['mapping_id'] in mapping_ids
    expected = expected_mapping[row['mapping_id']]
    for field, value in zip(
        ('ecosystem', 'repository', 'format', 'adapter', 'comparison_class',
         'verification_state', 'trust_profile', 'input_boundary'),
        expected,
    ):
        assert row[field] == value
    expected_command_reference = (
        '#121 adapter availability check pending'
        if row['comparison_class'] == 'unavailable'
        else '#121 exact runner command pending'
    )
    assert row['command_reference'] == expected_command_reference
    assert row['evidence_reference'] == expected_evidence_reference
    evidence_path = pathlib.Path(row['evidence_reference'].split('#', 1)[0])
    assert not evidence_path.is_absolute() and evidence_path.is_file()
    assert not any(token in (row['command_reference'] + row['evidence_reference']).lower()
                   for token in ('token', 'password', 'credential', '/users/', '/home/'))
    key = (row['mapping_id'], row['scenario'], row['direction'], row['decode_policy'])
    assert key not in seen
    seen.add(key)
    assert row['comparison_class'] in {'equivalent', 'nearest', 'unavailable'}
    assert row['verification_state'] in {'pending', 'verified', 'blocked'}
    assert row['trust_profile'] in {'TrustedInternal', 'AllowListedTypes', 'NoDynamicTypeLoading', 'UnsafeLegacyCompatibility'}
    assert row['input_boundary'] in {'private-cache', 'shared-allowlisted', 'typed-static', 'untrusted-rejected'}
    assert row['status'] in {'accepted', 'unavailable', 'not-applicable', 'non-comparable', 'rejected'}
    assert row['status'] == 'unavailable'
    assert row['gap_reason']
    assert row['status'] != 'accepted' or row['verification_state'] != 'pending'
    if row['scenario'] in ordinary:
        assert (row['fixture_scope'], row['direction'], row['decode_policy'], row['correctness_expectation']) == ('all', 'n/a', 'n/a', 'n/a')
    else:
        assert row['scenario'] == 'unknown_field_or_version'
        assert row['fixture_scope'] == 'schema-evolution-v1-v2'
        assert (row['direction'], row['decode_policy']) in schema_pairs
        expected = {
            ('v1-to-v2', 'strict'): 'accept;region_default_empty;legacy_label_absent;data_loss=false',
            ('v1-to-v2', 'lenient'): 'accept;region_default_empty;legacy_label_absent;data_loss=false',
            ('v2-to-v1', 'strict'): 'reject;unknown_field;data_loss=false',
            ('v2-to-v1', 'lenient'): 'accept;unknown_fields_dropped;data_loss=true',
        }[(row['direction'], row['decode_policy'])]
        assert row['correctness_expectation'] == expected
    if row['comparison_class'] == 'unavailable':
        assert row['verification_state'] == 'blocked'
    if row['trust_profile'] == 'UnsafeLegacyCompatibility':
        assert row['status'] in {'non-comparable', 'rejected'}
assert {row['mapping_id'] for row in rows} == mapping_ids
assert not any(row['trust_profile'] == 'UnsafeLegacyCompatibility' for row in rows)
order = {mapping_id: index for index, mapping_id in enumerate(mapping_order)}
scenario_order_map = {scenario: index for index, scenario in enumerate(scenario_order)}
policy_order = {('n/a', 'n/a'): 0, ('v1-to-v2', 'strict'): 1, ('v1-to-v2', 'lenient'): 2, ('v2-to-v1', 'strict'): 3, ('v2-to-v1', 'lenient'): 4}
assert rows == sorted(rows, key=lambda row: (order[row['mapping_id']], scenario_order_map[row['scenario']], policy_order[(row['direction'], row['decode_policy'])]))
for mapping_id in mapping_ids:
    mapping_rows = [row for row in rows if row['mapping_id'] == mapping_id]
    assert len(mapping_rows) == 10
print('matrix_rows=150')
print('mapping_coverage=15/15')
print('matrix_invariants=pass')
PY
```

- [ ] **Step 3: Run documentation and repository checks.**

```bash
set -euo pipefail
BASELINE_REF=26b42454dbaee1b7a9a507f0a399df3c464a4025
STEP2R_REF=bfcb78356966296d17e84f220f229748dd4b95a8
STEP2R_PATH=docs/review/2026-12-20-issue-120-serde-fixture-matrix-step-2r.md
STEP2R_BLOB=$(git rev-parse "$STEP2R_REF:$STEP2R_PATH")
test "$(git rev-parse "HEAD:$STEP2R_PATH")" = "$STEP2R_BLOB"
test "$(git rev-parse ":$STEP2R_PATH")" = "$STEP2R_BLOB"
test "$(git hash-object "$STEP2R_PATH")" = "$STEP2R_BLOB"
# Historical baseline docs are verified by the exact Step2R blob checks above;
# run diff-check on the implementation-contract paths and current worktree only.
git diff --check "$BASELINE_REF" HEAD -- \
  README.md README.ko.md WIP.md \
  benchmark/serialization-benchmark/README.md \
  benchmark/serialization-benchmark/README.ko.md \
  docs/benchmark/serde-cross-repo-fixtures-v1.jsonl \
  docs/benchmark/serde-cross-repo-fixtures-manifest.csv \
  docs/benchmark/serde-cross-repo-scenario-matrix.csv
git diff --cached --check
git diff --check
rg -n 'serde-cross-repo-fixtures-v1\.jsonl|serde-cross-repo-fixtures-manifest\.csv|serde-cross-repo-scenario-matrix\.csv' \
  README.md README.ko.md \
  benchmark/serialization-benchmark/README.md \
  benchmark/serialization-benchmark/README.ko.md WIP.md
rg -n -i 'candidate|global default|production ranking|crates\.io|GitHub Release|#120|#121|#122|#123' \
  README.md README.ko.md benchmark/serialization-benchmark/README.md \
  benchmark/serialization-benchmark/README.ko.md WIP.md
python3 - <<'PY'
import pathlib, re, subprocess
paths = [
    pathlib.Path('README.md'), pathlib.Path('README.ko.md'), pathlib.Path('WIP.md'),
    pathlib.Path('benchmark/serialization-benchmark/README.md'),
    pathlib.Path('benchmark/serialization-benchmark/README.ko.md'),
]
baseline = '26b42454dbaee1b7a9a507f0a399df3c464a4025'
required_links = {
    pathlib.Path('README.md'): (
        'docs/benchmark/serde-cross-repo-fixtures-v1.jsonl',
        'docs/benchmark/serde-cross-repo-fixtures-manifest.csv',
        'docs/benchmark/serde-cross-repo-scenario-matrix.csv',
        'docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#62-공통-metric',
    ),
    pathlib.Path('README.ko.md'): (
        'docs/benchmark/serde-cross-repo-fixtures-v1.jsonl',
        'docs/benchmark/serde-cross-repo-fixtures-manifest.csv',
        'docs/benchmark/serde-cross-repo-scenario-matrix.csv',
        'docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#62-공통-metric',
    ),
    pathlib.Path('benchmark/serialization-benchmark/README.md'): (
        '../../docs/benchmark/serde-cross-repo-fixtures-v1.jsonl',
        '../../docs/benchmark/serde-cross-repo-fixtures-manifest.csv',
        '../../docs/benchmark/serde-cross-repo-scenario-matrix.csv',
        '../../docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#62-공통-metric',
    ),
    pathlib.Path('benchmark/serialization-benchmark/README.ko.md'): (
        '../../docs/benchmark/serde-cross-repo-fixtures-v1.jsonl',
        '../../docs/benchmark/serde-cross-repo-fixtures-manifest.csv',
        '../../docs/benchmark/serde-cross-repo-scenario-matrix.csv',
        '../../docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#62-공통-metric',
    ),
}
for path, targets in required_links.items():
    text = path.read_text(encoding='utf-8')
    link_targets = re.findall(r'\[[^]]+\]\(([^)]+)\)', text)
    assert all(target in link_targets for target in targets), (path, targets, link_targets)
ordered_wip_tokens = (
    '#120 fixture contract', '#121 runner',
    '#122 accepted report/recommendation', '#123 evidence-based tuning',
)
wip_text = pathlib.Path('WIP.md').read_text(encoding='utf-8')
assert [wip_text.index(token) for token in ordered_wip_tokens] == sorted(
    wip_text.index(token) for token in ordered_wip_tokens
)
working = subprocess.check_output(['git', 'diff', '--unified=0', '--', *map(str, paths)], text=True)
staged = subprocess.check_output(['git', 'diff', '--cached', '--unified=0', '--', *map(str, paths)], text=True)
committed = subprocess.check_output(['git', 'diff', '--unified=0', baseline, 'HEAD', '--', *map(str, paths)], text=True)
added = '\n'.join(
    line[1:] for diff in (working, staged, committed)
    for line in diff.splitlines()
    if line.startswith('+') and not line.startswith('+++')
)
assert not re.search(
    r'(?i)cargo\s+publish|gh\s+release\s+create|gh\s+workflow\s+run|'
    r'git\s+(?:tag|push)|workflow_dispatch|github\.com/[^ ]+/releases/',
    added,
)
assert not re.search(r'(?i)global\s+default\s+(is|becomes|should\s+be)|production\s+winner', added)
for path in paths:
    text = path.read_text(encoding='utf-8')
    all_links = re.findall(r'\[[^]]+\]\(([^)]+)\)', text)
    for target in all_links:
        target_path = target.split('#', 1)[0]
        if target_path.startswith(('http://', 'https://', 'mailto:')):
            continue
        assert (path.parent / target_path).resolve().is_file(), (path, target)
print('relative_links_and_release_boundary=pass')
PY
BASELINE_REF=26b42454dbaee1b7a9a507f0a399df3c464a4025
allowed_paths=$(mktemp)
trap 'rm -f "${allowed_paths:-}"' EXIT
cat > "$allowed_paths" <<'EOF'
README.md
README.ko.md
WIP.md
benchmark/serialization-benchmark/README.md
benchmark/serialization-benchmark/README.ko.md
docs/benchmark/serde-cross-repo-fixtures-v1.jsonl
docs/benchmark/serde-cross-repo-fixtures-manifest.csv
docs/benchmark/serde-cross-repo-scenario-matrix.csv
docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md
docs/superpowers/plans/2026-12-20-issue-120-serde-fixture-matrix-plan.md
docs/superpowers/plans/2026-12-20-issue-120-serde-fixture-matrix-plan-ko.md
docs/review/2026-12-20-issue-120-serde-fixture-matrix-step-2r.md
docs/review/2026-12-20-issue-120-serde-fixture-matrix-step-3r.md
EOF
{ git diff --name-only "$BASELINE_REF" HEAD; git status --porcelain=v1 | sed -E 's/^.. //' ; } \
  | sort -u | while IFS= read -r changed_path; do grep -Fxq "$changed_path" "$allowed_paths" || { echo "unexpected changed path: $changed_path" >&2; exit 1; }; done
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo doc --workspace --no-deps --locked
```

Expected result: all commands exit `0`; the README links resolve to repository-relative paths, the changed lines contain no publication command/release URL or unsupported winner/default claim, and no Rust source, Cargo manifest, or historical benchmark artifact is modified.

- [ ] **Step 4: Commit the issue-scoped change.**

Use a Lore-compliant Korean intent line and trailers. The commit must explain that the shared contract is being fixed before runner/report work, record the immutable-baseline constraint, reject extending the old TSV, state high confidence and narrow scope, name the validation commands, and record that no benchmark execution or external publication occurred.

## 승인 기준 추적성 (Acceptance-criteria traceability)

| Approved criterion | Plan task | Evidence command or artifact |
|---|---|---|
| Seven families plus schema-evolution v1/v2 | Task 1 | JSONL validator prints nine records and checks complete values |
| Per-record checksum, size, equality policy | Task 2 | Manifest row count and SHA-256 recomputation |
| Scenario and Rust/Go/JVM mapping status | Task 3 | 150-row matrix enum, scope, truth-table, and #121 matrix-ID validator |
| Result schema and stage metrics | Task 3, Task 4 | README links to approved result schema; #121 handoff fixes 870 expected rows and exact stage-sum timing |
| Metadata, fingerprints, three repetitions, 16 MiB limits | Task 4 | README/WIP contract boundary and approved design link |
| Failure/trust/compatibility separation | Task 3, Task 4 | Matrix policy rows and README caveats |
| Atomic completion and rejected-artifact policy | Task 4 | README/WIP handoff requires redaction status and fail-closed secret scan, repository-relative paths, hash/row checks, atomic `COMPLETED.json`, rejected retention, durable locator/hash, and no markerless or local-only public links |
| Four reader-facing documentation surfaces and WIP order | Task 4 | `rg` link/order check |
| #121 implementation mapping | Task 5 | Plan itself maps strict canonicalizer, validator, hostile-input/resource gates, baseline blob check, smoke, and artifact ownership |
| Cross-language typed conformance | Task 4 handoff | Rust/Go/JVM typed test files and exact commands emit nine-fixture `conformance.json` with both hashes, logical-equality evidence, and all four schema-policy truth-table outcomes |
| No production or sibling changes | Scope map, Task 5 | baseline diff plus `git status`/diff review |

## 롤백 및 handoff

If validation fails, keep the issue worktree intact, record `PRE_REPAIR_SHA=$(git rev-parse HEAD)` before any repair in the recovery bundle, repair only the failing contract artifact, and rerun the affected validator and Step 3-R lane. If the change must be abandoned after an explicit branch-owner decision, pass that recorded SHA as `PRE_REPAIR_SHA`; do not recompute it in the rollback shell. The rollback captures both dirty and committed state, preserves any dirty state in an explicit recovery stash, and then reverts the complete issue-scoped range from the pinned baseline:

```bash
set -euo pipefail
BASELINE_REF=26b42454dbaee1b7a9a507f0a399df3c464a4025
: "${PRE_REPAIR_SHA:?set PRE_REPAIR_SHA to the SHA recorded before repair}"
TARGET_HEAD=$(git rev-parse HEAD)
git merge-base --is-ancestor "$PRE_REPAIR_SHA" "$TARGET_HEAD"
git merge-base --is-ancestor "$BASELINE_REF" "$TARGET_HEAD"
RECOVERY_DIR=$(mktemp -d /tmp/issue-120-fixture-matrix-recovery.XXXXXX)
printf '%s\n' "$PRE_REPAIR_SHA" > "$RECOVERY_DIR/pre-repair-sha.txt"
printf '%s\n' "$TARGET_HEAD" > "$RECOVERY_DIR/target-head.txt"
git diff --binary > "$RECOVERY_DIR/unstaged.patch"
git diff --binary --cached > "$RECOVERY_DIR/staged.patch"
git ls-files --others --exclude-standard -z | tar --null --files-from=- --create --gzip --file="$RECOVERY_DIR/untracked.tar.gz"
git status --short > "$RECOVERY_DIR/status.txt"
ALLOWED_PATHS=$(mktemp)
trap 'rm -f "${ALLOWED_PATHS:-}"' EXIT
printf '%s\n' \
  README.md README.ko.md WIP.md \
  benchmark/serialization-benchmark/README.md \
  benchmark/serialization-benchmark/README.ko.md \
  docs/benchmark/serde-cross-repo-fixtures-v1.jsonl \
  docs/benchmark/serde-cross-repo-fixtures-manifest.csv \
  docs/benchmark/serde-cross-repo-scenario-matrix.csv \
  docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md \
  docs/superpowers/plans/2026-12-20-issue-120-serde-fixture-matrix-plan.md \
  docs/superpowers/plans/2026-12-20-issue-120-serde-fixture-matrix-plan-ko.md \
  docs/review/2026-12-20-issue-120-serde-fixture-matrix-step-2r.md \
  docs/review/2026-12-20-issue-120-serde-fixture-matrix-step-3r.md > "$ALLOWED_PATHS"
git diff --name-only "$BASELINE_REF" "$TARGET_HEAD" \
  | while IFS= read -r changed_path; do grep -Fxq "$changed_path" "$ALLOWED_PATHS" || { echo "unexpected issue path: $changed_path" >&2; exit 1; }; done
{ git diff --name-only; git diff --cached --name-only; git ls-files --others --exclude-standard; } \
  | sort -u \
  | while IFS= read -r changed_path; do grep -Fxq "$changed_path" "$ALLOWED_PATHS" || { echo "unexpected dirty path: $changed_path" >&2; exit 1; }; done
if test -n "$(git status --porcelain)"; then
  git stash push --include-untracked -m "issue-120 rollback recovery $TARGET_HEAD"
  git rev-parse --verify refs/stash > "$RECOVERY_DIR/stash-ref.txt"
else
  printf '%s\n' none > "$RECOVERY_DIR/stash-ref.txt"
fi
(cd "$RECOVERY_DIR" && shasum -a 256 pre-repair-sha.txt target-head.txt unstaged.patch staged.patch untracked.tar.gz status.txt stash-ref.txt > bundle.sha256)
test -s "$RECOVERY_DIR/bundle.sha256"
test "$(git rev-parse HEAD)" = "$TARGET_HEAD"
test -z "$(git status --porcelain)"
git revert --no-edit "$BASELINE_REF..$TARGET_HEAD"
```

After the revert, rerun the baseline blob comparison, JSONL/manifest validator, matrix validator, and link/release-boundary checks. Leave the recovery directory and its hash bundle available for restoration. Leave the 0.5.0 baseline and unrelated worktrees untouched. The completed plan hands #121 a strict JSONL source, record and manifest hashes, a 150-row matrix contract, hostile-input/resource policies, exact README links, and explicit release boundary; it does not authorize implementation, publication, tagging, or GitHub Release creation.
