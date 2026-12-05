//! Rust backend primitives for the bluetape ecosystem.
//!
//! This root crate is a small convenience facade over the foundation crates
//! shipped in the first release. Use the focused crates directly when a smaller
//! dependency surface is preferred.
//!
//! Postcard binary adapter는 `serialization-postcard` feature 뒤에서 opt-in으로
//! 제공합니다.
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
