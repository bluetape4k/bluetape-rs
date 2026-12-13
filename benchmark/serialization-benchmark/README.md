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
