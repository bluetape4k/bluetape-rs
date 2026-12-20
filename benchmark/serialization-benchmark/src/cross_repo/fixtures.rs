//! Typed names and constants shared by the #121 contract validator.

/// The nine fixture IDs fixed by the #120 handoff, in source order.
pub const FIXTURE_IDS: [&str; 9] = [
    "serde-small-nested-v1",
    "serde-collection-list-v1",
    "serde-unicode-text-v1",
    "serde-numeric-heavy-v1",
    "serde-optional-null-v1-absent",
    "serde-optional-null-v1-null",
    "serde-medium-cache-v1",
    "serde-schema-evolution-v1",
    "serde-schema-evolution-v2",
];

/// The fifteen stable mapping IDs fixed by the #120 handoff.
pub const MAPPING_IDS: [&str; 15] = [
    "rust-cache-binary-postcard",
    "rust-json-serde",
    "rust-protobuf-prost",
    "rust-avro-apache",
    "rust-fory-unavailable",
    "go-cache-binary-versioned",
    "go-json-serializer",
    "go-protobuf-unavailable",
    "go-avro-unavailable",
    "go-fory-unavailable",
    "jvm-json-jackson",
    "jvm-protobuf-owned",
    "jvm-avro-owned",
    "jvm-cache-binary-family",
    "jvm-fory-fast",
];

/// The six ordinary matrix scenarios.
pub const ORDINARY_SCENARIOS: [&str; 6] = [
    "encode",
    "decode",
    "roundtrip",
    "serialize_then_compress",
    "decompress_then_decode",
    "invalid_truncated_input",
];

/// The four schema-policy directions.
pub const SCHEMA_DIRECTIONS: [&str; 4] = [
    "v1-to-v2/strict",
    "v1-to-v2/lenient",
    "v2-to-v1/strict",
    "v2-to-v1/lenient",
];
