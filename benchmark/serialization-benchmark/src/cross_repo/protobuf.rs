//! Typed `prost::Message` envelopes for the cross-repository benchmark.

use super::fixtures::{
    CachePayload, CacheRecord, CollectionItem, CollectionPayload, NestedChild, NestedDto,
    NumericPayload, OptionalAbsentPayload, OptionalNested, OptionalNullPayload, SchemaV1Payload,
    SchemaV2Payload, TypedFixture, UnicodePayload,
};
use prost::{Message, Oneof};

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufFixtureEnvelope {
    #[prost(string, tag = "1")]
    pub(crate) fixture_id: String,
    #[prost(
        oneof = "protobuf_fixture_envelope::Payload",
        tags = "2, 3, 4, 5, 6, 7, 8, 9, 10"
    )]
    pub(crate) payload: Option<protobuf_fixture_envelope::Payload>,
}

pub(crate) mod protobuf_fixture_envelope {
    use super::*;

    #[derive(Clone, PartialEq, Oneof)]
    pub(crate) enum Payload {
        #[prost(message, tag = "2")]
        Nested(ProtobufNestedDto),
        #[prost(message, tag = "3")]
        Collection(ProtobufCollectionPayload),
        #[prost(message, tag = "4")]
        Unicode(ProtobufUnicodePayload),
        #[prost(message, tag = "5")]
        Numeric(ProtobufNumericPayload),
        #[prost(message, tag = "6")]
        OptionalAbsent(ProtobufOptionalAbsentPayload),
        #[prost(message, tag = "7")]
        OptionalNull(ProtobufOptionalNullPayload),
        #[prost(message, tag = "8")]
        Cache(ProtobufCachePayload),
        #[prost(message, tag = "9")]
        SchemaV1(ProtobufSchemaV1Payload),
        #[prost(message, tag = "10")]
        SchemaV2(ProtobufSchemaV2Payload),
    }
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufNestedChild {
    #[prost(bool, tag = "1")]
    enabled: bool,
    #[prost(string, repeated, tag = "2")]
    tags: Vec<String>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufNestedDto {
    #[prost(message, optional, tag = "1")]
    child: Option<ProtobufNestedChild>,
    #[prost(int64, tag = "2")]
    id: i64,
    #[prost(string, tag = "3")]
    name: String,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufCollectionItem {
    #[prost(int64, tag = "1")]
    id: i64,
    #[prost(string, tag = "2")]
    value: String,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufCollectionPayload {
    #[prost(message, repeated, tag = "1")]
    items: Vec<ProtobufCollectionItem>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufUnicodePayload {
    #[prost(string, repeated, tag = "1")]
    paragraphs: Vec<String>,
    #[prost(string, repeated, tag = "2")]
    payload_blocks: Vec<String>,
    #[prost(string, tag = "3")]
    title: String,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufNumericPayload {
    #[prost(string, repeated, tag = "1")]
    decimal_strings: Vec<String>,
    #[prost(int64, repeated, tag = "2")]
    minor_units: Vec<i64>,
    #[prost(string, repeated, tag = "3")]
    payload_blocks: Vec<String>,
    #[prost(int64, repeated, tag = "4")]
    signed: Vec<i64>,
    #[prost(uint64, repeated, tag = "5")]
    unsigned: Vec<u64>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufOptionalValue {
    #[prost(string, optional, tag = "1")]
    value: Option<String>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufOptionalNested {
    #[prost(bool, tag = "1")]
    enabled: bool,
    #[prost(string, repeated, tag = "2")]
    tags: Vec<String>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufOptionalAbsentPayload {
    #[prost(message, repeated, tag = "1")]
    mixed: Vec<ProtobufOptionalValue>,
    #[prost(message, optional, tag = "2")]
    nested: Option<ProtobufOptionalNested>,
    #[prost(string, tag = "3")]
    present: String,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufOptionalNullPayload {
    #[prost(string, optional, tag = "1")]
    absent: Option<String>,
    #[prost(message, repeated, tag = "2")]
    mixed: Vec<ProtobufOptionalValue>,
    #[prost(message, optional, tag = "3")]
    nested: Option<ProtobufOptionalNested>,
    #[prost(string, tag = "4")]
    present: String,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufCacheRecord {
    #[prost(string, tag = "1")]
    key: String,
    #[prost(string, tag = "2")]
    value: String,
    #[prost(int64, tag = "3")]
    version: i64,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufCachePayload {
    #[prost(string, tag = "1")]
    cache_key: String,
    #[prost(string, tag = "2")]
    namespace: String,
    #[prost(int64, tag = "3")]
    record_count: i64,
    #[prost(message, repeated, tag = "4")]
    records: Vec<ProtobufCacheRecord>,
    #[prost(string, repeated, tag = "5")]
    tags: Vec<String>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufSchemaV1Payload {
    #[prost(int64, tag = "1")]
    id: i64,
    #[prost(string, tag = "2")]
    name: String,
    #[prost(string, repeated, tag = "3")]
    tags: Vec<String>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct ProtobufSchemaV2Payload {
    #[prost(int64, tag = "1")]
    id: i64,
    #[prost(string, tag = "2")]
    legacy_label: String,
    #[prost(string, tag = "3")]
    name: String,
    #[prost(string, tag = "4")]
    region: String,
    #[prost(string, repeated, tag = "5")]
    tags: Vec<String>,
}

pub(crate) fn encode_fixture(fixture: &TypedFixture) -> ProtobufFixtureEnvelope {
    let payload = match fixture {
        TypedFixture::Nested(value) => protobuf_fixture_envelope::Payload::Nested(value.into()),
        TypedFixture::Collection(value) => {
            protobuf_fixture_envelope::Payload::Collection(value.into())
        }
        TypedFixture::Unicode(value) => protobuf_fixture_envelope::Payload::Unicode(value.into()),
        TypedFixture::Numeric(value) => protobuf_fixture_envelope::Payload::Numeric(value.into()),
        TypedFixture::OptionalAbsent(value) => {
            protobuf_fixture_envelope::Payload::OptionalAbsent(value.into())
        }
        TypedFixture::OptionalNull(value) => {
            protobuf_fixture_envelope::Payload::OptionalNull(value.into())
        }
        TypedFixture::Cache(value) => protobuf_fixture_envelope::Payload::Cache(value.into()),
        TypedFixture::SchemaV1(value) => protobuf_fixture_envelope::Payload::SchemaV1(value.into()),
        TypedFixture::SchemaV2(value) => protobuf_fixture_envelope::Payload::SchemaV2(value.into()),
    };
    ProtobufFixtureEnvelope {
        fixture_id: fixture.fixture_id().to_owned(),
        payload: Some(payload),
    }
}

pub(crate) fn decode_fixture(
    envelope: ProtobufFixtureEnvelope,
    expected_fixture_id: &str,
) -> Result<TypedFixture, String> {
    let encoded_fixture_id = envelope.fixture_id;
    if !expected_fixture_id.is_empty() && encoded_fixture_id != expected_fixture_id {
        return Err("protobuf fixture id does not match encoded payload".to_owned());
    }
    let payload = envelope
        .payload
        .ok_or_else(|| "protobuf payload variant is missing".to_owned())?;
    let fixture = match payload {
        protobuf_fixture_envelope::Payload::Nested(value) => {
            TypedFixture::Nested(value.try_into()?)
        }
        protobuf_fixture_envelope::Payload::Collection(value) => {
            TypedFixture::Collection(value.into())
        }
        protobuf_fixture_envelope::Payload::Unicode(value) => TypedFixture::Unicode(value.into()),
        protobuf_fixture_envelope::Payload::Numeric(value) => TypedFixture::Numeric(value.into()),
        protobuf_fixture_envelope::Payload::OptionalAbsent(value) => {
            TypedFixture::OptionalAbsent(value.try_into()?)
        }
        protobuf_fixture_envelope::Payload::OptionalNull(value) => {
            TypedFixture::OptionalNull(value.try_into()?)
        }
        protobuf_fixture_envelope::Payload::Cache(value) => TypedFixture::Cache(value.into()),
        protobuf_fixture_envelope::Payload::SchemaV1(value) => TypedFixture::SchemaV1(value.into()),
        protobuf_fixture_envelope::Payload::SchemaV2(value) => TypedFixture::SchemaV2(value.into()),
    };
    if !encoded_fixture_id.is_empty() && fixture.fixture_id() != encoded_fixture_id {
        return Err("protobuf payload variant does not match envelope fixture id".to_owned());
    }
    if !expected_fixture_id.is_empty() && fixture.fixture_id() != expected_fixture_id {
        return Err("protobuf payload variant does not match fixture id".to_owned());
    }
    Ok(fixture)
}

impl From<&NestedChild> for ProtobufNestedChild {
    fn from(value: &NestedChild) -> Self {
        Self {
            enabled: value.enabled,
            tags: value.tags.clone(),
        }
    }
}

impl From<ProtobufNestedChild> for NestedChild {
    fn from(value: ProtobufNestedChild) -> Self {
        Self {
            enabled: value.enabled,
            tags: value.tags,
        }
    }
}

impl From<&NestedDto> for ProtobufNestedDto {
    fn from(value: &NestedDto) -> Self {
        Self {
            child: Some((&value.child).into()),
            id: value.id,
            name: value.name.clone(),
        }
    }
}

impl TryFrom<ProtobufNestedDto> for NestedDto {
    type Error = String;

    fn try_from(value: ProtobufNestedDto) -> Result<Self, Self::Error> {
        Ok(Self {
            child: value
                .child
                .ok_or_else(|| "protobuf nested child is missing".to_owned())?
                .into(),
            id: value.id,
            name: value.name,
        })
    }
}

impl From<&CollectionItem> for ProtobufCollectionItem {
    fn from(value: &CollectionItem) -> Self {
        Self {
            id: value.id,
            value: value.value.clone(),
        }
    }
}

impl From<ProtobufCollectionItem> for CollectionItem {
    fn from(value: ProtobufCollectionItem) -> Self {
        Self {
            id: value.id,
            value: value.value,
        }
    }
}

impl From<&CollectionPayload> for ProtobufCollectionPayload {
    fn from(value: &CollectionPayload) -> Self {
        Self {
            items: value.items.iter().map(Into::into).collect(),
        }
    }
}

impl From<ProtobufCollectionPayload> for CollectionPayload {
    fn from(value: ProtobufCollectionPayload) -> Self {
        Self {
            items: value.items.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<&UnicodePayload> for ProtobufUnicodePayload {
    fn from(value: &UnicodePayload) -> Self {
        Self {
            paragraphs: value.paragraphs.clone(),
            payload_blocks: value.payload_blocks.clone(),
            title: value.title.clone(),
        }
    }
}

impl From<ProtobufUnicodePayload> for UnicodePayload {
    fn from(value: ProtobufUnicodePayload) -> Self {
        Self {
            paragraphs: value.paragraphs,
            payload_blocks: value.payload_blocks,
            title: value.title,
        }
    }
}

impl From<&NumericPayload> for ProtobufNumericPayload {
    fn from(value: &NumericPayload) -> Self {
        Self {
            decimal_strings: value.decimal_strings.clone(),
            minor_units: value.minor_units.clone(),
            payload_blocks: value.payload_blocks.clone(),
            signed: value.signed.clone(),
            unsigned: value.unsigned.clone(),
        }
    }
}

impl From<ProtobufNumericPayload> for NumericPayload {
    fn from(value: ProtobufNumericPayload) -> Self {
        Self {
            decimal_strings: value.decimal_strings,
            minor_units: value.minor_units,
            payload_blocks: value.payload_blocks,
            signed: value.signed,
            unsigned: value.unsigned,
        }
    }
}

impl From<&OptionalNested> for ProtobufOptionalNested {
    fn from(value: &OptionalNested) -> Self {
        Self {
            enabled: value.enabled,
            tags: value.tags.clone(),
        }
    }
}

impl From<ProtobufOptionalNested> for OptionalNested {
    fn from(value: ProtobufOptionalNested) -> Self {
        Self {
            enabled: value.enabled,
            tags: value.tags,
        }
    }
}

impl From<&Option<String>> for ProtobufOptionalValue {
    fn from(value: &Option<String>) -> Self {
        Self {
            value: value.clone(),
        }
    }
}

impl From<ProtobufOptionalValue> for Option<String> {
    fn from(value: ProtobufOptionalValue) -> Self {
        value.value
    }
}

impl From<&OptionalAbsentPayload> for ProtobufOptionalAbsentPayload {
    fn from(value: &OptionalAbsentPayload) -> Self {
        Self {
            mixed: value.mixed.iter().map(Into::into).collect(),
            nested: Some((&value.nested).into()),
            present: value.present.clone(),
        }
    }
}

impl TryFrom<ProtobufOptionalAbsentPayload> for OptionalAbsentPayload {
    type Error = String;

    fn try_from(value: ProtobufOptionalAbsentPayload) -> Result<Self, Self::Error> {
        Ok(Self {
            mixed: value.mixed.into_iter().map(Into::into).collect(),
            nested: value
                .nested
                .ok_or_else(|| "protobuf optional-absent nested is missing".to_owned())?
                .into(),
            present: value.present,
        })
    }
}

impl From<&OptionalNullPayload> for ProtobufOptionalNullPayload {
    fn from(value: &OptionalNullPayload) -> Self {
        Self {
            absent: value.absent.clone(),
            mixed: value.mixed.iter().map(Into::into).collect(),
            nested: Some((&value.nested).into()),
            present: value.present.clone(),
        }
    }
}

impl TryFrom<ProtobufOptionalNullPayload> for OptionalNullPayload {
    type Error = String;

    fn try_from(value: ProtobufOptionalNullPayload) -> Result<Self, Self::Error> {
        Ok(Self {
            absent: value.absent,
            mixed: value.mixed.into_iter().map(Into::into).collect(),
            nested: value
                .nested
                .ok_or_else(|| "protobuf optional-null nested is missing".to_owned())?
                .into(),
            present: value.present,
        })
    }
}

impl From<&CacheRecord> for ProtobufCacheRecord {
    fn from(value: &CacheRecord) -> Self {
        Self {
            key: value.key.clone(),
            value: value.value.clone(),
            version: value.version,
        }
    }
}

impl From<ProtobufCacheRecord> for CacheRecord {
    fn from(value: ProtobufCacheRecord) -> Self {
        Self {
            key: value.key,
            value: value.value,
            version: value.version,
        }
    }
}

impl From<&CachePayload> for ProtobufCachePayload {
    fn from(value: &CachePayload) -> Self {
        Self {
            cache_key: value.cache_key.clone(),
            namespace: value.namespace.clone(),
            record_count: value.record_count,
            records: value.records.iter().map(Into::into).collect(),
            tags: value.tags.clone(),
        }
    }
}

impl From<ProtobufCachePayload> for CachePayload {
    fn from(value: ProtobufCachePayload) -> Self {
        Self {
            cache_key: value.cache_key,
            namespace: value.namespace,
            record_count: value.record_count,
            records: value.records.into_iter().map(Into::into).collect(),
            tags: value.tags,
        }
    }
}

impl From<&SchemaV1Payload> for ProtobufSchemaV1Payload {
    fn from(value: &SchemaV1Payload) -> Self {
        Self {
            id: value.id,
            name: value.name.clone(),
            tags: value.tags.clone(),
        }
    }
}

impl From<ProtobufSchemaV1Payload> for SchemaV1Payload {
    fn from(value: ProtobufSchemaV1Payload) -> Self {
        Self {
            id: value.id,
            name: value.name,
            tags: value.tags,
        }
    }
}

impl From<&SchemaV2Payload> for ProtobufSchemaV2Payload {
    fn from(value: &SchemaV2Payload) -> Self {
        Self {
            id: value.id,
            legacy_label: value.legacy_label.clone(),
            name: value.name.clone(),
            region: value.region.clone(),
            tags: value.tags.clone(),
        }
    }
}

impl From<ProtobufSchemaV2Payload> for SchemaV2Payload {
    fn from(value: ProtobufSchemaV2Payload) -> Self {
        Self {
            id: value.id,
            legacy_label: value.legacy_label,
            name: value.name,
            region: value.region,
            tags: value.tags,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_required_nested_message_is_rejected() {
        let fixture = TypedFixture::Nested(NestedDto {
            child: NestedChild {
                enabled: true,
                tags: vec!["typed".to_owned()],
            },
            id: 7,
            name: "fixture".to_owned(),
        });
        let fixture_id = fixture.fixture_id();
        let mut envelope = encode_fixture(&fixture);
        match envelope.payload.as_mut() {
            Some(protobuf_fixture_envelope::Payload::Nested(payload)) => {
                payload.child = None;
            }
            _ => panic!("nested fixture must encode to the nested protobuf variant"),
        }
        assert!(decode_fixture(envelope, fixture_id).is_err());
    }
}
