# Serialization benchmark

`serialization-benchmark` is a non-published harness for the `0.5.x`
serialization adapters. It keeps benchmark dependencies outside production
crates, uses explicit feature selection, and does not select a global
serializer default.

## Preserve and run the 0.5.0 baseline

From the repository root:

```bash
cargo run -p serialization-benchmark --release --locked -- \
  --output docs/benchmark/serialization-0.5.0-rust.csv \
  --report docs/benchmark/serialization-0.5.0-rust.md \
  --raw-output docs/benchmark/raw/serialization-0.5.0-rust.txt
```

The historical 0.5.0 artifact paths and `serialization-0.5.0-v1` fixture
manifest are preserved. A later run must use a separate output path.

## Run the 0.5.2 cross-format comparison

The 0.5.2 report applies the same six-fixture matrix to the explicitly selected
Postcard, JSON, and Protobuf adapters:

```bash
cargo run -p serialization-benchmark --release --locked \
  --no-default-features --features postcard,json,protobuf -- \
  --output docs/benchmark/serialization-0.5.2-rust.csv \
  --report docs/benchmark/serialization-0.5.2-rust.md \
  --raw-output docs/benchmark/raw/serialization-0.5.2-rust.txt
```

The comparable table contains `postcard`, `serde_json`, and `prost`. The
`protobuf-any` feature is diagnostic-only and is intentionally excluded because
its exact type URL is a caller-owned namespace contract. The 0.5.2 artifact
paths are separate from the preserved 0.5.0 baseline paths.

To observe setup cost, use bounded target directories and record cold and warm
build timings alongside the report. Build timing is not the same metric as the
steady-state encode/decode loop:

```bash
time env CARGO_TARGET_DIR=target/issue-116-bench-cold-1 \
  cargo build -p serialization-benchmark --release --locked --features protobuf
time env CARGO_TARGET_DIR=target/issue-116-bench-warm \
  cargo build -p serialization-benchmark --release --locked --features protobuf
```

## Fixture and metric contract

The fixed manifest is
`docs/benchmark/serialization-fixtures-manifest.csv`; its canonical values are
in `docs/benchmark/serialization-fixtures.tsv`, with an `fnv1a64` checksum per
fixture. Every adapter consumes this source before adding rows. It contains
small/nested DTO, collection/list, Unicode text-heavy, numeric-heavy,
optional/null-like, and medium cache payload cases. Every case runs a typed
round-trip before timing. Protobuf fixtures are checked-in `prost::Message`
definitions; no `protoc` or `prost-build` process runs at benchmark time.

The shared CSV schema is:

```text
ecosystem,format,adapter,fixture_id,fixture_kind,fixture_size,direction,
encoded_bytes,iterations,total_ns,ns_op,throughput_mib_s,allocation_note,
timing_provenance
```

Lower `encoded_bytes` and `ns_op` are better; higher `throughput_mib_s` is
better. The metadata envelope is included in each adapter path; raw-wire-only
`prost::Message::encode_to_vec` is not a comparable replacement. Allocation and
profiling are explicitly marked as not instrumented, and timing provenance is
the Rust `Instant` loop.

The report is a local short-window snapshot. It does not prove a production
ranking, a global default, cross-language compatibility, or correctness,
security, and schema-evolution behavior.

## 0.5.5 cross-repository fixture contract (Issue #120)

The contract-only source files are the [canonical JSONL fixture](../../docs/benchmark/serde-cross-repo-fixtures-v1.jsonl),
[checksum manifest](../../docs/benchmark/serde-cross-repo-fixtures-manifest.csv),
and [scenario matrix](../../docs/benchmark/serde-cross-repo-scenario-matrix.csv).
They cover seven fixture families and the `encode`, `decode`, `roundtrip`,
`serialize_then_compress`, `decompress_then_decode`,
`invalid_truncated_input`, and `unknown_field_or_version` scenarios. Matrix
cells are explicitly `equivalent`, `nearest`, or `unavailable`; an unavailable
cell is a recorded gap, not an inferred implementation or result.

The checked-in `serialization-0.5.0-v1` TSV, manifest, raw output, and report
remain immutable. `serialization-benchmark` remains `publish = false`. Issue
#120 adds no runner output, result ranking, or default serializer decision.
#121 owns the benchmark-only consumer and #122 owns the accepted report and
recommendation. The result contract is documented in the
[metric schema](../../docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#62-공통-metric).

The #121 handoff must keep `manifest_schema_version` separate from
`fixture_set_version`, reject unknown major versions, record ignored additive
minor fields, select one concrete `adapter_selection` per process batch, and
recompute both source/manifest hashes. It must use repository-relative paths,
redact credential-like values and absolute home paths, fail closed on a scan
match, and publish `COMPLETED.json` only after staging checks, expected rows,
redaction, and immutable raw hashes pass. Three repetitions are required before
#122 can consume a durable report; `nearest`, `unavailable`, local-only, and
correctness-only evidence cannot become a winner or shared default.

## Run the 0.5.5 cross-repository contract smoke

The #120 JSONL, manifest, and matrix are immutable inputs. The additive runner
keeps the legacy six-fixture commands and `publish = false` boundary unchanged.
It validates duplicate keys, non-finite numbers, NFC text, fixed row counts and
both full-file SHA-256 values before measuring. Each feature command writes a
repository-relative `result.csv`, `conformance.json`, `report.md`, three raw
measurement bodies, per-repetition `metadata.json`/`COMPLETED.json`, and a
batch `COMPLETED.json` only after every raw path/hash cross-check passes.

```bash
cargo run -p serialization-benchmark --locked --features postcard -- --contract-smoke --output-dir target/serde-cross-repo-smoke/postcard
cargo run -p serialization-benchmark --locked --features json -- --contract-smoke --output-dir target/serde-cross-repo-smoke/json
cargo run -p serialization-benchmark --locked --features protobuf -- --contract-smoke --output-dir target/serde-cross-repo-smoke/protobuf
cargo run -p serialization-benchmark --locked --features avro -- --contract-smoke --output-dir target/serde-cross-repo-smoke/avro
```

The five timed scenarios use zstd bulk compression at level 3 and derive
`total_ns` from the same monotonic stage intervals. Truncation and schema-policy
rows are correctness-only and have empty timing fields. `equivalent`, `nearest`,
and `unavailable` remain distinct matrix states; missing Go/JVM/Fory runners are
blocked evidence rather than synthetic successes. The local three-repetition
snapshot is not a ranking or release recommendation; #122 owns the accepted
report. The [accepted report](../../docs/benchmark/serde-cross-repo-0.5.5-report.md)
publishes the Rust-only medians, recommendation matrix, blocked sibling rows,
and durable raw artifact links. It does not convert missing Go/JVM/Fory rows
into synthetic results or a global default.

Issue #123 is recorded separately in the [before/after tuning report](../../docs/benchmark/serde-cross-repo-0.5.5-issue-123/report.md).
It compares three baseline runs and three exact-head candidate runs with the same
fixture and contract-smoke command. The Postcard internal-cache `roundtrip` metric
improved by `15.179%` while correctness, byte-size, and regression guards passed;
the result is not a cross-language ranking or a default decision.

Sibling evidence uses these exact commands when the verified repositories and
tools exist (otherwise the row remains blocked):

```bash
go test ./serialization -run '^TestCrossRepoSerdeContract$' -count=1
./gradlew :serializer-benchmark:test --tests io.bluetape4k.benchmark.serializer.CrossRepoSerdeContractTest
```

## Run the 0.5.3 Avro observation

The 0.5.3 run keeps the same six-fixture manifest and measures the schema-first
Avro adapter with its default `null` codec. Schema parse and adapter construction
cost are recorded separately from the encode/decode loop:

```bash
cargo run -p serialization-benchmark --release --locked \
  --no-default-features --features avro -- \
  --output docs/benchmark/serialization-0.5.3-rust.csv \
  --report docs/benchmark/serialization-0.5.3-rust.md \
  --raw-output docs/benchmark/raw/serialization-0.5.3-rust.txt
```

The report records Avro schema bytes and setup timing as observations only. The
`deflate` codec is covered by adapter tests and is not mixed into the comparable
`null`-codec table. The checked-in 0.5.3 artifacts are local baselines, not
production rankings or cross-language compatibility evidence.
