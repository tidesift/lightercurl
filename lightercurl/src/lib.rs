#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate, as `Cargo.toml` declares it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Transport-blind Sans-I/O protocol layer for Lighter's API.
pub use lightercurl_proto as proto;
/// Pure Lighter API wire data models.
pub use lightercurl_types as types;

#[cfg(test)]
mod tests {
  use super::VERSION;

  #[test]
  fn version_is_non_empty() {
    assert!(!VERSION.is_empty());
  }
}
