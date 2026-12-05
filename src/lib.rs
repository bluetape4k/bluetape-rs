//! Rust backend primitives for the bluetape ecosystem.
//!
//! 이 crate는 foundation crate를 한 번에 선택할 수 있는 작은 root facade입니다.
//! 의존성 범위를 줄여야 하면 focused crate를 직접 사용하세요.
//!
//! `0.5.0` serialization은 cache-first binary contract를 유지합니다.
//! Feature의 책임은 다음과 같습니다.
//!
//! - `serialization`: serialization contract와 metadata type을 노출합니다.
//! - `serialization-postcard`: `postcard` format을 명시적으로 선택하고
//!   typed binary adapter를 노출합니다.
//! - `serialization-test-support`: framework-free test assertion만 추가하며
//!   binary format이나 cache 정책을 선택하지 않습니다.
//!
//! `PostcardSerializer<T>`는 format, adapter ID, envelope version `1`과
//! `StaticallyTyped` trust profile을 기본값으로 사용합니다. `TrustedInternal`도
//! 내부 payload에 사용할 수 있지만 untrusted input의 resource limit, cache miss,
//! eviction, rollback, schema migration은 caller가 소유합니다. Postcard는
//! self-describing format이 아니므로 caller-owned `postcard-v1` namespace를
//! 사용하고 schema 또는 envelope contract가 바뀌면 namespace를 변경하세요.
//! Automatic format detection, dynamic type registry, fallback, JSON/Protobuf/
//! Avro/Fory adapter, cross-language compatibility는 이 milestone의 범위가
//! 아닙니다.
//!
//! `serialization-postcard`를 켜면 다음처럼 binary format을 명시적으로
//! 선택합니다.
//!
//! ```
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! #[cfg(feature = "serialization-postcard")]
//! {
//!     use bluetape_rs::serialization::PostcardSerializer;
//!     let _serializer = PostcardSerializer::<u32>::new_default()?;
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
