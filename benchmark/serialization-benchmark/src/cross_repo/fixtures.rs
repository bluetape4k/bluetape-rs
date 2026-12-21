//! Typed fixture DTOs and constants shared by the #121 contract runner.

use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestedChild {
    pub enabled: bool,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestedDto {
    pub child: NestedChild,
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectionItem {
    pub id: i64,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectionPayload {
    pub items: Vec<CollectionItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnicodePayload {
    pub paragraphs: Vec<String>,
    pub payload_blocks: Vec<String>,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericPayload {
    pub decimal_strings: Vec<String>,
    pub minor_units: Vec<i64>,
    pub payload_blocks: Vec<String>,
    pub signed: Vec<i64>,
    pub unsigned: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionalNested {
    pub enabled: bool,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionalAbsentPayload {
    pub mixed: Vec<Option<String>>,
    pub nested: OptionalNested,
    pub present: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionalNullPayload {
    pub absent: Option<String>,
    pub mixed: Vec<Option<String>>,
    pub nested: OptionalNested,
    pub present: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CacheRecord {
    pub key: String,
    pub value: String,
    pub version: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CachePayload {
    pub cache_key: String,
    pub namespace: String,
    pub record_count: i64,
    pub records: Vec<CacheRecord>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaV1Payload {
    pub id: i64,
    pub name: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaV2Payload {
    pub id: i64,
    pub legacy_label: String,
    pub name: String,
    pub region: String,
    pub tags: Vec<String>,
}

/// The typed Rust representation of one canonical fixture.
///
/// This enum retains the fixture's canonical DTO shape for contract comparison.
/// `deny_unknown_fields` on every DTO keeps untagged decoding from silently
/// accepting a sibling shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TypedFixture {
    Nested(NestedDto),
    Collection(CollectionPayload),
    Unicode(UnicodePayload),
    Numeric(NumericPayload),
    OptionalAbsent(OptionalAbsentPayload),
    OptionalNull(OptionalNullPayload),
    Cache(CachePayload),
    SchemaV1(SchemaV1Payload),
    SchemaV2(SchemaV2Payload),
}

impl TypedFixture {
    #[must_use]
    pub const fn fixture_id(&self) -> &'static str {
        match self {
            Self::Nested(_) => FIXTURE_IDS[0],
            Self::Collection(_) => FIXTURE_IDS[1],
            Self::Unicode(_) => FIXTURE_IDS[2],
            Self::Numeric(_) => FIXTURE_IDS[3],
            Self::OptionalAbsent(_) => FIXTURE_IDS[4],
            Self::OptionalNull(_) => FIXTURE_IDS[5],
            Self::Cache(_) => FIXTURE_IDS[6],
            Self::SchemaV1(_) => FIXTURE_IDS[7],
            Self::SchemaV2(_) => FIXTURE_IDS[8],
        }
    }

    #[must_use]
    pub fn canonical_value(&self) -> serde_json::Value {
        serde_json::to_value(self).expect("typed fixture DTOs must serialize")
    }
}

/// A self-describing transport form used by formats that cannot reliably decode
/// an untagged serde enum (notably postcard). Each variant still contains its
/// concrete fixture DTO; the tag is only a deterministic wire discriminator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaggedFixture {
    Nested(NestedDto),
    Collection(CollectionPayload),
    Unicode(UnicodePayload),
    Numeric(NumericPayload),
    OptionalAbsent(OptionalAbsentPayload),
    OptionalNull(OptionalNullPayload),
    Cache(CachePayload),
    SchemaV1(SchemaV1Payload),
    SchemaV2(SchemaV2Payload),
}

impl From<&TypedFixture> for TaggedFixture {
    fn from(value: &TypedFixture) -> Self {
        match value {
            TypedFixture::Nested(value) => Self::Nested(value.clone()),
            TypedFixture::Collection(value) => Self::Collection(value.clone()),
            TypedFixture::Unicode(value) => Self::Unicode(value.clone()),
            TypedFixture::Numeric(value) => Self::Numeric(value.clone()),
            TypedFixture::OptionalAbsent(value) => Self::OptionalAbsent(value.clone()),
            TypedFixture::OptionalNull(value) => Self::OptionalNull(value.clone()),
            TypedFixture::Cache(value) => Self::Cache(value.clone()),
            TypedFixture::SchemaV1(value) => Self::SchemaV1(value.clone()),
            TypedFixture::SchemaV2(value) => Self::SchemaV2(value.clone()),
        }
    }
}

impl From<TaggedFixture> for TypedFixture {
    fn from(value: TaggedFixture) -> Self {
        match value {
            TaggedFixture::Nested(value) => Self::Nested(value),
            TaggedFixture::Collection(value) => Self::Collection(value),
            TaggedFixture::Unicode(value) => Self::Unicode(value),
            TaggedFixture::Numeric(value) => Self::Numeric(value),
            TaggedFixture::OptionalAbsent(value) => Self::OptionalAbsent(value),
            TaggedFixture::OptionalNull(value) => Self::OptionalNull(value),
            TaggedFixture::Cache(value) => Self::Cache(value),
            TaggedFixture::SchemaV1(value) => Self::SchemaV1(value),
            TaggedFixture::SchemaV2(value) => Self::SchemaV2(value),
        }
    }
}
