# Issue #121 Cross-Repository SerDe Benchmark Runner Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Consume the approved #120 fixture, manifest, and scenario matrix contract from an issue-scoped Rust worktree and produce a reproducible, benchmark-only cross-repository runner for Rust, Go, and JVM comparisons without changing production APIs or legacy 0.5.x artifacts.

**Architecture:** Preserve the existing `serialization-benchmark` runner and its 0.5.0 artifacts. Add a `cross_repo` module family with strict contract parsing, typed adapters, stage measurement, and an atomic artifact writer. A public `--contract-smoke --output-dir` command launches the selected Rust mapping worker three times and writes the approved result schema as 174 physical rows (`repetition_index=1..3`), with `result_rows=58` explicitly meaning logical rows per repetition and `raw_result_rows=174` meaning all three bodies. The approved 15-mapping accounting remains explicit: five Rust mapping rows are 290 rows per producer/repetition, all three producer scopes are 870 rows per repetition, and three repetitions are 2,610 theoretical expanded rows. Go/JVM commands are attempted only from verified sibling paths and remain blocked evidence when unavailable. The smoke command publishes only the deterministic contract summary; it does not rank serializers or make a release recommendation.

**Tech Stack:** Rust 2024, existing Cargo workspace, `serde_json` (benchmark-only), `sha2`, `unicode-normalization`, existing `bluetape-rs-compression` zstd adapter, CSV/JSONL, monotonic `Instant`, Python standard-library artifact assertions, and the checked-in #120 contract files.

## 진행 상태 (2026-12-20)

Task 1~7 구현과 targeted/workspace 검증은 완료했습니다. 현재 Task 8에서
최신 exact head 기준 full quality ladder와 Step 6-R 독립 review를 진행 중이며,
PR 생성·merge·publish는 별도 권한이 없어 수행하지 않습니다.

## 사용자용 요약

이번 계획은 #120에서 고정한 fixture와 matrix를 실제 runner가 소비하도록 연결한다.
기존 0.5.0 benchmark path와 production crate는 그대로 두고, `--contract-smoke`가
선택한 Rust mapping을 세 개의 독립 repetition process로 실행해 동일한 logical
rows와 raw artifact를 남긴다. Go/JVM은 verified sibling path에서 exact command를
시도하고, 없으면 blocker evidence만 남긴다. 결과는 재현 가능한 증적이지 자동
승자 판정이 아니며, #122의
accepted report가 되기 전에는 README나 release 근거로 승격하지 않는다.

## 범위와 불변 경계

Create or modify only the following benchmark-scoped paths:

- Create: `benchmark/serialization-benchmark/src/cross_repo/mod.rs`
- Create: `benchmark/serialization-benchmark/src/cross_repo/contract.rs`
- Create: `benchmark/serialization-benchmark/src/cross_repo/fixtures.rs`
- Create: `benchmark/serialization-benchmark/src/cross_repo/adapter.rs`
- Create: `benchmark/serialization-benchmark/src/cross_repo/measurement.rs`
- Create: `benchmark/serialization-benchmark/src/cross_repo/artifact.rs`
- Create: `benchmark/serialization-benchmark/src/cross_repo/output.rs`
- Modify: `benchmark/serialization-benchmark/src/lib.rs` and `src/main.rs` only to expose the additive command path.
- Modify: `benchmark/serialization-benchmark/Cargo.toml` only for benchmark-only direct dependencies.
- Modify: `Cargo.lock` only to record the benchmark-only dependency graph required by the locked build.
- Create: `benchmark/serialization-benchmark/tests/serde_cross_repo_contract.rs`.
- Modify: `README.md`, `README.ko.md`, `benchmark/serialization-benchmark/README.md`, `benchmark/serialization-benchmark/README.ko.md`, and `WIP.md` with runner instructions and evidence boundaries.
- Create: `docs/superpowers/reviews/2026-12-20-issue-121-step-3r.md` and later `docs/superpowers/reviews/2026-12-20-issue-121-step-6r.md`.

Do not modify production crates, default features, existing six-fixture constructors,
the 0.5.0/0.5.2/0.5.3 raw or report artifacts, sibling repositories, release tags,
crates.io state, or GitHub Release state. Do not implement Apache Fory in this
milestone; its matrix cell remains blocked/unavailable.

## 고정된 실행 계약

```text
fixture_set_version = serialization-cross-repo-0.5.5-v1
manifest_schema_version = 1.0
result_schema_version = serialization-benchmark-0.5.5-v1
max_input_bytes = 16777216
max_decompressed_bytes = 16777216
repetitions = 3
mapping_rows_per_repetition = 58
raw_rows_per_concrete_mapping = 174
producer_rows_per_repetition = 290
all_producers_rows_per_repetition = 870
expanded_rows_all_producers_three_repetitions = 2610
compression = zstd 0.13.3 / zstd-sys 2.0.16+zstd.1.5.7, level 3, bulk
```

The runner must reject an unknown major manifest version, accept only documented
additive minor fields, reject duplicate JSON keys, `NaN`, `Infinity`, non-NFC text,
unknown fixture IDs, over-limit payloads, absolute home paths, and credential-like
values. It must preserve absent versus explicit null and keep correctness-only
scenarios free of timing fields. `total_ns` must equal the exact sum of timed stage
intervals from one monotonic timing boundary. No ranking, recommendation, or release
claim is emitted by this command.

## Task 1: benchmark-only dependency boundary and module scaffold

**Files:** `benchmark/serialization-benchmark/Cargo.toml`, `src/lib.rs`, `src/cross_repo/mod.rs`, integration test file.

- [x] Before editing dependencies, run `mkdir -p target` and capture `cargo metadata --locked --format-version 1 > target/issue-121-baseline-metadata.json` on the clean stacked #120 base; retain this file as the immutable baseline for the dependency-edge comparison.
- [x] Add only direct benchmark dependencies required by the approved design: `serde_json`, `sha2`, `unicode-normalization`, and the existing zstd-enabled `bluetape-rs-compression` adapter. Update `Cargo.lock` for the new direct graph and keep all of these dependencies out of production crates and default features.
- [x] Declare `cross_repo` additively and leave the legacy `Options::parse`/`run` path behavior and artifact names unchanged.
- [x] Create the integration-test module with one placeholder contract smoke test that fails for the missing runner, then use it to drive subsequent tasks.
- [x] Verify `cargo test -p serialization-benchmark --locked --test serde_cross_repo_contract` initially fails for the expected missing command only; do not mask unrelated compile failures.
- [x] Commit with Lore trailers: Korean intent line, `Constraint`, `Rejected`, `Confidence`, `Scope-risk`, `Directive`, `Tested`, and `Not-tested`.

## Task 2: strict contract, manifest, matrix, and canonical hash validation

**Files:** `src/cross_repo/contract.rs`, `src/cross_repo/fixtures.rs`, integration tests.

- [x] Parse the checked-in #120 JSONL with duplicate-key rejection, non-finite-number rejection, UTF-8 NFC validation, compact canonical re-serialization, and exact nine-record/allowlist checks.
- [x] Parse the manifest and matrix with fixed headers, exact row counts (9 and 150), lowercase SHA-256 validation, repository-relative references, enum cross-field invariants, and separate manifest-file versus fixture-source hashes.
- [x] Compute `matrix_cell_id` as the lowercase SHA-256 of the canonical `|` join of fixture-set version, ecosystem, format, adapter label, fixture ID, variant, and base scenario; keep schema policy identity in the result `direction` token.
- [x] Enforce typed absent/null and schema-evolution policies, five timed scenarios plus `invalid_truncated_input` and `unknown_field_or_version`, four correctness-only policy rows, and `len-1`, `floor(len/2)`, zero-offset, and zero-length truncation cases without timing metrics.
- [x] Add tests for duplicate keys, `NaN`/`Infinity`, non-NFC input, unknown major versions, over-limit input, hash mismatch, malformed references, and all row/cardinality invariants.
- [x] Run `cargo test -p serialization-benchmark --locked --test serde_cross_repo_contract -- --nocapture` and commit the validator as an isolated Lore decision.
- [x] Verify `cargo metadata --locked --no-deps` and a dependency-graph assertion that no new benchmark-only dependency is reachable from a production crate or default feature.
- [x] Materialize the graph assertion after the dependency edit with `cargo metadata --locked --format-version 1 > target/issue-121-metadata.json`. The Python check compares workspace direct dependency edges as `current - target/issue-121-baseline-metadata.json`, requires every newly introduced direct edge to be owned only by `serialization-benchmark`, permits pre-existing shared edges such as `serde_json` or `bluetape-rs-compression`, and proves the default feature graph does not newly enable them; print `benchmark_dependency_isolation=pass`.

## Task 3: typed Rust adapters and conformance outcomes

**Files:** `src/cross_repo/adapter.rs`, `src/cross_repo/fixtures.rs`, integration tests.

- [x] Implement one concrete adapter selection per process batch for `postcard`, `json`, `protobuf`, and `avro`; record the concrete selection separately from the source matrix adapter-family label.
- [x] Reuse existing Rust serializer contracts and typed fixture constructors; do not add production APIs or silently substitute a different serializer.
- [x] Emit the exact #120 `conformance.json` top-level object (`schema_version`, `ecosystem`, `run_id`, `fixture_source_sha256`, `manifest_sha256`, `fixtures`) with nine typed fixture objects and the four schema-policy truth-table outcomes under the caller-provided repository-relative output directory.
- [x] Emit conformance rows for equivalent Rust mappings and explicit blocked/unavailable rows for Go/JVM/Fory when a local executable or owned adapter is absent. Never synthesize a successful sibling result.
- [x] Record exact conformance commands and output contract: Rust `cargo test -p serialization-benchmark --locked --test serde_cross_repo_contract -- --nocapture`, Go `go test ./serialization -run '^TestCrossRepoSerdeContract$' -count=1`, and JVM `./gradlew :serializer-benchmark:test --tests io.bluetape4k.benchmark.serializer.CrossRepoSerdeContractTest`; a successful command prints `conformance=pass`, `fixtures=9`, `typed_mappings=9`, and `logical_equality=pass`.
- [x] Verify feature paths independently:
  `cargo test -p serialization-benchmark --locked --features postcard --lib`,
  `cargo test -p serialization-benchmark --locked --features json --lib`,
  `cargo test -p serialization-benchmark --locked --features protobuf --lib`, and
  `cargo test -p serialization-benchmark --locked --features avro --lib`.
- [x] Add tests that fail on adapter-family/concrete-selection mismatch, unknown fixture mapping, attempted Fory selection, and any `adapter_selection` change across the three repetitions in one `comparison_batch_id`; such a batch is rejected and never aggregated.
- [x] Commit typed adapter and conformance behavior with the same Lore trailers.

## Task 4: bounded stage measurement and result-row construction

**Files:** `src/cross_repo/measurement.rs`, `src/cross_repo/output.rs`, integration tests.

- [x] Implement the five timed scenarios (`encode`, `decode`, `roundtrip`, `serialize_then_compress`, `decompress_then_decode`) with one monotonic timer per stage and derive `total_ns` from the same intervals.
- [x] Leave `invalid_truncated_input` and `unknown_field_or_version` as correctness-only rows with empty timing/numeric fields; fail closed before timing on malformed or over-limit data.
- [x] Apply zstd bulk compression at level 3 only, record compressor/version/level, and mark a run non-comparable if the pinned compressor fingerprint differs.
- [x] Generate the approved result header, provenance fields, `matrix_cell_id`, repetition index, row counts, allocation/GC notes, correctness state, timing provenance, and raw body hash without absolute paths or secrets.
- [x] Require metadata fields `runtime`, `toolchain`, `dependency_lock`, `timestamp_utc`, `feature_set`, `implementation`, `scenario`, and sanitized `environment_names` in addition to exact commit, host/runtime fingerprint, command, warmup/iterations, raw path, and retention fields.
- [x] Test exact stage-sum equality, five timed plus two correctness-only scenarios, 16 MiB limits, three repetitions, 58 rows per concrete mapping/repetition, and the separate 290/870/2610 expanded-accounting fields.
- [x] Commit measurement/output behavior independently.

## Task 5: atomic artifact lifecycle, redaction, and quarantine

**Files:** `src/cross_repo/artifact.rs`, `src/cross_repo/output.rs`, integration tests.

- [x] Create repository-relative run directories with `create_new` semantics and a unique batch/run/repetition identity; write into a staging directory and atomically rename `COMPLETED.json` last.
- [x] Keep each result CSV row's `raw_output_path` pointed at its immutable measurement-body bytes and its `raw_sha256` over exactly those bytes; store the three corresponding path/hash pairs in the batch `repetitions` array and write metadata, result CSV, raw bodies, and marker with deterministic relative paths.
- [x] Scan values, environment-variable names, command arguments, and paths for token/password/credential-like values and absolute home paths. On a match, retain the raw body only in a mode-0700 quarantine directory, record `quarantine_expires_at_utc` exactly 24 hours after detection, reason, and replacement run ID, set `status=rejected` and `artifact_state=rejected`, and forbid a completion marker, durable retention, or report link.
- [x] At startup scan the quarantine root, delete expired raw bodies, and record only sanitized `quarantine_deleted_at_utc`, reason, and replacement-run evidence. Record `retention_state=repository-commit|release-asset|local-only`, immutable locator, copied flag, and body hash only for non-secret artifacts.
- [x] Assert `result_rows=58`, `raw_result_rows=174`, three repetition bodies with exactly 58 rows each, every repetition path resolving repository-relatively, and every row path/hash matching its corresponding repetition object and immutable body bytes.
- [x] Write a batch-level `repetitions` array with exactly three objects (`run_id`, `repetition_index=1|2|3`, `raw_output_path`, `raw_sha256`, `result_rows=58`, `adapter_selection`, and bounded timestamps); require every result row's path/hash to match its repetition object and reject a batch with a missing, duplicate, or mismatched object.
- [x] Write one repetition `metadata.json`/`COMPLETED.json` envelope per body with the #120 singular `repetition_index`, `raw_output_path`, and `raw_sha256` fields; the batch envelope cross-checks those three files through its `repetitions` array before accepting the batch marker.
- [x] Test marker-last ordering, marker immutability, partial-write recovery, duplicate run rejection, redaction clean/rejected states, quarantine permissions, and accepted/rejected lifecycle transitions.
- [x] Commit the artifact lifecycle as a separate Lore decision.

## Task 6: public smoke command and three-repetition orchestration

**Files:** `src/main.rs`, `src/lib.rs`, `src/cross_repo/output.rs`, `src/cross_repo/artifact.rs`, integration tests.

- [x] Add `--contract-smoke --output-dir <path>` as an additive public command and an internal `--contract-worker` path. The public command executes the selected Rust mapping as an independent worker; sibling Go/JVM commands are recorded only when their repository/tool paths are verified, and missing tools produce blocked evidence rather than synthetic rows.
- [x] Keep missing Go/JVM tools as explicit blocked/unavailable rows with exact command references, not synthetic passes. The Rust worker remains executable in each enabled feature batch.
- [x] Emit the deterministic smoke summary:
  ```text
  contract_smoke=pass
  manifest_sha256=<64 lowercase hex>
  fixture_source_sha256=<64 lowercase hex>
  matrix_rows=150
  mapping_rows_per_repetition=58
  ```
- [x] Preserve the approved result schema: `result.csv` has exactly 174 physical rows with `repetition_index=1..3`; metadata records `result_rows=58` as logical rows per repetition, `raw_result_rows=174` as all three repetition rows, `repetition_count=3`, `expected_row_scope=logical-rows-per-repetition`, and `raw_expected_row_scope=three-repetition-bodies`.
- [x] Assert completion with a Python standard-library check for the batch and all three repetition `COMPLETED.json` files, `artifact_state=accepted`, `redaction_status=clean`, `result_rows=58`, `raw_result_rows=174`, exact repetition indexes, all three singular path/hash pairs and batch cross-checks, explicit producer/all-producer accounting fields, non-empty adapter selection, manifest/source hashes, and immutable body hashes.
- [x] Run exactly these feature smoke commands after implementation:
  ```bash
  cargo run -p serialization-benchmark --locked --features postcard -- --contract-smoke --output-dir target/serde-cross-repo-smoke/postcard
  cargo run -p serialization-benchmark --locked --features json -- --contract-smoke --output-dir target/serde-cross-repo-smoke/json
  cargo run -p serialization-benchmark --locked --features protobuf -- --contract-smoke --output-dir target/serde-cross-repo-smoke/protobuf
  cargo run -p serialization-benchmark --locked --features avro -- --contract-smoke --output-dir target/serde-cross-repo-smoke/avro
  ```
- [x] Commit the orchestration only after all targeted tests and artifact assertions pass.

## Task 7: Korean/English documentation and sibling command contract

**Files:** `README.md`, `README.ko.md`, benchmark READMEs, `WIP.md`.

- [x] Document the command, output layout, five timed and two correctness-only scenarios, exact row/cardinality rules, fixed compressor, redaction/quarantine behavior, and the distinction between local snapshot and durable #122 evidence.
- [x] Publish exact sibling command references without claiming execution when tools are absent. Each blocker record must include repository path, exact HEAD, dirty-tree state, command, outcome or absent target, fixture/manifest hash status, blocker path/error, and follow-up issue; blocker records are not synthetic passes or measurement rows:
  `go test ./serialization -run '^TestCrossRepoSerdeContract$' -count=1` from the bluetape-go root and
  `./gradlew :serializer-benchmark:test --tests io.bluetape4k.benchmark.serializer.CrossRepoSerdeContractTest` from the bluetape4k-projects root.
- [x] State that Go/JVM/Fory gaps remain explicit, #121 does not rank or recommend a serializer, #122 owns accepted reporting, and #123 owns tuning. Keep reader-facing prose Korean where required and preserve commands/identifiers verbatim.
- [x] Check README links are repository-relative, no secret-like or absolute-home values appear, and historical artifact links remain unchanged.
- [x] Commit documentation with Lore trailers and run `git diff --check`.

## Task 8: integrated verification and Step 6-R handoff

**Files:** `docs/superpowers/reviews/2026-12-20-issue-121-step-6r.md`, workflow receipt evidence.

- [ ] Run the full quality bar:
  ```bash
  cargo fmt --all -- --check
  cargo test --workspace --locked
  cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
  cargo doc --workspace --no-deps --locked
  git diff --check
  ```
- [ ] Re-run the legacy artifact immutability check against pinned `origin/develop` `26b42454dbaee1b7a9a507f0a399df3c464a4025` and verify the legacy runner output is byte-for-byte unchanged.
- [ ] Use this exact baseline assertion before and after implementation: `for artifact_path in $(git ls-tree -r --name-only 26b42454dbaee1b7a9a507f0a399df3c464a4025 docs/benchmark | rg '(^|/)serialization-0\\.5\\.(0|2|3)(-[^/]+)?\\.(csv|md)$|(^|/)raw/serialization-0\\.5\\.(0|2|3)(-[^/]+)?\\.txt$|(^|/)serialization-fixtures(-manifest)?\\.csv$|(^|/)serialization-fixtures\\.tsv(\\.md)?$'); do test "$(git rev-parse 26b42454dbaee1b7a9a507f0a399df3c464a4025:$artifact_path)" = "$(git rev-parse HEAD:$artifact_path)"; done`.
- [ ] Perform Step 6-R local/native 7-Tier review over the complete diff with independent `code-reviewer` and `verifier` lanes plus risk-selected reviewers. Record each perspective, explicit `P0=0 P1=0`, test evidence, and any P2 disposition in `docs/superpowers/reviews/2026-12-20-issue-121-step-6r.md` and the workflow receipt.
- [ ] Stop before PR creation unless the user separately authorizes a PR target/base/head. This plan does not authorize merge, tag, publish, or release operations.

## Rollback and stop criteria

Rollback is additive: remove only the issue-121 branch/worktree commits or revert the
specific benchmark-scoped commits; never rewrite the #120 base or legacy artifacts.
Stop and mark the work `BLOCKED` when the contract hash, row counts, compressor
fingerprint, redaction scan, or marker lifecycle cannot be proved; when a sibling
tool is absent but a synthetic pass would be required; or when any P0/P1 remains open.

## Traceability

| Requirement | Design section | Implementation task | Verification |
| --- | --- | --- | --- |
| #120 source and matrix immutability | #121 design 2, 5 | 1-2 | contract integration tests + blob check |
| strict parsing and hashes | #121 design 3 | 2 | negative parser/hash tests |
| typed adapters and explicit gaps | #121 design 4 | 3 | feature tests + conformance rows |
| five timed / two correctness-only scenarios | #121 design 4-5 | 4 | stage-sum and scenario tests |
| redaction and artifact lifecycle | #121 design 6 | 5 | quarantine/marker tests |
| three-repetition smoke and cardinality | #121 design 5, 7 | 6 | four feature smoke commands + Python assertions |
| public documentation boundary | #121 design 8 | 7 | link/secret/diff checks |
| quality gate and review | #121 design 9 | 8 | cargo quality bar + Step 6-R |
