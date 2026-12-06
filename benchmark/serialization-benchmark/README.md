# Serialization benchmark

`serialization-benchmark` is a non-published harness for the `0.5.0`
Postcard adapter. It keeps benchmark dependencies outside production crates and
does not select a global serializer default.

## Run

From the repository root:

```bash
cargo run -p serialization-benchmark --release --locked -- \
  --output docs/benchmark/serialization-0.5.0-rust.csv \
  --report docs/benchmark/serialization-0.5.0-rust.md \
  --raw-output docs/benchmark/raw/serialization-0.5.0-rust.txt
```

The command writes a CSV result, a Korean reader-facing report, and a raw
metadata/CSV capture. The raw capture records the source commit, toolchain,
platform, CPU model, fixture manifest, canonical fixture source, command,
timestamp, and run settings. If required provenance commands fail, the run
fails before writing an artifact.

## Fixture and metric contract

The fixed manifest is
`docs/benchmark/serialization-fixtures-manifest.csv`; its canonical values are
in `docs/benchmark/serialization-fixtures.tsv`, with an `fnv1a64` checksum per
fixture. Other adapters must consume this source before adding rows. It
contains small/nested
DTO, collection/list, Unicode text-heavy, numeric-heavy, optional/null-like,
and medium cache payload cases. Every case runs a Postcard round-trip before
timing.

The shared CSV schema is:

```text
ecosystem,format,adapter,fixture_id,fixture_kind,fixture_size,direction,
encoded_bytes,iterations,total_ns,ns_op,throughput_mib_s,allocation_note,
timing_provenance
```

Lower `encoded_bytes` and `ns_op` are better; higher `throughput_mib_s` is
better. Allocation/profiling is explicitly marked as not instrumented, and the
timing provenance is the Rust `Instant` loop.

The report is a local short-window snapshot. It does not prove a production
ranking, a global default, cross-language compatibility, or correctness,
security, and schema-evolution behavior.
