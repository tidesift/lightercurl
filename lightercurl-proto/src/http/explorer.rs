//! Lighter Explorer API HTTP operations (`/blocks`, `/batches`, `/markets`, `/logs`, `/total`).

#[cfg(feature = "serde")]
use std::{format, string::String, vec::Vec};

#[cfg(feature = "serde")]
use lightercurl_types::rest::explorer::{
  ExplorerBatch, ExplorerBlock, ExplorerLog, ExplorerMarket, ExplorerTotalValues,
};
use lightercurl_types::{
  Utf8Bytes,
  ids::{BatchNumber, BlockHeight},
};
#[cfg(feature = "serde")]
use tidecurl_utils::http::{encode_path_segment, push_percent_encoded};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod, Venue},
};

/// `GET /blocks` — Lists recent Lighter rollup blocks from the Explorer API.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
pub struct GetExplorerBlocks {
  /// Optional pagination limit.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  limit: Option<u32>,
  /// Optional pagination offset.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  offset: Option<u32>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExplorerBlocks {
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = Vec<ExplorerBlock>;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/blocks");
    qb.push_opt_display("limit", self.limit);
    qb.push_opt_display("offset", self.offset);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_explorer_response(status, body)
  }
}

/// `GET /blocks/{blockId}` — Fetches a single rollup block by height.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetExplorerBlock {
  /// Target rollup block height.
  height: BlockHeight,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExplorerBlock {
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 5;
  type Output = ExplorerBlock;

  #[inline]
  fn weight_on(&self, venue: Venue) -> u32 {
    match venue {
      Venue::Lighter => Self::WEIGHT,
      Venue::Robinhood => 1,
    }
  }

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let path = format!("/blocks/{}", self.height);
    Ok(EncodedRequest::get(Self::ENDPOINT, path, self.weight()))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_explorer_response(status, body)
  }
}

/// `GET /batches` — Lists recent ZK rollup batches from the Explorer API.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
pub struct GetExplorerBatches {
  /// Optional pagination limit.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  limit: Option<u32>,
  /// Optional pagination offset.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  offset: Option<u32>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExplorerBatches {
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = Vec<ExplorerBatch>;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/batches");
    qb.push_opt_display("limit", self.limit);
    qb.push_opt_display("offset", self.offset);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_explorer_response(status, body)
  }
}

/// `GET /batches/{batchId}` — Fetches a single ZK rollup batch by batch number.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetExplorerBatch {
  /// Target rollup batch number.
  batch_number: BatchNumber,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExplorerBatch {
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = ExplorerBatch;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let path = format!("/batches/{}", self.batch_number);
    Ok(EncodedRequest::get(Self::ENDPOINT, path, self.weight()))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_explorer_response(status, body)
  }
}

/// `GET /markets` — Lists market identifiers registered in the Explorer API.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetExplorerMarkets;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExplorerMarkets {
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = Vec<ExplorerMarket>;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/markets",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_explorer_response(status, body)
  }
}

/// `GET /total` — Fetches aggregate rollup totals (blocks, batches, transactions) from Explorer.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetExplorerTotal;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExplorerTotal {
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = ExplorerTotalValues;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(Self::ENDPOINT, "/total", self.weight()))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_explorer_response(status, body)
  }
}

/// `GET /logs/{hash}` — Fetches a single Explorer transaction log by hash.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetExplorerLog {
  /// L2 transaction hash.
  #[view(new(into), get(const = false))]
  hash: Utf8Bytes,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExplorerLog {
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 1;
  type Output = ExplorerLog<serde_json::Value>;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.hash.is_empty() {
      return Err(EncodeError::InvalidInput("log hash must not be empty"));
    }
    let path = encode_path_segment("/logs/", self.hash.as_str());
    Ok(EncodedRequest::get(Self::ENDPOINT, path, self.weight()))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_explorer_response(status, body)
  }
}

/// `GET /accounts/{param}/logs` — Lists Explorer logs for an account index or L1 address.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetExplorerAccountLogs {
  /// Account index or `0x`-prefixed L1 address string.
  #[view(new(into), get(const = false))]
  param: Utf8Bytes,
  /// Optional pagination limit.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  limit: Option<u32>,
  /// Optional pagination offset.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  offset: Option<u32>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExplorerAccountLogs {
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 4;
  type Output = Vec<ExplorerLog<serde_json::Value>>;

  #[inline]
  fn weight_on(&self, venue: Venue) -> u32 {
    match venue {
      Venue::Lighter => Self::WEIGHT,
      Venue::Robinhood => 2,
    }
  }

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.param.is_empty() {
      return Err(EncodeError::InvalidInput("account param must not be empty"));
    }
    let mut path = String::from("/accounts/");
    push_percent_encoded(&mut path, self.param.as_str());
    path.push_str("/logs");
    let mut qb = QueryBuilder::new(path.as_str());
    qb.push_opt_display("limit", self.limit);
    qb.push_opt_display("offset", self.offset);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_explorer_response(status, body)
  }
}
