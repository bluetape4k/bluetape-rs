# bluetape-rs-serialization

Rust-native, cache-first serialization contracts with opt-in Postcard, JSON,
Protobuf, and schema-first Avro adapters for `bluetape-rs`.

## Usage

Use the focused crate when a smaller dependency surface is preferred:

```toml
# Until 0.5.1 is published:
bluetape-rs-serialization = { git = "https://github.com/bluetape4k/bluetape-rs", package = "bluetape-rs-serialization", default-features = false, features = ["postcard"] }

# After 0.5.1 is published:
bluetape-rs-serialization = { version = "0.5.1", default-features = false, features = ["postcard"] }

# Add this when your DTO uses Serde derive macros:
serde = { version = "1.0", features = ["derive"] }
```

The root facade uses the separate `serialization-postcard` feature:

```toml
# Until 0.5.1 is published:
bluetape-rs = { git = "https://github.com/bluetape4k/bluetape-rs", features = ["serialization-postcard"] }

# After 0.5.1 is published:
bluetape-rs = { version = "0.5.1", features = ["serialization-postcard"] }
```

The feature mapping keeps the crate boundary explicit:

| Scope | Focused-crate feature | Root-facade feature | Contract |
|---|---|---|---|
| Serialization contracts and metadata | *(no feature)* | `serialization` | Types and policies only; no binary adapter. |
| Postcard binary adapter | `postcard` | `serialization-postcard` | Explicit cache-first `postcard` format selection. |
| JSON adapter | `json` | `serialization-json` | Explicit typed `json` format selection included in the `0.5.1` release. |
| Protobuf adapter | `protobuf` | `serialization-protobuf` | Explicit typed `prost::Message` target with canonical `protobuf` metadata. |
| Protobuf Any adapter | `protobuf-any` | `serialization-protobuf-any` | Opt-in `google.protobuf.Any` envelope with exact `prost::Name::type_url()` matching. |
| Avro adapter | `avro` | `serialization-avro` | Explicit writer/reader schema with Avro Object Container File payloads and schema resolution. |
| Framework-free test assertions | `test-support` | `serialization-test-support` | Test helpers only; it does not select a format or implement cache policy. |

The JSON features are opt-in and are not enabled by default. Issue #110's
adapter is included in the `0.5.1` stable release scope.
The dependency declarations below are usable after version `0.5.1` is
published.

```toml
# Focused crate
[dependencies]
bluetape-rs-serialization = { version = "0.5.1", default-features = false, features = ["json"] }
serde = { version = "1.0", features = ["derive"] }

# Root facade
bluetape-rs = { version = "0.5.1", default-features = false, features = ["serialization-json"] }
```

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

fn main() -> Result<(), bluetape_rs_serialization::SerializationError> {
    let serializer = PostcardSerializer::<Account>::new_default()?;
    let value = Account { id: "acct-111".to_owned(), flags: vec![1, 2] };
    let payload = serializer.serialize(&value)?;
    assert_eq!(serializer.deserialize(&payload)?, value);
    Ok(())
}
```

## Protobuf adapter

Enable `protobuf` on the focused crate. Application DTOs derive
`prost::Message`; the adapter itself does not require Serde derives.

```toml
[dependencies]
bluetape-rs-serialization = { version = "0.5.1", default-features = false, features = ["protobuf"] }
prost = { version = "0.14.6", features = ["derive"] }
```

```rust
use bluetape_rs_serialization::ProtobufSerializer;

#[derive(Clone, PartialEq, prost::Message)]
struct AccountProfile {
    #[prost(uint64, tag = "1")]
    id: u64,
    #[prost(string, tag = "2")]
    name: String,
}

fn main() -> Result<(), bluetape_rs_serialization::SerializationError> {
    let adapter = ProtobufSerializer::<AccountProfile>::new_default()?;
    let value = AccountProfile { id: 42, name: "cache-entry".to_owned() };
    let payload = adapter.serialize_message(&value)?;
    assert_eq!(adapter.deserialize_message(&payload)?, value);
    Ok(())
}
```

The focused crate uses canonical format `protobuf`, content type
`application/protobuf`, adapter ID `prost`, and envelope version `1`.
`deserialize_message` validates metadata and payload size before calling the
`prost` parser. A malformed wire payload becomes a payload-free typed error;
raw bytes are never included in the error text.

For a `google.protobuf.Any` envelope, enable `protobuf-any` (which also enables
`protobuf`) and implement `prost::Name` on the target. The `ProtobufAnySerializer`
uses adapter ID `prost-any` and accepts only the exact target
`T::type_url()`. It does not perform registry lookup or dynamic dispatch.

```toml
[dependencies]
bluetape-rs-serialization = { version = "0.5.1", default-features = false, features = ["protobuf-any"] }
prost = { version = "0.14.6", features = ["derive"] }
```

The caller owns `protobuf-v1-<type-schema>` or
`protobuf-any-v1-<type-schema>` namespace isolation, migration, rollback,
eviction, and rebuilding from the source of truth. The default 16 MiB limit is
only a pre-parser payload-byte cap: it does not bound intermediate allocation,
decoded object size, CPU/time, or recursion depth. Trust metadata does not
authenticate payloads or detect tampering. gRPC/tonic transport, a dynamic type
registry, Fory adapter, compression, encryption, and automatic fallback
remain outside this adapter.

## Avro adapter

Enable `avro` on the focused crate and provide the writer schema explicitly.
The dependency is optional and does not enable an adapter by default:

```toml
[dependencies]
bluetape-rs-serialization = { git = "https://github.com/bluetape4k/bluetape-rs", package = "bluetape-rs-serialization", default-features = false, features = ["avro"] }
serde = { version = "1.0", features = ["derive"] }
```

```rust
use bluetape_rs_serialization::{AvroSchema, AvroSerializer, Deserializer, Serializer};

fn main() -> Result<(), bluetape_rs_serialization::SerializationError> {
    let schema = AvroSchema::parse_str(r#"{"type":"long"}"#).map_err(|_| {
        bluetape_rs_serialization::SerializationError::invalid_config(
            "schema",
            "invalid Avro schema",
        )
    })?;
    let serializer = AvroSerializer::<i64>::new(schema)?;
    let payload = serializer.serialize(&42)?;
    assert_eq!(serializer.deserialize(&payload)?, 42);
    Ok(())
}
```

`AvroSerializer::with_schemas` binds independent writer and reader schemas and
checks Apache Avro schema compatibility before returning the adapter. Payloads
are Avro Object Container Files with an explicit writer-schema header. The
adapter supports `AvroCodec::Null` and `AvroCodec::Deflate`; registry lookup,
dynamic type discovery, format fallback, and automatic schema selection are
outside the contract. Use a caller-owned `avro-v1-<type-schema>` namespace and
own schema migration, rollback, eviction, and outer size/time/integrity policy.

## JSON adapter

`JsonSerializer<T>` fixes the target type at compile time and wraps JSON bytes
with the existing serialization metadata contract. Its canonical metadata is
format `json`, content type `application/json`, adapter ID `serde_json`, and
envelope version `1`. The `serialize_to_string` and
`deserialize_unenveloped_from_str` helpers provide compact JSON inspection
without a metadata envelope; they do not replace cache payload encode/decode.

```rust
use bluetape_rs_serialization::{Deserializer, JsonSerializer, Serializer};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Account {
    id: String,
}

fn main() -> Result<(), bluetape_rs_serialization::SerializationError> {
    let serializer = JsonSerializer::<Account>::new_default()?;
    let value = Account { id: "acct-110".to_owned() };
    let payload = serializer.serialize(&value)?;
    assert_eq!(serializer.deserialize(&payload)?, value);

    let compact = serializer.serialize_to_string(&value)?;
    assert_eq!(serializer.deserialize_unenveloped_from_str(&compact)?, value);
    Ok(())
}
```

Choose a caller-owned `json-v1-<type-schema>` namespace and change it when the
schema or envelope contract changes. The caller owns namespace isolation,
rollback, migration, eviction, and rebuilding from the source of truth. The
adapter does not choose a fallback format or type.

The 16 MiB limit checks final serialized bytes and incoming JSON byte length. It
does not bound intermediate allocations, decoded values, CPU/time, or parser
depth; keep `serde_json`'s default recursion guard enabled. Trust metadata does
not authenticate payloads or detect tampering. Callers handling untrusted data
own outer size/time budgets and transport integrity/authentication.

## JSON error handling and observability

| Operation and result | Caller action |
|---|---|
| Envelope decode fails | Apply the cache owner's policy; a failed entry may be treated as a cache miss and rebuilt from the source of truth. |
| Envelope encode fails | Keep the previous cache entry; do not replace a valid value with a failed write. |
| Unenveloped string inspection fails | Reject the inspection result; it has no cache effect. |

Returned JSON strings or payloads may contain sensitive values and terminal
control characters. Redact or escape them before logging or terminal output.
The library does not log automatically. If the caller adds telemetry, allow only
the format, adapter, envelope version, operation, and static reason as fields or
labels. Never log raw payloads or strings, or use schema/type names in log
fields or metric labels.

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
    PostcardSerializer, SerializedPayload, SerializationError,
    test_support::{assert_cache_payload_boundary, assert_malformed, assert_round_trip},
};

fn main() -> Result<(), SerializationError> {
    let serializer = PostcardSerializer::<Option<String>>::new_default()?;
    let value = Some("cache value".to_owned());
    let payload = assert_round_trip(&serializer, &value);
    assert_cache_payload_boundary(&payload, serializer.config().max_payload_size());

    let bytes = vec![0x80];
    let metadata = serializer.config().metadata_for_size(bytes.len())?;
    let malformed = SerializedPayload::new(bytes, metadata)?;
    assert_malformed(&serializer, &malformed);
    Ok(())
}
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

Treat metadata mismatch, malformed bytes, Any type-URL mismatch, and oversized
payloads as a cache miss. The cache owner should evict the entry, rebuild it
from the source of truth, and alert according to its operational policy. The
adapter does not silently retry another format or version.

Roll out a new namespace in this order:

1. Switch the new writer to `protobuf-v1-*` or `protobuf-any-v1-*`.
2. Switch the verified reader to the same namespace.
3. Observe the intentional cache miss and rebuild the typed payload.
4. Execute the defined rollback trigger when metadata, type URL, or fixture
   checksum evidence disagrees.

The cache owner must record writer/reader owner, namespace, observation command,
rollback trigger, and rebuild result. A simultaneous writer/reader rollout is
never inferred from one side changing. Raw payload bytes, Any values, type URLs,
and schema names must not be logged.

`UnsafeLegacyCompatibility` remains migration-only vocabulary and is rejected by this adapter. `AllowListedTypes` is also rejected because Postcard never selects runtime types.

## Verification and scope

The Postcard, JSON, Protobuf, and Avro adapters have focused round-trip,
malformed-input, exact-limit, metadata-ordering, feature-boundary, and
payload-redaction tests. The Protobuf benchmark harness reuses the checked-in
six-fixture source and checksum manifest, records the selected feature command,
and keeps the `0.5.0` baseline artifacts untouched. Its local CSV/Markdown/raw
output is a reproducible comparison baseline, not a performance-superiority
claim or a cross-language compatibility result. Protobuf Any is excluded from
the comparable table because its envelope has a different wire shape.

Apache Fory and cross-repository benchmark results remain separate `0.5.x`
work. Testcontainers, SQL/SQLx integration, resilience policies, and cache
coordination remain later milestones.
