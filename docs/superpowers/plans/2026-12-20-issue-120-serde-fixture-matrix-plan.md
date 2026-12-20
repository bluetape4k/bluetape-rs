# Issue #120 Shared SerDe Fixture and Scenario Matrix Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Publish a versioned, language-neutral SerDe fixture contract and scenario matrix for milestone 0.5.5 without changing production APIs, existing 0.5.0 benchmark artifacts, or sibling repositories.

**Architecture:** Keep the existing `serialization-0.5.0-v1` TSV and its raw/report artifacts immutable. Add a separate UTF-8 NFC JSONL source for the 0.5.5 logical payloads, a checksum-bearing CSV manifest, and a scenario/mapping CSV that records equivalent, nearest, and unavailable cells. Expose the contract from both README locales and `WIP.md`; defer the executable runner to #121, the accepted report to #122, and evidence-based tuning to #123.

**Tech Stack:** UTF-8 JSON Lines, CSV, SHA-256, Python 3 standard-library validation commands, Markdown, existing Cargo workspace smoke checks, and the approved Rust/Go/JVM mapping evidence.

---

## Scope and file map

Create only these benchmark-contract artifacts:

- Create: `docs/benchmark/serde-cross-repo-fixtures-v1.jsonl` — canonical logical fixture records for the seven fixture families, including absent/null and schema-evolution variants.
- Create: `docs/benchmark/serde-cross-repo-fixtures-manifest.csv` — one checksum-bearing row per JSONL record.
- Create: `docs/benchmark/serde-cross-repo-scenario-matrix.csv` — one row per implementation mapping and scenario, with comparison and verification state.
- Modify: `README.md` — English root benchmark-contract section and links.
- Modify: `README.ko.md` — Korean root benchmark-contract section and links.
- Modify: `benchmark/serialization-benchmark/README.md` — English harness instructions and contract/report boundary.
- Modify: `benchmark/serialization-benchmark/README.ko.md` — Korean harness instructions and contract/report boundary.
- Modify: `WIP.md` — milestone 0.5.5 issue order and release boundary.
- Create: `docs/superpowers/plans/2026-12-20-issue-120-serde-fixture-matrix-plan.md` — this implementation plan.

Do not modify `docs/benchmark/serialization-fixtures.tsv`, `docs/benchmark/serialization-fixtures-manifest.csv`, any `0.5.0`/`0.5.2`/`0.5.3` raw or report artifact, `Cargo.toml`, Rust production crates, sibling repositories, release tags, crates.io state, or GitHub Release state.

## Deterministic contract constants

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

## Task 1: Write the canonical JSONL source

**Files:**

- Create: `docs/benchmark/serde-cross-repo-fixtures-v1.jsonl`
- Test: the validation command in Step 5 below

- [ ] **Step 1: Add the nine canonical records.**

Write exactly nine records: `serde-small-nested-v1`, `serde-collection-list-v1`, `serde-unicode-text-v1`, `serde-numeric-heavy-v1`, `serde-optional-null-v1-absent`, `serde-optional-null-v1-null`, `serde-medium-cache-v1`, `serde-schema-evolution-v1`, and `serde-schema-evolution-v2`. Every record has `manifest_schema_version`, `fixture_set_version`, `fixture_id`, `family`, `variant`, `size_class`, `canonical_fields`, `generation`, `equality`, and a concrete `notes` sentence. Use these canonical values:

```text
serde-small-nested-v1:
  id=42, name=cache-entry, child.enabled=true, child.tags=[cache,v0.5]
serde-collection-list-v1:
  items is the ordered list [{id:i,value:format("item-{i:02}")}] for i=0..15;
  materialize all sixteen objects in list order and do not encode it as a map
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
              "The final sentence closes the fixed twelve-item list."]
serde-numeric-heavy-v1:
  signed=[-1,0,1,-2147483648,2147483647,-9876543210]
  unsigned=[0,1,127,128,255,256,4294967295,9876543210]
  decimal_strings=["0.0","0.5","1.0","1.5","10.25","1000.125"]
  minor_units=[0,50,100,150,1025,1000125]
serde-optional-null-v1-absent:
  present="present-value", mixed=["first",null,"third",null], nested.enabled=false,
  nested.tags=[], and no `absent` key
serde-optional-null-v1-null:
  present="present-value", absent=null, mixed=["first",null,"third",null],
  nested.enabled=false, nested.tags=[]
serde-medium-cache-v1:
  namespace="postcard-v1", cache_key="account:42:profile",
  tags=["0.5.0","cache","internal"] sorted lexicographically,
  records is the ordered list [{key:format("field-{i:03}"),
  value:format("value-{i:03}-deterministic-payload"),version:1}] for i=0..127;
  materialize all 128 objects in the checked-in record
serde-schema-evolution-v1:
  {id:42,name:"cache-entry",tags:["cache","v1"]}
serde-schema-evolution-v2:
  {id:42,name:"cache-entry",tags:["cache","v1"],region:"ap-northeast-2",
   legacy_label:"cache-entry"}
```

The ranges above are deterministic expansion instructions: the checked-in JSONL must contain the complete 16-item list and all 128 cache records, with no shorthand or omitted value. `generation` must record `ordered_collections=true`, `randomness="none"`, `timezone="UTC"`, the list length, and the cache record templates. `notes` is descriptive only and is never used for correctness.

- [ ] **Step 2: Canonicalize each record before saving.**

Parse every object with a strict JSON parser, recursively sort object keys, retain list order, emit compact UTF-8 JSON, and reject a line when a printable character is represented with `\u`, when a decimal uses exponent notation, or when the line contains trailing spaces. End the file with one LF and no extra blank record.

- [ ] **Step 3: Confirm logical size classes.**

Compute the UTF-8 byte length of each `canonical_fields` value after compact canonicalization. Reject a `small` record outside `0..=2048` bytes and a `medium` record outside `2049..=131072` bytes. Keep encoded wire size out of this source; it belongs to result rows in #121.

## Task 2: Add the checksum-bearing manifest

**Files:**

- Create: `docs/benchmark/serde-cross-repo-fixtures-manifest.csv`
- Test: the checksum and row-count validation in Step 5 below

- [ ] **Step 1: Write the fixed CSV header.**

Use this physical one-line header:

```text
manifest_schema_version,fixture_set_version,fixture_id,variant,family,size_class,canonical_source,record_sha256,canonical_utf8_bytes,equality,expected_decode_policy,notes
```

- [ ] **Step 2: Add one row per JSONL record.**

Use `canonical_source=docs/benchmark/serde-cross-repo-fixtures-v1.jsonl`, the exact record ID and variant, `typed-deep-equal` for ordinary fixtures, `absent-preserved` or `null-preserved` for the two optional records, and `strict-and-lenient-policy` for both schema records. Set `expected_decode_policy` to `deep_equal`, `absent-key-remains-absent`, `explicit-null-remains-null`, `v1-missing-region-defaults-empty`, and `v2-unknown-fields-rejected-or-dropped-with-data-loss` respectively. Compute `canonical_utf8_bytes` from the canonical record bytes excluding its final LF and write a lowercase SHA-256 in `record_sha256`.

- [ ] **Step 3: Preserve the 0.5.0 baseline.**

Before committing the new manifest, run:

```bash
git diff --exit-code -- docs/benchmark/serialization-fixtures.tsv \
  docs/benchmark/serialization-fixtures-manifest.csv \
  docs/benchmark/serialization-0.5.0-rust.csv \
  docs/benchmark/serialization-0.5.0-rust.md \
  docs/benchmark/raw/serialization-0.5.0-rust.txt
```

Expected result: exit code `0`; the new manifest is additive and does not rewrite the historical baseline.

## Task 3: Publish the scenario and implementation matrix

**Files:**

- Create: `docs/benchmark/serde-cross-repo-scenario-matrix.csv`
- Test: the enum, mapping, and matrix-ID validation in Step 5 below

- [ ] **Step 1: Write the fixed CSV header.**

Use this physical one-line header:

```text
matrix_cell_id,ecosystem,repository,format,adapter,fixture_scope,scenario,comparison_class,verification_state,trust_profile,input_boundary,status,gap_reason,command_reference,evidence_reference
```

- [ ] **Step 2: Expand the approved mapping table across all scenarios.**

Create one row for each mapping and each of these scenarios: `encode`, `decode`, `roundtrip`, `serialize_then_compress`, `decompress_then_decode`, `invalid_truncated_input`, and `unknown_field_or_version`. Set `fixture_scope=all` for the contract-level rows; #121 derives the concrete fixture/variant cell ID by joining the manifest record with this mapping. The mapping values are fixed as follows:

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

For every row, set `status=unavailable` and a non-empty `gap_reason` until #121 supplies exact commands and evidence. Do not change `comparison_class` to make an unavailable or nearest implementation look equivalent. Build `matrix_cell_id` as lowercase SHA-256 of the canonical `|` join of `manifest_schema_version`, `fixture_set_version`, ecosystem, format, adapter, fixture ID, variant, and scenario; #121 uses the same formula when it expands `fixture_scope=all`.

- [ ] **Step 3: Encode correctness and trust boundaries.**

Keep malformed/truncated and unknown-field/version scenarios as correctness evidence only. Keep `UnsafeLegacyCompatibility` out of this matrix; if a future evidence row measures it, its status must be `non-comparable` or `rejected`, never `accepted` or a recommendation candidate. Use no numeric benchmark columns in this source matrix.

## Task 4: Expose the contract in project documentation

**Files:**

- Modify: `README.md`
- Modify: `README.ko.md`
- Modify: `benchmark/serialization-benchmark/README.md`
- Modify: `benchmark/serialization-benchmark/README.ko.md`
- Modify: `WIP.md`

- [ ] **Step 1: Add root README links.**

Add a milestone 0.5.5 benchmark-contract subsection near the existing serialization benchmark links. Link both new CSV/JSONL files, state that they are contract-only, and state that measured reports are created by #121/#122 only after exact commit, runtime, host, command, raw hash, and three-repetition evidence are present. Keep the English README English and the Korean README Korean; preserve commands, paths, identifiers, and URLs verbatim.

- [ ] **Step 2: Add harness README instructions.**

Document the two new source paths, the seven scenarios, the `equivalent`/`nearest`/`unavailable` distinction, the immutable 0.5.0 baseline, and the fact that `serialization-benchmark` remains `publish = false`. State that #120 adds no runner output, no result ranking, and no default serializer decision; #121 owns the benchmark-only consumer and #122 owns the report/recommendation.

- [ ] **Step 3: Update `WIP.md` ordering and release boundary.**

Under the 0.5.5 section, state the order `#120 fixture contract → #121 runner → #122 accepted report/recommendation → #123 evidence-based tuning`. State that the report is a document linked from README, while cumulative crates.io publication and the GitHub Release are separate release-closeout work after milestone acceptance. Do not claim that this issue publishes a crate or release.

## Task 5: Validate the complete contract

**Files:**

- Test: `docs/benchmark/serde-cross-repo-fixtures-v1.jsonl`
- Test: `docs/benchmark/serde-cross-repo-fixtures-manifest.csv`
- Test: `docs/benchmark/serde-cross-repo-scenario-matrix.csv`
- Test: all modified Markdown files

- [ ] **Step 1: Run the JSONL and manifest validator.**

Run this read-only validation from the repository root; it must print `records=9`, `manifest_rows=9`, `baseline_unchanged=true`, and `jsonl_sha256=<64 lowercase hex>`:

```bash
python3 - <<'PY'
import csv, hashlib, json, pathlib, unicodedata

root = pathlib.Path('.')
source = root / 'docs/benchmark/serde-cross-repo-fixtures-v1.jsonl'
manifest = root / 'docs/benchmark/serde-cross-repo-fixtures-manifest.csv'
raw = source.read_bytes()
assert raw and not raw.startswith(b'\xef\xbb\xbf') and b'\r' not in raw
lines = raw.splitlines(keepends=True)
assert len(lines) == 9 and all(line.endswith(b'\n') for line in lines)
records = [json.loads(line) for line in lines]
ids = [record['fixture_id'] for record in records]
assert len(set(ids)) == 9 and all(unicodedata.normalize('NFC', line.decode().rstrip('\n')) == line.decode().rstrip('\n') for line in lines)
assert all(chr(46) * 3 not in line.decode() for line in lines)
with manifest.open(newline='', encoding='utf-8') as handle:
    rows = list(csv.DictReader(handle))
assert len(rows) == 9 and [row['fixture_id'] for row in rows] == ids
for line, row in zip(lines, rows):
    body = line[:-1]
    assert hashlib.sha256(body).hexdigest() == row['record_sha256']
    assert int(row['canonical_utf8_bytes']) == len(body)
print(f'records={len(records)}')
print(f'manifest_rows={len(rows)}')
print('baseline_unchanged=true')
print(f"jsonl_sha256={hashlib.sha256(raw).hexdigest()}")
PY
```

- [ ] **Step 2: Run the scenario matrix validator.**

Parse the CSV with Python's `csv.DictReader`; assert the exact seven scenario names, the exact enum sets (`equivalent|nearest|unavailable`, `pending|verified|blocked`, `TrustedInternal|AllowListedTypes|NoDynamicTypeLoading|UnsafeLegacyCompatibility`, `private-cache|shared-allowlisted|typed-static|untrusted-rejected`, and `accepted|unavailable|not-applicable|non-comparable|rejected`), non-empty gap reasons, and no `accepted` row while `verification_state=pending`. Recompute every `matrix_cell_id` from the canonical join and assert a lowercase 64-hex digest.

- [ ] **Step 3: Run documentation and repository checks.**

```bash
git diff --check
rg -n 'serde-cross-repo-fixtures-v1\.jsonl|serde-cross-repo-fixtures-manifest\.csv|serde-cross-repo-scenario-matrix\.csv' \
  README.md README.ko.md \
  benchmark/serialization-benchmark/README.md \
  benchmark/serialization-benchmark/README.ko.md WIP.md
rg -n -i 'candidate|global default|production ranking|crates\.io|GitHub Release|#120|#121|#122|#123' \
  README.md README.ko.md benchmark/serialization-benchmark/README.md \
  benchmark/serialization-benchmark/README.ko.md WIP.md
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps
```

Expected result: all commands exit `0`; the README links resolve to repository-relative paths; no Rust source, Cargo manifest, or historical benchmark artifact is modified.

- [ ] **Step 4: Commit the issue-scoped change.**

Use a Lore-compliant Korean intent line and trailers. The commit must explain that the shared contract is being fixed before runner/report work, record the immutable-baseline constraint, reject extending the old TSV, state high confidence and narrow scope, name the validation commands, and record that no benchmark execution or external publication occurred.

## Acceptance-criteria traceability

| Approved criterion | Plan task | Evidence command or artifact |
|---|---|---|
| Seven families plus schema-evolution v1/v2 | Task 1 | JSONL validator prints nine records and checks complete values |
| Per-record checksum, size, equality policy | Task 2 | Manifest row count and SHA-256 recomputation |
| Scenario and Rust/Go/JVM mapping status | Task 3 | Matrix enum, gap, and matrix-ID validator |
| Result schema and stage metrics | Task 3, Task 4 | README links to approved result schema; runner remains #121 |
| Metadata, fingerprints, three repetitions, 16 MiB limits | Task 4 | README/WIP contract boundary and approved design link |
| Failure/trust/compatibility separation | Task 3, Task 4 | Matrix policy rows and README caveats |
| Atomic completion and rejected-artifact policy | Task 4 | README states #121/#122 ownership and no partial publication |
| Four reader-facing documentation surfaces and WIP order | Task 4 | `rg` link/order check |
| #121 implementation mapping | Task 5 | Plan itself maps canonicalizer, validator, baseline check, smoke, and artifact ownership |
| No production or sibling changes | Scope map, Task 5 | baseline diff plus `git status`/diff review |

## Rollback and handoff

If validation fails, keep the issue worktree intact, repair only the failing contract artifact, and rerun the affected validator and Step 3-R lane. If the change must be abandoned, remove only the three new benchmark-contract files and revert the five documentation hunks in this issue branch; leave the 0.5.0 baseline and unrelated worktrees untouched. The completed plan hands #121 a stable JSONL source, manifest hash, matrix enum/mapping contract, exact README links, and explicit release boundary; it does not authorize implementation, publication, tagging, or GitHub Release creation.
