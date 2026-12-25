//! System, status, height, fee tier, withdrawal delay, announcement, and testnet faucet HTTP
//! operations.

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use lightercurl_types::rest::system::{
  Announcements, ContractAddress, CurrentHeight, FeeTiers, Layer1BasicInfo, ResultCode, Status,
  SystemConfig, TransferFeeInfo, WithdrawalDelay,
};
use lightercurl_types::{enums::FeeTierFilter, ids::AccountIndex};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod},
};

/// `GET /` — Returns basic Lighter node health, network ID, and Unix timestamp.
///
/// This endpoint lives outside `/api/v1` and has no published rate-limit weight; it uses the
/// default REST weight of `300`.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetStatus;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetStatus {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = Status;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(Self::ENDPOINT, "/", self.weight()))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_lighter_response(status, body)
  }
}

/// `GET /info` — Returns the L1 ZkLighter settlement contract address.
///
/// This endpoint lives outside `/api/v1` and has no published rate-limit weight; it uses the
/// default REST weight of `300`.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetContractAddress;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetContractAddress {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = ContractAddress;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(Self::ENDPOINT, "/info", self.weight()))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_lighter_response(status, body)
  }
}

/// `GET /api/v1/systemConfig` — Returns global Lighter system parameters and pool indices.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetSystemConfig;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetSystemConfig {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = SystemConfig;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/systemConfig",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, SystemConfig::code, SystemConfig::message)
  }
}

/// `GET /api/v1/layer1BasicInfo` — Returns L1 provider health, contract addresses, and block watermarks.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetLayer1BasicInfo;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetLayer1BasicInfo {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = Layer1BasicInfo;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/layer1BasicInfo",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      Layer1BasicInfo::code,
      Layer1BasicInfo::message,
    )
  }
}

/// `GET /api/v1/withdrawalDelay` — Returns the current secure withdrawal delay in seconds.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetWithdrawalDelay;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetWithdrawalDelay {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = WithdrawalDelay;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/withdrawalDelay",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_lighter_response(status, body)
  }
}

/// `GET /api/v1/transferFeeInfo` — Queries the transfer fee for an account and optional destination.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetTransferFeeInfo {
  /// Sender account index.
  account_index: AccountIndex,
  /// Optional recipient account index.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  to_account_index: Option<AccountIndex>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetTransferFeeInfo {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 500;
  type Output = TransferFeeInfo;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/transferFeeInfo");
    qb.push_display("account_index", self.account_index);
    qb.push_opt_display("to_account_index", self.to_account_index);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      TransferFeeInfo::code,
      TransferFeeInfo::message,
    )
  }
}

/// `GET /api/v1/announcement` — Returns active exchange announcements.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetAnnouncements;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAnnouncements {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = Announcements;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/announcement",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      Announcements::code,
      Announcements::message,
    )
  }
}

/// `GET /api/v1/feeTiers` — Returns Lighter user, binary-options, and staking fee tiers.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
pub struct GetFeeTiers {
  /// Optional tier category filter (`all`, `bo`, `perps`, or `spot`; server default `all`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  filter: Option<FeeTierFilter>,
}

impl GetFeeTiers {
  /// Queries all available fee tiers without filters.
  #[inline]
  pub const fn new() -> Self {
    Self { filter: None }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetFeeTiers {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = FeeTiers;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/feeTiers");
    qb.push_opt_str("filter", self.filter.as_ref().map(FeeTierFilter::as_str));
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_lighter_response(status, body)
  }
}

/// `GET /api/v1/currentHeight` — Returns the current Lighter L2 rollup block height.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetCurrentHeight;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetCurrentHeight {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = CurrentHeight;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/currentHeight",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      CurrentHeight::code,
      CurrentHeight::message,
    )
  }
}

/// `GET /api/v1/faucet` — Creates a test-network account for `l1_address` and pays out test coins.
///
/// Despite using HTTP `GET`, this endpoint mutates state once per L1 address. It exists **only** on
/// Lighter's test network (`Environment::LIGHTER_TESTNET`) and is never called by automated CI
/// suites.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetFaucet {
  /// Target Ethereum L1 wallet address to create and fund on the test network.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Optional flag controlling whether an L1 transfer is also performed.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  do_l1_transfer: Option<bool>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetFaucet {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = ResultCode;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/faucet");
    qb.push_display("l1_address", self.l1_address);
    if let Some(do_l1_transfer) = self.do_l1_transfer {
      qb.push_bool("do_l1_transfer", do_l1_transfer);
    }
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, ResultCode::code, ResultCode::message)
  }
}
