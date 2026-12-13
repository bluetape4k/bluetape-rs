//! benchmark 전용 checked-in Protobuf message fixture입니다.
//!
//! `protoc` 또는 `prost-build`를 실행하지 않고 compile-time derive만 사용해
//! 기존 six-fixture source와 동일한 field/tag mapping을 고정합니다.

#[derive(Clone, PartialEq, prost::Message)]
pub struct NestedChild {
    #[prost(bool, tag = "1")]
    pub enabled: bool,
    #[prost(string, repeated, tag = "2")]
    pub tags: Vec<String>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct SmallNestedDto {
    #[prost(uint64, tag = "1")]
    pub id: u64,
    #[prost(string, tag = "2")]
    pub name: String,
    #[prost(message, optional, tag = "3")]
    pub child: Option<NestedChild>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct CollectionItem {
    #[prost(uint32, tag = "1")]
    pub id: u32,
    #[prost(string, tag = "2")]
    pub value: String,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct CollectionPayload {
    #[prost(message, repeated, tag = "1")]
    pub items: Vec<CollectionItem>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct UnicodePayload {
    #[prost(string, tag = "1")]
    pub title: String,
    #[prost(string, repeated, tag = "2")]
    pub paragraphs: Vec<String>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct NumericPayload {
    #[prost(int64, repeated, tag = "1")]
    pub signed: Vec<i64>,
    #[prost(uint64, repeated, tag = "2")]
    pub unsigned: Vec<u64>,
    #[prost(double, repeated, tag = "3")]
    pub ratios: Vec<f64>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct OptionalString {
    #[prost(string, optional, tag = "1")]
    pub value: Option<String>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct OptionalPayload {
    #[prost(string, optional, tag = "1")]
    pub present: Option<String>,
    #[prost(uint64, optional, tag = "2")]
    pub absent: Option<u64>,
    #[prost(message, repeated, tag = "3")]
    pub mixed: Vec<OptionalString>,
    #[prost(message, optional, tag = "4")]
    pub nested: Option<NestedChild>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct CacheRecord {
    #[prost(string, tag = "1")]
    pub key: String,
    #[prost(string, tag = "2")]
    pub value: String,
    #[prost(uint32, tag = "3")]
    pub version: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MediumCachePayload {
    #[prost(string, tag = "1")]
    pub namespace: String,
    #[prost(string, tag = "2")]
    pub cache_key: String,
    #[prost(string, repeated, tag = "3")]
    pub tags: Vec<String>,
    #[prost(message, repeated, tag = "4")]
    pub records: Vec<CacheRecord>,
}
