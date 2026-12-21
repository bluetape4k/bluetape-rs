# bluetape-rs

[English](README.md) | [한국어](README.ko.md)

Rust backend primitives for the bluetape ecosystem.

![bluetape-rs workspace overview](docs/images/readme-diagrams/bluetape-rs-workspace-overview.png)

`bluetape-rs` is a new WIP repository. It is not a port of the Kotlin/JVM
`bluetape4k` libraries and it is not a rewrite of `bluetape-go`. The goal is to
provide Rust-native building blocks for backend services where compile-time
contracts, small native binaries, explicit error handling, and deterministic
integration tests matter.

## Current Status

The current stable package scope is the cumulative `0.5.5` workspace release.
It aligns the root facade and all focused foundation, collections, async, codec,
compression, and serialization crates under the same version. The release
contains the cumulative cache-first binary serialization line from `0.5.0`,
typed JSON from `0.5.1`, typed Protobuf and `google.protobuf.Any` from `0.5.2`,
the schema-first Avro adapter from `0.5.3`, the benchmark-only Fory evaluation
from `0.5.4`, and the cross-repository SerDe benchmark/report/tuning evidence
from `0.5.5`.

Completed foundation, `0.2.0`, `0.3.0`, `0.4.0`, and current `0.5.5` work stays
narrow:

- define the workspace layout and release policy
- add general helper functions for typed validation errors, strings, and small
  numeric checks
- add logging and tracing support without forcing a global subscriber from
  library code, including scoped test capture helpers
- add reusable test helpers for async assertions, `MultithreadingTester`,
  `SuspendedJobTester`, and temporary resource cleanup
- add focused collection helpers and Tokio-first bounded task helpers for the
  `0.2.0` line
- add strict hex, Base64, Base58, Base62, and UTF-8 text boundary helpers for
  the `0.3.0` codec line
- add the first opt-in compression crate for gzip, zlib, deflate, zstd, lz4,
  and snappy in the `0.4.0` line
- add the cache-first binary serialization contract, typed Postcard adapter,
  and framework-free test support in the `0.5.0` line
- add an opt-in typed JSON adapter in the `0.5.1` line
- add opt-in typed Protobuf and exact-type-URL `google.protobuf.Any` adapters in
  the `0.5.2` line
- add an opt-in schema-first Apache Avro adapter in the `0.5.3` line
- preserve Apache Fory as benchmark-only evaluation evidence in the `0.5.4` line
- publish the contract-only cross-repository SerDe benchmark/report/tuning
  evidence in the `0.5.5` line without changing the production serializer default
- keep all APIs Rust-native instead of copying Kotlin extension APIs or Go
  package shapes

The `0.4.0` line is the preceding non-serialization stable workspace. Its codec scope keeps the
explicit `bluetape-rs-codec` boundary for hex, Base64, Base58, Base62, URL-safe
encoding, and UTF-8 text/byte boundary helpers. Its compression scope keeps
algorithm dependencies behind explicit feature flags and records same-condition
benchmark results before release publication. The `0.5.0` line adds the explicit
cache-first Postcard binary adapter, `0.5.1` adds the opt-in typed JSON adapter,
`0.5.2` adds typed Protobuf, `0.5.3` adds schema-first Avro, `0.5.4` preserves
Fory evaluation as benchmark-only evidence, and `0.5.5` publishes the
cross-repository benchmark/report/tuning evidence. The production Fory adapter
remains the separate `0.5.6` Issue #148 scope.

## Intended Package Families

| Area | Working name | Purpose |
|---|---|---|
| Core | `bluetape-rs-core` | Typed validation errors, validation helpers, string helpers, and small numeric checks. |
| Logging | `bluetape-rs-logging` | Tracing setup helpers, structured fields, bounded correlation IDs, and scoped test capture. |
| Testing | `bluetape-rs-test` | Async assertions, `MultithreadingTester`, `SuspendedJobTester`, temporary resources, and future Testcontainers boundaries. |
| Collections | `bluetape-rs-collections` | Focused iterator, slice, map, grouping, chunking, and error-aware transform helpers. |
| Async | `bluetape-rs-async` | Tokio-first bounded task execution, timeout/deadline, cancellation, and shutdown helpers. |
| Encoding | `bluetape-rs-codec` | Base encoders, hex, URL-safe codecs, and small binary/text codec helpers. |
| Compression | `bluetape-rs-compression` | Opt-in gzip, zlib, deflate, zstd, lz4, and snappy helpers with registry-style selection. |
| Serialization | `bluetape-rs-serialization` | Rust-native serialization contracts, opt-in typed Postcard, JSON, Protobuf, Avro, and exact-type-URL `google.protobuf.Any` adapters, plus framework-free test assertions behind additive features. |
| Testcontainers | `bluetape-rs-testcontainers` | PostgreSQL, Redis, MySQL, NATS, Kafka, and emulator fixture helpers behind explicit features. |
| Leader | `bluetape-rs-leader` | Redis, SQL, etcd, and Kubernetes Lease leader election. |
| SQL | `bluetape-rs-sql` | SQL AST, dialect rendering, bind collection, typed query construction. |
| SQLx | `bluetape-rs-sqlx` | SQLx executor, pool, transaction, migration, and repository adapters. |
| Resilience | `bluetape-rs-resilience` | Retry, timeout, circuit breaker, bulkhead, backoff, and service policies. |
| AWS | `bluetape-rs-aws` | Thin helpers around the official AWS SDK for Rust. |
| Audit | `bluetape-rs-audit` | Snapshot, diff, outbox, and event-stream primitives inspired by audit workloads. |
| Graph | `bluetape-rs-graph` | Graph model, bulk I/O, and backend adapters where Rust drivers are mature enough. |
| Text | `bluetape-rs-text` | Aho-Corasick search, blockword masking, tokenizer wrappers, and language detection. |
| Workshop | `bluetape-rs-workshop` | Runnable axum, Tokio, SQLx, Redis, AWS, graph, and text examples. |

The `0.5.5` serialization line is cumulative, binary-first, and cache-oriented:

- `bluetape-rs-serialization` exposes the contract layer without a default
  adapter; enable its `postcard` feature for the Postcard binary adapter and
  its `test-support` feature only for framework-free test assertions.
- The root facade maps those choices to `serialization`,
  `serialization-postcard`, and `serialization-test-support`. Test support is
  additive and does not select a binary format by itself.
- Postcard is the explicitly selected `0.5.0` binary format carried into this
  release. There is no
  automatic format detection, dynamic type registry, fallback, or
  cross-language compatibility promise.
- Protobuf is an opt-in `0.5.2` adapter. `serialization-protobuf` fixes the
  `prost::Message` target at compile time; `serialization-protobuf-any` adds an
  exact `prost::Name::type_url()` check. Neither adapter provides gRPC/tonic
  transport, a dynamic registry, or automatic fallback.
- Avro is an opt-in `0.5.3` schema-first adapter. `serialization-avro` fixes
  the writer and reader schemas at construction, records the writer schema in
  the Avro Object Container File header, and validates reader compatibility
  before decoding. It does not provide a schema registry, dynamic type
  discovery, or automatic fallback.

Apache Fory remains benchmark-only in the `0.5.4` Issue #115 evaluation line and
is not a production dependency of this release.
The isolated `fory-evaluation` package verifies the Fory 1.7.8 Rust probe and
the checked-in five-language IDL source contract without adding Fory to the
production serialization graph. Cross-language rows remain `BLOCKED` until
locked/offline Go, Kotlin, Java, and Python runners, generated-output hashes,
and canonical round-trip evidence are all available.

Use `bluetape-rs-serialization` directly for crate-level docs, or enable
`features = ["serialization-postcard"]` on `bluetape-rs` for the root facade.
Issue #111 adds the feature-gated Postcard adapter on top of the contracts from
Issue #109, and Issue #112 adds reusable serialization test support.

The `json` feature on the focused crate and `serialization-json` on the root
facade are opt-in; neither feature is enabled by default. The adapter is part
of the `0.5.5` stable release scope.

## Design Position

Rust should provide a different value proposition from the existing libraries:

- stronger type-level contracts for SQL, nullability, transaction scope, and
  dialect capabilities
- explicit `Result`/`Option` based failure and absence handling
- `Send`/`Sync` aware concurrency boundaries
- low runtime overhead and small deployable binaries
- Testcontainers-backed tests for infrastructure-facing packages

The first release should stay boring and broadly reusable: helpers, logging, and
test support. Codec, compression, serialization, Testcontainers, and leader
election are split into separate milestones. Relational SQL should come
after Testcontainers and before resilience. Leader election should come after
SQL and resilience because Redis, RDB, etcd, and Kubernetes Lease support make it
a larger multi-backend track. When SQL starts, its initial shape should be an
inspectable SQL AST plus SQLx execution adapter, not a full ORM.

### 0.5.5 benchmark contract (Issue #120)

Issue #120 defines the contract-only inputs for the cross-repository SerDe
benchmark. The versioned [canonical JSONL fixtures](docs/benchmark/serde-cross-repo-fixtures-v1.jsonl),
[checksum manifest](docs/benchmark/serde-cross-repo-fixtures-manifest.csv), and
[scenario matrix](docs/benchmark/serde-cross-repo-scenario-matrix.csv) preserve
the logical payload, mapping status, trust profile, and explicit unavailable
gaps. The [result schema and metric contract](docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#62-공통-metric)
remain separate from the fixture source.

These files do not add runner output, a ranking, or a default serializer
decision. #121 owns the benchmark-only consumer and #122 owns the accepted
report/recommendation. A measured report may be linked from this README only
after exact commit, runtime, host, command, immutable raw hash, and
three-repetition evidence are present. The historical 0.5.0 fixture and report
artifacts remain immutable.

## Using The Crates

The root facade enables only `core` by default. Enable optional facade modules
explicitly, or depend on the focused crates directly when you want a smaller
dependency surface.

```toml
[dependencies]
bluetape-rs = { version = "0.5.5", features = ["logging", "codec"] }

[dev-dependencies]
bluetape-rs = { version = "0.5.5", features = ["test"] }
```

```rust
use bluetape_rs::{codec, core, logging};
```

Focused crates use underscore import names:

```toml
[dependencies]
bluetape-rs-core = "0.5.5"
bluetape-rs-logging = "0.5.5"
bluetape-rs-collections = "0.5.5"
bluetape-rs-async = "0.5.5"
bluetape-rs-codec = "0.5.5"
bluetape-rs-compression = { version = "0.5.5", default-features = false, features = ["gzip"] }

[dev-dependencies]
bluetape-rs-test = "0.5.5"
```

```rust
use bluetape_rs_core::require_not_blank;
use bluetape_rs_logging::CorrelationId;
use bluetape_rs_collections::{Page, iter};
use bluetape_rs_codec::{decode_hex, encode_hex_lower};
use bluetape_rs_codec::{decode_base64_url_unpadded, encode_base64_url_unpadded};
use bluetape_rs_codec::{decode_base58, encode_base58};
use bluetape_rs_compression::{CompressionAlgorithm, Compressor};
use bluetape_rs_test::TempDir;
```

For the cache-first Postcard adapter, enable the feature explicitly:

```toml
[dependencies]
bluetape-rs = { version = "0.5", default-features = false, features = ["serialization-postcard"] }
```

```rust
use bluetape_rs::serialization::{Deserializer, PostcardSerializer, Serializer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let serializer = PostcardSerializer::<u32>::new_default()?;
    let payload = serializer.serialize(&110)?;
    assert_eq!(serializer.deserialize(&payload)?, 110);
    Ok(())
}
```

For the opt-in JSON adapter tracked by Issue #110, enable
`serialization-json` on the root facade:

This dependency declaration targets version `0.5.5`; use it after that version
is published.

```toml
[dependencies]
bluetape-rs = { version = "0.5.5", default-features = false, features = ["serialization-json"] }
```

```rust
use bluetape_rs::serialization::{Deserializer, JsonSerializer, Serializer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let serializer = JsonSerializer::<u32>::new_default()?;
    let payload = serializer.serialize(&110)?;
    assert_eq!(serializer.deserialize(&payload)?, 110);
    Ok(())
}
```

The 16 MiB JSON limit checks final serialized bytes and incoming JSON byte
length; it does not cap intermediate or decoded allocations, CPU/time, or parser
depth. Keep the parser's default recursion guard. Trust metadata does not provide
payload authentication or integrity protection. Callers handling untrusted data
own outer size/time budgets and transport integrity/authentication.

For the opt-in typed Protobuf adapter in the `0.5.2` work line, enable the root
facade feature and provide the `prost` derive dependency for application DTOs:

```toml
[dependencies]
bluetape-rs = { version = "0.5.5", default-features = false, features = ["serialization-protobuf"] }
prost = { version = "0.14.6", features = ["derive"] }
```

```rust
use bluetape_rs::serialization::ProtobufSerializer;

#[derive(Clone, PartialEq, prost::Message)]
struct AccountProfile {
    #[prost(uint64, tag = "1")]
    id: u64,
    #[prost(string, tag = "2")]
    name: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let adapter = ProtobufSerializer::<AccountProfile>::new_default()?;
    let value = AccountProfile { id: 42, name: "cache-entry".to_owned() };
    let payload = adapter.serialize_message(&value)?;
    assert_eq!(adapter.deserialize_message(&payload)?, value);
    Ok(())
}
```

Use `serialization-protobuf-any` only when the cache contract needs a
`google.protobuf.Any` envelope and the target implements `prost::Name`. The
adapter accepts only the exact target type URL; the caller still owns a
`protobuf-any-v1-<type-schema>` namespace, migration, rollback, eviction, and
outer resource limits. The 16 MiB limit is a pre-parser payload-byte cap, not a
bound on intermediate allocation, decoded size, CPU/time, or parser depth.
Trust metadata is not payload authentication or integrity protection. Do not
log raw Protobuf bytes, Any values, type URLs, or schema names.

For the schema-first Avro adapter in the `0.5.3` work line, enable
`serialization-avro` and provide the writer schema explicitly:

```toml
[dependencies]
bluetape-rs = { version = "0.5.5", default-features = false, features = ["serialization-avro"] }
```

```rust
use bluetape_rs::serialization::{AvroSchema, AvroSerializer, Deserializer, Serializer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let schema = AvroSchema::parse_str(r#"{"type":"long"}"#)?;
    let serializer = AvroSerializer::<i64>::new(schema)?;
    let payload = serializer.serialize(&42)?;
    assert_eq!(serializer.deserialize(&payload)?, 42);
    Ok(())
}
```

`AvroSerializer::with_schemas` binds independent writer and reader schemas and
checks Apache Avro schema resolution before construction. The adapter stores the
writer schema in an Avro Object Container File header, supports `null` and
`deflate` codecs, and never performs registry lookup, dynamic type discovery, or
format fallback. Use a caller-owned `avro-v1-<type-schema>` namespace; schema
migration, rollback, eviction, and outer resource limits remain caller policy.

For reusable framework-free serialization assertions in tests, enable both
features on the root facade:

```toml
[dev-dependencies]
bluetape-rs = { version = "0.5.5", default-features = false, features = ["serialization-postcard", "serialization-test-support"] }
```

`serialization-test-support` does not enable Postcard or any other adapter by
itself; pair it with the explicit binary feature that the test exercises.

The README dependency snippets are illustrative; the root facade example in
`src/lib.rs` is compile-checked by the workspace doctest run.

The adapter uses the `postcard` format and adapter ID with envelope version `1`,
fixes the Rust target type at compile time, and rejects metadata mismatches,
malformed bytes, and trailing bytes before returning a payload-free error. A
unit-like empty encoding is valid; ordinary empty input is malformed. Treat
these failures as a cache miss: evict, rebuild from the source of truth, and
alert according to the caller's policy. The default trust profile is
`StaticallyTyped`; `TrustedInternal` is also accepted for internal payloads,
while untrusted input requires an outer resource policy. Use a caller-owned
`postcard-v1` namespace for rollback and schema isolation.
`UnsafeLegacyCompatibility` and `AllowListedTypes` are not accepted by this
typed adapter. There is no automatic fallback, dynamic type registry, or
cross-language compatibility claim. The 16 MiB limit applies to the final
serialized result after `postcard::to_allocvec`, not to intermediate
allocation, CPU, decoded allocation, or nesting depth. Issue #118 adds the
`serialization-benchmark` Postcard baseline and cross-format report schema;
the canonical fixture source and checksum manifest are recorded beside the
report, and the local result does not claim performance superiority.

### 0.5.5 cross-repository SerDe contract

Issue #120 fixes the contract-only [canonical JSONL](docs/benchmark/serde-cross-repo-fixtures-v1.jsonl),
[checksum manifest](docs/benchmark/serde-cross-repo-fixtures-manifest.csv), and
[150-row scenario matrix](docs/benchmark/serde-cross-repo-scenario-matrix.csv).
Issue #121 consumes those files through the benchmark-only runner; it does not
change production APIs, enable a default serializer, rank adapters, or publish a
release. The approved [metric schema](docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#62-공통-metric)
requires exact commit/runtime/host/command provenance, both source and manifest
hashes, three repetitions, repository-relative raw paths, and an immutable
`COMPLETED.json` marker. Run the four concrete Rust mappings with:

```bash
cargo run -p serialization-benchmark --locked --features postcard -- --contract-smoke --output-dir target/serde-cross-repo-smoke/postcard
cargo run -p serialization-benchmark --locked --features json -- --contract-smoke --output-dir target/serde-cross-repo-smoke/json
cargo run -p serialization-benchmark --locked --features protobuf -- --contract-smoke --output-dir target/serde-cross-repo-smoke/protobuf
cargo run -p serialization-benchmark --locked --features avro -- --contract-smoke --output-dir target/serde-cross-repo-smoke/avro
```

The seven scenarios are five timed stages (`encode`, `decode`, `roundtrip`,
`serialize_then_compress`, `decompress_then_decode`) plus the correctness-only
`invalid_truncated_input` and `unknown_field_or_version` checks. Each accepted
mapping has 58 logical rows per repetition and 174 physical rows across three
repetitions. The [Issue #122 accepted report](docs/benchmark/serde-cross-repo-0.5.5-report.md)
publishes the Rust-only medians, recommendation matrix, provenance, and raw
artifact links. Go/JVM/Fory gaps remain explicit `unavailable` evidence, so the
report is not a cross-language ranking or a global default decision.

Issue #123 keeps that contract unchanged and reuses the immutable metadata policy
on the Postcard internal-cache deserialize path. The [before/after tuning report](docs/benchmark/serde-cross-repo-0.5.5-issue-123/report.md)
publishes the exact head, three-run baseline/candidate medians, guard results, and
raw artifacts. `roundtrip` improved by `15.179%`; this remains Rust internal-cache
evidence and is not a cross-language compatibility or global-default decision.

For collection helpers:

```rust
use bluetape_rs_collections::{Page, iter};

let page = Page::with_meta(vec!["a", "b"], 0, 2, 5).unwrap();
assert_eq!(page.total_pages(), 3);

let chunks: Vec<_> = iter::chunks(1..=5, 2).unwrap().collect();
assert_eq!(chunks, vec![vec![1, 2], vec![3, 4], vec![5]]);
```

For Tokio task and control helpers:

```toml
[dependencies]
bluetape-rs-async = "0.5.5"
```

```rust
use std::time::Duration;

use bluetape_rs_async::{try_map_bounded, with_timeout};

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let doubled = try_map_bounded([1, 2, 3], 2, |value| async move {
        Ok::<_, &'static str>(value * 2)
    })
    .await?;

    assert_eq!(doubled, vec![2, 4, 6]);

    let value = with_timeout(Duration::from_millis(50), async { 42 }).await?;
    assert_eq!(value, 42);
    Ok(())
}
```

For codec helpers:

```toml
[dependencies]
bluetape-rs-codec = "0.5.5"
```

`bluetape-rs-codec` is the `0.5.0` crate boundary for strict hex, Base64,
Base58, Base62, URL-safe encoding, and UTF-8 text/byte boundary helpers.
Compression starts in the `0.4.0` milestone. Serde-oriented serialization in
`0.5.0` has the opt-in cache-first Postcard binary adapter; the JSON adapter is
included in the cumulative `0.5.5` release, typed Protobuf is part of the
cumulative release, and schema-first Avro is part of the cumulative release.
Fory production integration remains the separate `0.5.6` work line;
Testcontainers, SQL/SQLx, resilience, and cache coordination remain later
milestones.

```rust
use bluetape_rs_codec::{decode_hex, encode_hex_lower, encode_hex_upper};

let bytes = [0x00, 0xab, 0xff];

assert_eq!(encode_hex_lower(bytes), "00abff");
assert_eq!(encode_hex_upper(bytes), "00ABFF");
assert_eq!(
    decode_hex("00abFF").expect("valid hex"),
    vec![0x00, 0xab, 0xff]
);
```

```rust
use bluetape_rs_codec::{
    decode_base64, decode_base64_url_unpadded, encode_base64, encode_base64_url_unpadded,
};

assert_eq!(encode_base64(b"fo"), "Zm8=");
assert_eq!(decode_base64("Zm8=").expect("valid Base64"), b"fo");

let token = encode_base64_url_unpadded([0xfb, 0xff]);
assert_eq!(token, "-_8");
assert_eq!(
    decode_base64_url_unpadded(token).expect("valid URL-safe Base64"),
    vec![0xfb, 0xff]
);
```

Standard helpers use the `+` and `/` alphabet. URL-safe helpers use `-` and
`_`. Function names ending in `_unpadded` reject `=` padding during decode.

```rust
use bluetape_rs_codec::{decode_base58, decode_base62, encode_base58, encode_base62};

assert_eq!(encode_base58(b"Hello, World!"), "72k1xXWG59fYdzSNoA");
assert_eq!(
    decode_base58("72k1xXWG59fYdzSNoA").expect("valid Base58"),
    b"Hello, World!"
);

assert_eq!(encode_base62(b"Hello, World!"), "1wJfrzvdbtXUOlUjUf");
assert_eq!(
    decode_base62("1wJfrzvdbtXUOlUjUf").expect("valid Base62"),
    b"Hello, World!"
);
```

Base58 uses the Bitcoin alphabet and preserves leading zero bytes as `1`.
Base62 uses `0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz`
and preserves leading zero bytes as `0`. This Base62 API is byte-oriented;
integer and UUID rendering can build on top of it later.

```rust
use bluetape_rs_codec::{
    decode_base64_url_unpadded, decode_utf8_text, decode_utf8_text_lossy,
    encode_base64_url_unpadded, encode_utf8_text,
};

let token = encode_base64_url_unpadded(encode_utf8_text("blue테이프"));
assert_eq!(token, "Ymx1Ze2FjOydtO2UhA");

let bytes = decode_base64_url_unpadded(token).expect("valid URL-safe Base64");
assert_eq!(decode_utf8_text(bytes).expect("valid UTF-8"), "blue테이프");

assert_eq!(decode_utf8_text_lossy([b'a', 0xff, b'z']), "a\u{fffd}z");
```

`decode_utf8_text` rejects invalid UTF-8 with typed byte-position diagnostics.
Lossy replacement is available only through the explicitly named
`decode_utf8_text_lossy` helper. General string utilities, normalization,
compression registries, and serde-oriented serialization remain outside the
codec crate.

Codec public API tests live under `crates/codec/tests/` so examples exercise
the same crate boundary that downstream users call. Source-local tests stay
limited to private implementation details.

For compression helpers:

```toml
[dependencies]
bluetape-rs-compression = { version = "0.5.5", default-features = false, features = ["gzip"] }
```

`bluetape-rs-compression` provides gzip, zlib, deflate, zstd, lz4, and snappy
compressors behind additive feature flags. The default feature set is empty;
select algorithms explicitly. Use `features = ["all"]` only for benchmarking or
local comparison. The `zstd` feature uses the native `zstd-sys` build path.
Decode helpers use a 64 MiB decompressed-size safety limit by default; callers
can set a smaller limit or explicitly remove it for trusted inputs. Stream
helpers copy from `Read` to `Write` and finish their encoder before returning,
and lower-level `compression_writer` / `decompression_reader` constructors are
available when callers need direct stream ownership. `lz4` and snappy one-shot
helpers keep block/raw payload formats; their stream helpers use framed stream
formats and should round-trip through the matching stream API.

```rust
use bluetape_rs_compression::{CompressionAlgorithm, CompressionConfig};

let algorithm = CompressionAlgorithm::Gzip;
let compressed = algorithm
    .compress_with_config(
        b"{\"service\":\"blue\"}",
        CompressionConfig::new().with_level(bluetape_rs_compression::CompressionLevel::Fast),
    )
    .expect("compress");
let restored = algorithm.decompress(&compressed).expect("decompress");

assert_eq!(restored, br#"{"service":"blue"}"#);
```

```rust
use bluetape_rs_compression::{CompressionAlgorithm, CompressionConfig};

let algorithm = CompressionAlgorithm::Gzip;
let mut compressed = Vec::new();
algorithm
    .compress_stream(
        b"{\"service\":\"blue\"}".as_slice(),
        &mut compressed,
        CompressionConfig::new(),
    )
    .expect("compress stream");

let mut restored = Vec::new();
algorithm
    .decompress_stream(
        &compressed[..],
        &mut restored,
        CompressionConfig::new().with_max_decompressed_size(1024),
    )
    .expect("decompress stream");

assert_eq!(restored, br#"{"service":"blue"}"#);
```

Same-condition benchmark results compare `bluetape-rs`, `bluetape-go`, and
`bluetape4k-io` with shared JSON, text, binary, and random payload fixtures.
They are a local same-condition snapshot, not a production ranking or regression
threshold.

![Compression throughput](docs/images/readme-charts/compression-throughput-large-payloads.png)

![Compression ratio](docs/images/readme-charts/compression-ratio-large-payloads.png)

See [the compression benchmark report](docs/benchmark/compression-same-condition-benchmark.md)
and [benchmark metadata](docs/benchmark/compression-same-condition-metadata.md)
for raw CSV files, fixture hashes, source revisions, run commands, caveats, and
large-payload plus full compress/decompress matrix tables.

## Development

```bash
cargo fmt --all
cargo test --workspace
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## Project Management

- [Current WIP](WIP.md)
- [Release guide](docs/release/release-guide.md)
- [Research index](docs/research/README.md)
- [Backend library feasibility](docs/research/2026-06-08-backend-library-feasibility.md)

## Project Rules

- Keep APIs idiomatic to Rust.
- Do not mechanically port Kotlin/JVM or Go APIs.
- Prefer focused crates over a catch-all utility package.
- Add real container-backed smoke tests before claiming infrastructure support.
- Keep public documentation in English and maintain Korean README parity.
