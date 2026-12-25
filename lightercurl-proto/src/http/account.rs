//! Account, sub-account, API key, read-only token, nonce, PnL, funding, liquidation, pool, and
//! order HTTP operations.

#[cfg(feature = "serde")]
use std::format;
use std::string::String;

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use lightercurl_types::rest::account::{
  AccountApiKeys, AccountLimits, AccountPnL, DetailedAccounts, LiquidationInfos, NextNonce, Orders,
  PositionFundings, RespGetApiTokens, RespPostApiToken, RespPublicPoolsMetadata,
  RespRevokeApiToken, SubAccounts,
};
use lightercurl_types::{
  Utf8Bytes,
  enums::CandleResolution,
  ids::{AccountIndex, ApiKeyIndex, MarketId},
};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, FORM_CONTENT_TYPE, FormBuilder, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod, Venue},
};

/// Selector for `GET /api/v1/account` (`by=index` or `by=l1_address`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline))
)]
pub enum AccountLookup {
  /// Look up an account by numeric [`AccountIndex`].
  Index(AccountIndex),
  /// Look up accounts by L1 Ethereum [`Address`].
  L1Address(Address),
}

/// `GET /api/v1/account` — Fetches detailed account state (positions, assets, pools, shares).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetAccount {
  /// Lookup selector (`by=index` or `by=l1_address`).
  lookup: AccountLookup,
}

impl GetAccount {
  /// Looks up a single account by numeric [`AccountIndex`].
  #[inline]
  pub const fn by_index(account_index: AccountIndex) -> Self {
    Self::new(AccountLookup::Index(account_index))
  }

  /// Looks up accounts associated with an L1 Ethereum [`Address`].
  #[inline]
  pub const fn by_l1_address(address: Address) -> Self {
    Self::new(AccountLookup::L1Address(address))
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAccount {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = DetailedAccounts;

  #[inline]
  fn weight_on(&self, venue: Venue) -> u32 {
    match venue {
      Venue::Lighter => Self::WEIGHT,
      Venue::Robinhood => 150,
    }
  }

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/account");
    match self.lookup {
      AccountLookup::Index(index) => {
        qb.push_str("by", "index");
        qb.push_display("value", index);
      }
      AccountLookup::L1Address(addr) => {
        qb.push_str("by", "l1_address");
        let hex = format!("{addr:#x}");
        qb.push_str("value", hex.as_str());
      }
    }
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
      DetailedAccounts::code,
      DetailedAccounts::message,
    )
  }
}

/// `GET /api/v1/accountsByL1Address` — Lists the master account and all sub-accounts/pools for an L1 address.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetAccountsByL1Address {
  /// L1 Ethereum wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAccountsByL1Address {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = SubAccounts;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/accountsByL1Address");
    let hex = format!("{:#x}", self.l1_address);
    qb.push_str("l1_address", hex.as_str());
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, SubAccounts::code, SubAccounts::message)
  }
}

/// `GET /api/v1/apikeys` — Inspects registered API keys for an account (`ApiKeyIndex::NIL` lists all).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetApiKeys {
  /// Owning account index.
  account_index: AccountIndex,
  /// API key index filter (`ApiKeyIndex::NIL` = `255` lists all keys).
  api_key_index: ApiKeyIndex,
}

impl GetApiKeys {
  /// Lists all API keys registered for `account_index` (`api_key_index = 255`).
  #[inline]
  pub const fn all(account_index: AccountIndex) -> Self {
    Self::new(account_index, ApiKeyIndex::NIL)
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetApiKeys {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 150;
  type Output = AccountApiKeys;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/apikeys");
    qb.push_display("account_index", self.account_index);
    qb.push_display("api_key_index", self.api_key_index);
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
      AccountApiKeys::code,
      AccountApiKeys::message,
    )
  }
}

/// `GET /api/v1/tokens` — Lists read-only API tokens for an account (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetApiTokens {
  /// Owning account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetApiTokens {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetApiTokens;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/tokens");
    qb.push_display("account_index", self.account_index);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetApiTokens::code,
      RespGetApiTokens::message,
    )
  }
}

/// `POST /api/v1/tokens/create` — Creates a read-only API token for an account (authenticated).
///
/// Weighs `10,000` on Lighter and `23,000` on Lighter on Robinhood Chain.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct CreateApiToken {
  /// Owning account index.
  account_index: AccountIndex,
  /// Human-readable label for the token.
  #[view(new(into), get(const = false))]
  name: Utf8Bytes,
  /// Token expiration timestamp in Unix seconds.
  expiry: i64,
  /// Whether the token grants read access to sub-accounts as well.
  sub_account_access: bool,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional read-only scope string (for example `"read.*"`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  scopes: Option<Utf8Bytes>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for CreateApiToken {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 10_000;
  type Output = RespPostApiToken;

  #[inline]
  fn weight_on(&self, venue: Venue) -> u32 {
    match venue {
      Venue::Lighter => Self::WEIGHT,
      Venue::Robinhood => 23_000,
    }
  }

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut form = FormBuilder::new();
    form.push_str("name", self.name.as_str());
    form.push_display("account_index", self.account_index);
    form.push_display("expiry", self.expiry);
    form.push_bool("sub_account_access", self.sub_account_access);
    if let Some(scopes) = self.scopes.as_ref() {
      form.push_str("scopes", scopes.as_str());
    }
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/tokens/create",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespPostApiToken::code,
      RespPostApiToken::message,
    )
  }
}

/// `POST /api/v1/tokens/revoke` — Revokes a read-only API token for an account (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct RevokeApiToken {
  /// Owning account index.
  account_index: AccountIndex,
  /// Identifier of the read-only token to revoke.
  token_id: i64,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for RevokeApiToken {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 3_000;
  type Output = RespRevokeApiToken;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut form = FormBuilder::new();
    form.push_display("token_id", self.token_id);
    form.push_display("account_index", self.account_index);
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/tokens/revoke",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespRevokeApiToken::code,
      RespRevokeApiToken::message,
    )
  }
}

/// `GET /api/v1/nextNonce` — Fetches the next expected nonce for `(account_index, api_key_index)`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetNextNonce {
  /// Owning account index.
  account_index: AccountIndex,
  /// Delegated API key index (`0..=254`).
  api_key_index: ApiKeyIndex,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetNextNonce {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 6;
  type Output = NextNonce;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.api_key_index.is_nil() {
      return Err(EncodeError::InvalidInput(
        "nextNonce requires a concrete api_key_index in 0..=254",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/nextNonce");
    qb.push_display("account_index", self.account_index);
    qb.push_display("api_key_index", self.api_key_index);
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      qb.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, NextNonce::code, NextNonce::message)
  }
}

/// `GET /api/v1/accountLimits` — Fetches tier, fee ticks, volume quota, and LLP limits (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetAccountLimits {
  /// Owning account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAccountLimits {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = AccountLimits;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/accountLimits");
    qb.push_display("account_index", self.account_index);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      AccountLimits::code,
      AccountLimits::message,
    )
  }
}

/// `GET /api/v1/pnl` — Fetches historical account PnL series (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetAccountPnL {
  /// Owning account index.
  account_index: AccountIndex,
  /// Sampling resolution.
  resolution: CandleResolution,
  /// Window start timestamp in Unix seconds.
  start_timestamp_sec: i64,
  /// Window end timestamp in Unix seconds.
  end_timestamp_sec: i64,
  /// Maximum number of samples to return.
  count_back: u32,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional flag to ignore transfers in PnL calculation.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  ignore_transfers: Option<bool>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAccountPnL {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = AccountPnL;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.count_back == 0 {
      return Err(EncodeError::InvalidInput(
        "count_back must be greater than zero",
      ));
    }
    if self.end_timestamp_sec < self.start_timestamp_sec {
      return Err(EncodeError::InvalidInput(
        "end_timestamp_sec must be >= start_timestamp_sec",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/pnl");
    qb.push_str("by", "index");
    qb.push_display("value", self.account_index);
    qb.push_display("resolution", self.resolution);
    qb.push_display("start_timestamp", self.start_timestamp_sec);
    qb.push_display("end_timestamp", self.end_timestamp_sec);
    qb.push_display("count_back", self.count_back);
    if let Some(ignore) = self.ignore_transfers {
      qb.push_bool("ignore_transfers", ignore);
    }
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, AccountPnL::code, AccountPnL::message)
  }
}

/// `GET /api/v1/positionFunding` — Fetches historical funding payments for an account (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetPositionFunding {
  /// Owning account index.
  account_index: AccountIndex,
  /// Maximum number of funding records to return (`1..=100`).
  limit: u32,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional market ID filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  market_id: Option<MarketId>,
  /// Optional pagination cursor.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
  /// Optional side filter (`"long"`, `"short"`, or `"all"`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  side: Option<String>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetPositionFunding {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = PositionFundings;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.limit == 0 {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/positionFunding");
    qb.push_display("account_index", self.account_index);
    qb.push_display("limit", self.limit);
    qb.push_opt_display("market_id", self.market_id);
    qb.push_opt_str("cursor", self.cursor.as_deref());
    qb.push_opt_str("side", self.side.as_deref());
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      PositionFundings::code,
      PositionFundings::message,
    )
  }
}

/// `GET /api/v1/liquidations` — Fetches liquidation and deleverage history for an account (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetLiquidations {
  /// Owning account index.
  account_index: AccountIndex,
  /// Maximum number of records to return (`1..=100`).
  limit: u32,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional market ID filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  market_id: Option<MarketId>,
  /// Optional pagination cursor.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetLiquidations {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = LiquidationInfos;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.limit == 0 {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/liquidations");
    qb.push_display("account_index", self.account_index);
    qb.push_display("limit", self.limit);
    qb.push_opt_display("market_id", self.market_id);
    qb.push_opt_str("cursor", self.cursor.as_deref());
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      LiquidationInfos::code,
      LiquidationInfos::message,
    )
  }
}

/// `GET /api/v1/publicPoolsMetadata` — Lists public pool APY, TVL, Sharpe ratio, and share metadata.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetPublicPoolsMetadata {
  /// Starting pagination offset index.
  index: u32,
  /// Maximum number of pools to return (`1..=100`).
  limit: u32,
  /// Optional filter (`"all"`, `"account_index"`, `"name"`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  filter: Option<String>,
  /// Optional account index filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  account_index: Option<AccountIndex>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetPublicPoolsMetadata {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespPublicPoolsMetadata;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.limit == 0 {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/publicPoolsMetadata");
    qb.push_display("index", self.index);
    qb.push_display("limit", self.limit);
    qb.push_opt_str("filter", self.filter.as_deref());
    qb.push_opt_display("account_index", self.account_index);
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
      RespPublicPoolsMetadata::code,
      RespPublicPoolsMetadata::message,
    )
  }
}

/// `GET /api/v1/accountActiveOrders` — Fetches open/pending orders for an account on a market (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetAccountActiveOrders {
  /// Owning account index.
  account_index: AccountIndex,
  /// Target market ID.
  market_id: MarketId,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAccountActiveOrders {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 100;
  type Output = Orders;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/accountActiveOrders");
    qb.push_display("account_index", self.account_index);
    qb.push_display("market_id", self.market_id);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, Orders::code, Orders::message)
  }
}

/// `GET /api/v1/accountInactiveOrders` — Fetches filled/canceled order history (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetAccountInactiveOrders {
  /// Owning account index.
  account_index: AccountIndex,
  /// Maximum number of orders to return (`1..=100`).
  limit: u32,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional market ID filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  market_id: Option<MarketId>,
  /// Optional pagination cursor.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
  /// Optional minimum creation timestamp filter in Unix seconds.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  between_timestamps_start_sec: Option<i64>,
  /// Optional maximum creation timestamp filter in Unix seconds.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  between_timestamps_end_sec: Option<i64>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAccountInactiveOrders {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 100;
  type Output = Orders;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.limit == 0 {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/accountInactiveOrders");
    qb.push_display("account_index", self.account_index);
    qb.push_display("limit", self.limit);
    qb.push_opt_display("market_id", self.market_id);
    qb.push_opt_str("cursor", self.cursor.as_deref());
    if let (Some(start), Some(end)) = (
      self.between_timestamps_start_sec,
      self.between_timestamps_end_sec,
    ) {
      let range = format!("{start}-{end}");
      qb.push_str("between_timestamps", range.as_str());
    }
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, Orders::code, Orders::message)
  }
}

/// `GET /api/v1/accountOrders` — Fetches active and inactive orders with cursor pagination (authenticated).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetAccountOrders {
  /// Owning account index.
  account_index: AccountIndex,
  /// Maximum number of orders to return (`1..=100`).
  limit: u32,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional market ID filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  market_id: Option<MarketId>,
  /// Optional pagination cursor.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAccountOrders {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 100;
  type Output = Orders;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.limit == 0 {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/accountOrders");
    qb.push_display("account_index", self.account_index);
    qb.push_display("limit", self.limit);
    qb.push_opt_display("market_id", self.market_id);
    qb.push_opt_str("cursor", self.cursor.as_deref());
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, Orders::code, Orders::message)
  }
}
