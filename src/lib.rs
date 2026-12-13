//! Rust backend primitives for the bluetape ecosystem.
//!
//! 이 crate는 foundation crate를 한 번에 선택할 수 있는 작은 root facade입니다.
//! 의존성 범위를 줄여야 하면 focused crate를 직접 사용하세요.
//!
//! `0.5.0` serialization foundation은 cache-first binary contract를
//! 제공합니다. JSON, Protobuf, Avro adapter는 각각 `serialization-json`,
//! `serialization-protobuf`, `serialization-avro` feature로 선택하며 기본
//! feature에는 포함하지 않습니다. Feature의 책임은 다음과 같습니다.
//!
//! - `serialization`: serialization contract와 metadata type을 노출합니다.
//! - `serialization-postcard`: `postcard` format을 명시적으로 선택하고
//!   typed binary adapter를 노출합니다.
//! - `serialization-json`: `serde_json`을 사용하는 typed JSON bytes adapter를
//!   명시적으로 선택합니다. `JsonSerializer<T>`의 type은 caller가 compile-time에
//!   고정하며 payload bytes가 Rust type을 선택하지 않습니다.
//! - `serialization-protobuf`: `prost::Message` target을 compile-time에 고정하는
//!   typed Protobuf adapter를 명시적으로 선택합니다. Serde derive는 요구하지
//!   않으며, `google.protobuf.Any`는 별도의 `serialization-protobuf-any`
//!   feature에서만 노출합니다.
//! - `serialization-avro`: caller가 제공한 writer/reader schema에 고정하는
//!   schema-first Apache Avro adapter를 명시적으로 선택합니다. Object Container
//!   File header의 writer schema와 reader schema resolution을 사용하며,
//!   dynamic registry나 fallback은 제공하지 않습니다.
//! - `serialization-test-support`: framework-free test assertion만 추가하며
//!   format이나 cache 정책을 선택하지 않습니다.
//!
//! `PostcardSerializer<T>`는 format, adapter ID, envelope version `1`과
//! `StaticallyTyped` trust profile을 기본값으로 사용합니다. `TrustedInternal`도
//! 내부 payload에 사용할 수 있지만 untrusted input의 resource limit, cache miss,
//! eviction, rollback, schema migration은 caller가 소유합니다. Postcard는
//! self-describing format이 아니므로 caller-owned `postcard-v1` namespace를
//! 사용하고 schema 또는 envelope contract가 바뀌면 namespace를 변경하세요.
//! `serialization-json`도 cache namespace, migration, eviction, fallback을
//! 관리하지 않습니다. Caller는 type schema에 맞는 `json-v1-<type-schema>`
//! namespace와 rollback을 소유합니다. Protobuf adapter도
//! `protobuf-v1-<type-schema>` namespace와 같은 caller-owned 정책을 사용하며,
//! `serialization-protobuf-any`는 exact type URL만 허용합니다. Automatic format
//! detection, dynamic type registry, fallback, gRPC/tonic transport, Fory adapter,
//! cross-language compatibility는 제공하지 않습니다. Avro는 caller가 고정한
//! schema가 있을 때만 선택할 수 있습니다.
//!
//! `serialization-postcard`를 켜면 다음처럼 binary format을 명시적으로
//! 선택합니다.
//!
//! ```rust
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! #[cfg(feature = "serialization-postcard")]
//! {
//!     use bluetape_rs::serialization::PostcardSerializer;
//!     let _serializer = PostcardSerializer::<u32>::new_default()?;
//! }
//! # Ok(())
//! # }
//! ```

//! Avro schema-first adapter가 필요한 경우 root facade에서
//! `features = ["serialization-avro"]`를 선택합니다. Writer schema와 reader
//! schema는 caller가 명시하며, schema evolution은
//! `AvroSerializer::with_schemas`로 고정합니다.
//!
//! ```toml
//! bluetape-rs = { version = "0.5.3", default-features = false, features = ["serialization-avro"] }
//! ```
//!
//! ```rust
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! #[cfg(feature = "serialization-avro")]
//! {
//!     use bluetape_rs::serialization::{AvroSchema, AvroSerializer, Deserializer, Serializer};
//!     let schema = AvroSchema::parse_str(r#"{"type":"long"}"#)?;
//!     let serializer = AvroSerializer::<i64>::new(schema)?;
//!     let payload = serializer.serialize(&42)?;
//!     assert_eq!(serializer.deserialize(&payload)?, 42);
//! }
//! # Ok(())
//! # }
//! ```

//! `serialization-protobuf`를 켜면 `prost::Message` target을 다음처럼
//! compile-time에 고정합니다. 실제 application DTO에는 별도의 `prost` derive
//! dependency가 필요합니다.
//!
//! ```rust
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! #[cfg(feature = "serialization-protobuf")]
//! {
//!     use bluetape_rs::serialization::ProtobufSerializer;
//!
//!     let adapter = ProtobufSerializer::<u32>::new_default()?;
//!     let payload = adapter.serialize_message(&42)?;
//!     assert_eq!(adapter.deserialize_message(&payload)?, 42);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! `serialization-protobuf-any`는 `google.protobuf.Any` envelope와
//! `prost::Name::type_url()` exact match를 추가합니다. Type URL, namespace,
//! migration, rollback, eviction, outer resource limit은 caller가 소유합니다.
//! 16 MiB는 parser 호출 전 payload byte cap일 뿐 intermediate allocation,
//! decoded size, CPU/시간, parser depth의 hard bound가 아니며 trust metadata는
//! payload authentication이나 integrity protection을 제공하지 않습니다.
//!
//! JSON bytes adapter가 필요한 경우 root facade에서
//! `features = ["serialization-json"]`를 선택합니다. 이 feature는 default가
//! 아니며 `serialization` contract와 `JsonSerializer<T>`만 추가합니다.
//!
//! ```toml
//! bluetape-rs = { version = "0.5", default-features = false, features = ["serialization-json"] }
//! ```
//!
//! JSON bytes adapter로 typed value를 직렬화하고 역직렬화하며, envelope 없는
//! compact JSON text를 확인할 수 있습니다.
//!
//! ```rust
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! #[cfg(feature = "serialization-json")]
//! {
//!     use bluetape_rs::serialization::{Deserializer, JsonSerializer, Serializer};
//!
//!     let serializer = JsonSerializer::<String>::new_default()?;
//!     let value = "cache value".to_owned();
//!     let payload = serializer.serialize(&value)?;
//!     assert_eq!(serializer.deserialize(&payload)?, value);
//!
//!     let compact = serializer.serialize_to_string(&value)?;
//!     assert_eq!(compact, "\"cache value\"");
//!     assert_eq!(serializer.deserialize_unenveloped_from_str(&compact)?, value);
//! }
//! # Ok(())
//! # }
//! ```

#[cfg(feature = "async")]
pub use bluetape_rs_async as async_utils;
#[cfg(feature = "codec")]
pub use bluetape_rs_codec as codec;
#[cfg(feature = "collections")]
pub use bluetape_rs_collections as collections;
#[cfg(feature = "compression")]
pub use bluetape_rs_compression as compression;
#[cfg(feature = "core")]
pub use bluetape_rs_core as core;
#[cfg(feature = "logging")]
pub use bluetape_rs_logging as logging;
#[cfg(feature = "serialization")]
pub use bluetape_rs_serialization as serialization;
#[cfg(feature = "test")]
pub use bluetape_rs_test as test;
