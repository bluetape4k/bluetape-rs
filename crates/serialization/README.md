# bluetape-rs-serialization

Rust-native, cache-first serialization contracts and the opt-in Postcard binary adapter for `bluetape-rs`.

## Usage

Use the focused crate when a smaller dependency surface is preferred:

```toml
# Until 0.5.0 is published:
bluetape-rs-serialization = { git = "https://github.com/bluetape4k/bluetape-rs", package = "bluetape-rs-serialization", default-features = false, features = ["postcard"] }

# After 0.5.0 is published:
bluetape-rs-serialization = { version = "0.5", default-features = false, features = ["postcard"] }
```

The root facade uses the separate `serialization-postcard` feature:

```toml
# Until 0.5.0 is published:
bluetape-rs = { git = "https://github.com/bluetape4k/bluetape-rs", features = ["serialization-postcard"] }

# After 0.5.0 is published:
bluetape-rs = { version = "0.5", features = ["serialization-postcard"] }
```

The feature mapping keeps the crate boundary explicit:

| Scope | Focused-crate feature | Root-facade feature | Contract |
|---|---|---|---|
| Serialization contracts and metadata | *(no feature)* | `serialization` | Types and policies only; no binary adapter. |
| Postcard binary adapter | `postcard` | `serialization-postcard` | Explicit cache-first `postcard` format selection. |
| Framework-free test assertions | `test-support` | `serialization-test-support` | Test helpers only; it does not select a format or implement cache policy. |

For the `0.5.0` line, choose `postcard` explicitly when the payload is a
cache-first binary value. The adapter does not auto-detect formats, select a
runtime type, fall back to another version, or claim cross-language
compatibility.

```rust
use bluetape_rs_serialization::{Deserializer, PostcardSerializer, Serializer};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Account {
    id: String,
    flags: Vec<u8>,
}

let serializer = PostcardSerializer::<Account>::new_default()?;
let value = Account { id: "acct-111".to_owned(), flags: vec![1, 2] };
let payload = serializer.serialize(&value)?;
assert_eq!(serializer.deserialize(&payload)?, value);
# Ok::<(), bluetape_rs_serialization::SerializationError>(())
```

## Serialization test support

Enable the additive `test-support` feature in a test dependency to reuse
framework-free assertions with plain `serde` DTOs:

```toml
[dev-dependencies]
bluetape-rs-serialization = { version = "0.5", default-features = false, features = ["postcard", "test-support"] }
```

When using the root facade, enable both `serialization-postcard` and
`serialization-test-support` on `bluetape-rs`.

```rust
use bluetape_rs_serialization::{
    PostcardSerializer, SerializedPayload,
    test_support::{assert_cache_payload_boundary, assert_malformed, assert_round_trip},
};

let serializer = PostcardSerializer::<Option<String>>::new_default()?;
let value = Some("캐시 값".to_owned());
let payload = assert_round_trip(&serializer, &value);
assert_cache_payload_boundary(&payload, serializer.config().max_payload_size());

let bytes = vec![0x80];
let metadata = serializer.config().metadata_for_size(bytes.len())?;
let malformed = SerializedPayload::new(bytes, metadata)?;
assert_malformed(&serializer, &malformed);
# Ok::<(), bluetape_rs_serialization::SerializationError>(())
```

`assert_error_kind` covers invalid metadata and all typed mismatch failures;
`assert_deserialize_error` lets a test name the expected format, version, or
target-type failure. `assert_cache_payload_boundary` only checks the
bytes/metadata size boundary and caller-supplied limit. It does not implement a
cache, eviction, migration, or schema-drift policy. Empty bytes remain an
adapter-defined boundary: unit-like values may accept them while ordinary
values should report `MalformedInput`; a missing payload is a cache-owner
decision rather than a serialization success.

## Contracts and adapter boundary

- `SerializationFormat`, `ContentType`, `AdapterId`, and `PayloadVersion` validate stable metadata tokens.
- `SerializationConfig` keeps `StaticallyTyped`, `application/octet-stream`, envelope version `1`, and a 16 MiB result-size limit as safe defaults.
- `PostcardSerializer<T>` is enabled only by `postcard`; `T` is fixed at compile time and is never selected by payload bytes.
- The canonical format and adapter ID are both `postcard`. The envelope version is `1`; it is not a Postcard wire-version marker.
- Decode validates metadata before Postcard, rejects malformed input and trailing bytes, and returns payload-free typed errors.
- Empty encoding is valid for unit-like values (`()` and unit structs); empty input for ordinary values is malformed.

Postcard is schema-driven and not self-describing. Use a caller-owned `postcard-v1` cache namespace or key prefix, and change that namespace when the Rust schema or envelope contract changes. Mixed-version readers, rollback, and migration are explicit caller responsibilities. This adapter has no automatic fallback, dynamic registry, payload-selected Rust type, or cross-language compatibility claim. Cross-language and `serde` format comparisons belong to later reviewed issues.

The 16 MiB limit is checked after `postcard::to_allocvec` produces the final byte vector. It is not a hard bound on intermediate allocation, custom `Serialize` CPU/memory use, decoded object allocation, or nesting depth. Keep untrusted payloads outside `TrustedInternal`; choose `StaticallyTyped` and an outer resource policy for caller-supplied targets.

## Cache failure and rollout policy

Treat metadata mismatch, malformed bytes, and trailing bytes as a cache miss. The cache owner should evict the entry, rebuild it from the source of truth, and alert according to its operational policy. The adapter does not silently retry another format or version.

`UnsafeLegacyCompatibility` remains migration-only vocabulary and is rejected by this adapter. `AllowListedTypes` is also rejected because Postcard never selects runtime types.

## Verification and scope

The adapter has focused round-trip, malformed-input, exact-limit, metadata-ordering, feature-boundary, and payload-redaction tests. Issue #118 is reserved for benchmark design and measurement; this README makes no performance-superiority claim.

JSON, Protobuf, Avro, Apache Fory, and cross-repository benchmark results remain
separate `0.5.x` work. Testcontainers, SQL/SQLx integration, resilience
policies, and cache coordination remain later milestones.
