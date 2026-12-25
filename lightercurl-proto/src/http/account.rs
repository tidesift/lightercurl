//! Account, sub-account, API key, read-only token, nonce, PnL, funding, liquidation, pool, and
//! order HTTP operations.

#[cfg(feature = "serde")]
use std::format;
use std::string::String;

use alloy_primitives::Address;
#[cfg(feature = "serde")]
use lightercurl_types::rest::{
  account::{
    AccountApiKeys, AccountLimits, AccountMetadatas, AccountPnL, DetailedAccounts, ExportData,
    HistoricalTradesExportData, L1Metadata, LiquidationInfos, NextNonce, OrderFills, Orders,
    PnlLeaderboard, PositionFundings, RespBuyVolumeQuota, RespChangeAccountTier, RespGetApiTokens,
    RespGetMakerOnlyApiKeys, RespPostApiToken, RespPublicPoolsMetadata, RespRevokeApiToken,
    RespSetMakerOnlyApiKeys, SubAccounts,
  },
  system::ResultCode,
};
use lightercurl_types::{
  Utf8Bytes,
  enums::{
    CandleResolution, ExportRecordType, ExportSideFilter, ExportTradeTypeFilter,
    LeaderboardTimeWindow, PnlLeaderboardSortBy, TradeRoleFilter,
  },
  ids::{AccountIndex, ApiKeyIndex, MarketId},
};
use vitrina::View;

use crate::http::market::SortDirection;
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

/// `GET /api/v1/accountMetadata` — Fetches account display metadata, referral settings, and RFQ
/// eligibility.
///
/// Public read: attach a token via [`HttpOperation::authenticated`] to retrieve unredacted
/// private account metadata.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetAccountMetadata {
  /// Lookup selector (`by=index` or `by=l1_address`).
  lookup: AccountLookup,
  /// Optional pagination cursor returned by the previous response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
}

impl GetAccountMetadata {
  /// Looks up metadata for a single account by numeric [`AccountIndex`].
  #[inline]
  pub const fn by_index(account_index: AccountIndex) -> Self {
    Self {
      lookup: AccountLookup::Index(account_index),
      cursor: None,
    }
  }

  /// Looks up metadata for accounts associated with an L1 Ethereum [`Address`].
  #[inline]
  pub const fn by_l1_address(address: Address) -> Self {
    Self {
      lookup: AccountLookup::L1Address(address),
      cursor: None,
    }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAccountMetadata {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = AccountMetadatas;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new("/api/v1/accountMetadata");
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
    qb.push_opt_str("cursor", self.cursor.as_deref());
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
      AccountMetadatas::code,
      AccountMetadatas::message,
    )
  }
}

/// Payment or pending-claim selector for `POST /api/v1/buyVolumeQuota`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum VolumeQuotaPayment {
  /// New purchase submitting a signed `L2Transfer` JSON payload (`tx_info`).
  TxInfo(String),
  /// Claim of a previously submitted purchase that answered `status = "pending"` (`tx_hash`).
  ClaimTxHash(Utf8Bytes),
}

/// `POST /api/v1/buyVolumeQuota` — Purchases additional transaction volume quota with USDC or
/// claims a pending purchase.
///
/// An authentication token may be supplied via [`HttpOperation::authenticated`] (sending the
/// `Authorization` header) or via [`with_auth`](Self::with_auth) (sending the `auth` form field);
/// [`Debug`](core::fmt::Debug) redacts `auth`.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct BuyVolumeQuota {
  /// Volume quota to buy, in transactions (`1..=15_000_000`).
  quota: i64,
  /// Either a signed USDC transfer `tx_info` or a pending `tx_hash` to claim.
  #[view(get(const = false))]
  payment: VolumeQuotaPayment,
  /// Optional L1 wallet address to credit instead of the payer's own L1 address.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(by = copy),
    with(const, attrs(inline))
  )]
  destination_l1_address: Option<Address>,
  /// Optional authentication token sent in the `auth` form field.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  auth: Option<Utf8Bytes>,
}

impl BuyVolumeQuota {
  /// Constructs a new volume quota purchase from a signed `L2Transfer` `tx_info` JSON string.
  #[inline]
  pub fn purchase(quota: i64, tx_info: impl Into<String>) -> Self {
    Self::new(quota, VolumeQuotaPayment::TxInfo(tx_info.into()))
  }

  /// Constructs a claim request for an earlier pending volume quota purchase by its `tx_hash`.
  #[inline]
  pub fn claim(quota: i64, tx_hash: impl Into<Utf8Bytes>) -> Self {
    Self::new(quota, VolumeQuotaPayment::ClaimTxHash(tx_hash.into()))
  }
}

impl core::fmt::Debug for BuyVolumeQuota {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("BuyVolumeQuota")
      .field("quota", &self.quota)
      .field("payment", &self.payment)
      .field("destination_l1_address", &self.destination_l1_address)
      .field("auth", &self.auth.as_ref().map(|_| "[REDACTED]"))
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for BuyVolumeQuota {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = RespBuyVolumeQuota;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.quota <= 0 {
      return Err(EncodeError::InvalidInput("quota must be greater than zero"));
    }
    if let Some(auth) = self.auth.as_ref()
      && auth.is_empty()
    {
      return Err(EncodeError::MissingAuth);
    }
    let mut form = FormBuilder::new();
    form.push_display("quota", self.quota);
    match &self.payment {
      VolumeQuotaPayment::TxInfo(tx_info) => {
        if tx_info.is_empty() {
          return Err(EncodeError::InvalidInput("tx_info must not be empty"));
        }
        form.push_str("tx_info", tx_info.as_str());
      }
      VolumeQuotaPayment::ClaimTxHash(tx_hash) => {
        if tx_hash.is_empty() {
          return Err(EncodeError::InvalidInput("tx_hash must not be empty"));
        }
        form.push_str("tx_hash", tx_hash.as_str());
      }
    }
    if let Some(dest) = self.destination_l1_address {
      let hex = format!("{dest:#x}");
      form.push_str("destination_l1_address", hex.as_str());
    }
    if let Some(auth) = self.auth.as_ref() {
      form.push_str("auth", auth.as_str());
    }
    Ok(EncodedRequest::post(
      Self::ENDPOINT,
      "/api/v1/buyVolumeQuota",
      FORM_CONTENT_TYPE,
      form.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespBuyVolumeQuota::code,
      RespBuyVolumeQuota::message,
    )
  }
}

/// `POST /api/v1/changeAccountTier` — Switches an account between trading tiers (`standard`,
/// `plus`, `advanced` / `premium`) (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct ChangeAccountTier {
  /// Target account index.
  account_index: AccountIndex,
  /// Target tier slug (for example `"standard"`, `"plus"`, `"advanced"`, or `"premium"`).
  #[view(new(into), get(const = false))]
  new_tier: Utf8Bytes,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for ChangeAccountTier {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("ChangeAccountTier")
      .field("account_index", &self.account_index)
      .field("new_tier", &self.new_tier)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for ChangeAccountTier {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 3_000;
  type Output = RespChangeAccountTier;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.new_tier.is_empty() {
      return Err(EncodeError::InvalidInput("new_tier must not be empty"));
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    form.push_str("new_tier", self.new_tier.as_str());
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/changeAccountTier",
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
      RespChangeAccountTier::code,
      RespChangeAccountTier::message,
    )
  }
}

/// `GET /api/v1/l1Metadata` — Fetches L1 wallet referral and guild-creation metadata
/// (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetL1Metadata {
  /// Target Ethereum L1 wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for GetL1Metadata {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetL1Metadata")
      .field("l1_address", &self.l1_address)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetL1Metadata {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = L1Metadata;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/l1Metadata");
    let hex = format!("{:#x}", self.l1_address);
    qb.push_str("l1_address", hex.as_str());
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_lighter_response(status, body)
  }
}

/// `GET /api/v1/pnlLeaderboard` — Fetches public PnL leaderboard rankings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct GetPnlLeaderboard {
  /// Optional leaderboard evaluation window (`24h`, `7d`, `30d`, `all`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  time_window: Option<LeaderboardTimeWindow>,
  /// Optional sort metric (`pnl`, `roi`, `volume`, `account_value`, `streak`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  sort_by: Option<PnlLeaderboardSortBy>,
  /// Optional sort direction (`asc` or `desc`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  sort_dir: Option<SortDirection>,
  /// Optional maximum number of records to return (`1..=100`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  limit: Option<u32>,
  /// Optional pagination offset (`0..=100_000`).
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  offset: Option<u32>,
  /// Optional account name or L1 address search filter.
  #[view(
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  search: Option<String>,
  /// Optional comma-separated list of L1 addresses (up to 150).
  #[view(
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  l1_addresses: Option<String>,
  /// Optional integrator account index filter.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  integrator_account_index: Option<AccountIndex>,
}

impl GetPnlLeaderboard {
  /// Queries the default PnL leaderboard without filters.
  #[inline]
  pub const fn new() -> Self {
    Self {
      time_window: None,
      sort_by: None,
      sort_dir: None,
      limit: None,
      offset: None,
      search: None,
      l1_addresses: None,
      integrator_account_index: None,
    }
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetPnlLeaderboard {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = PnlLeaderboard;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/pnlLeaderboard");
    qb.push_opt_str(
      "time_window",
      self.time_window.as_ref().map(LeaderboardTimeWindow::as_str),
    );
    qb.push_opt_str(
      "sort_by",
      self.sort_by.as_ref().map(PnlLeaderboardSortBy::as_str),
    );
    qb.push_opt_str(
      "sort_dir",
      self.sort_dir.as_ref().map(SortDirection::as_str),
    );
    qb.push_opt_display("limit", self.limit);
    qb.push_opt_display("offset", self.offset);
    qb.push_opt_str("search", self.search.as_deref());
    qb.push_opt_str("l1_addresses", self.l1_addresses.as_deref());
    qb.push_opt_display("integrator_account_index", self.integrator_account_index);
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
      PnlLeaderboard::code,
      PnlLeaderboard::message,
    )
  }
}

/// `GET /api/v1/getMakerOnlyApiKeys` — Lists API key indices configured as maker-only for an
/// account (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetMakerOnlyApiKeys {
  /// Owning account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for GetMakerOnlyApiKeys {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetMakerOnlyApiKeys")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetMakerOnlyApiKeys {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetMakerOnlyApiKeys;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let mut qb = QueryBuilder::new("/api/v1/getMakerOnlyApiKeys");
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
      RespGetMakerOnlyApiKeys::code,
      RespGetMakerOnlyApiKeys::message,
    )
  }
}

/// `POST /api/v1/setMakerOnlyApiKeys` — Replaces the list of maker-only API key indices for an
/// account (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct SetMakerOnlyApiKeys {
  /// Owning account index.
  account_index: AccountIndex,
  /// JSON-encoded array string of API key indices (for example `"[4,5]"`, or `"[]"` to clear).
  #[view(new(into), get(const = false))]
  api_key_indexes: String,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl SetMakerOnlyApiKeys {
  /// Encodes `indexes` (`0..=254`) as a JSON array string (`"[4,5]"` or `"[]"`) and builds the
  /// operation.
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  pub fn from_indexes(
    account_index: AccountIndex,
    indexes: &[ApiKeyIndex],
    auth_token: impl Into<Utf8Bytes>,
  ) -> Result<Self, EncodeError> {
    for idx in indexes {
      if idx.is_nil() {
        return Err(EncodeError::InvalidInput(
          "setMakerOnlyApiKeys requires concrete api_key_index values in 0..=254",
        ));
      }
    }
    let json = serde_json::to_string(indexes)?;
    Ok(Self::new(account_index, json, auth_token))
  }
}

impl core::fmt::Debug for SetMakerOnlyApiKeys {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("SetMakerOnlyApiKeys")
      .field("account_index", &self.account_index)
      .field("api_key_indexes", &self.api_key_indexes)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for SetMakerOnlyApiKeys {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = RespSetMakerOnlyApiKeys;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.api_key_indexes.is_empty() {
      return Err(EncodeError::InvalidInput(
        "api_key_indexes must not be empty (use \"[]\" to clear)",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    form.push_str("api_key_indexes", self.api_key_indexes.as_str());
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/setMakerOnlyApiKeys",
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
      RespSetMakerOnlyApiKeys::code,
      RespSetMakerOnlyApiKeys::message,
    )
  }
}

/// `POST /api/v1/setApiKeyRestrictions` — Replaces market, series, IP, and expiry restrictions on
/// one API key using an L1 wallet `personal_sign` signature.
///
/// Redacts [`signature`](Self::signature) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct SetApiKeyRestrictions {
  /// Owning account index.
  account_index: AccountIndex,
  /// Target API key index (`0..=254`).
  api_key_index: ApiKeyIndex,
  /// Hex public key (or ECDSA address) of the target API key.
  #[view(new(into), get(const = false))]
  public_key: Utf8Bytes,
  /// JSON array string of allowed public market IDs (for example `"[0,1]"`, or `"[]"`).
  #[view(new(into), get(const = false))]
  market_ids: String,
  /// Expiration timestamp in Unix seconds (`0` for no expiry).
  valid_until: i64,
  /// Signing timestamp in Unix seconds.
  timestamp: i64,
  /// `0x`-prefixed L1 wallet `personal_sign` signature.
  #[view(new(into), get(const = false))]
  signature: Utf8Bytes,
  /// Optional JSON array string of allowed market series.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  series: Option<String>,
  /// Optional JSON array string of allowed client IP addresses.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  allowed_ips: Option<String>,
}

impl core::fmt::Debug for SetApiKeyRestrictions {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("SetApiKeyRestrictions")
      .field("account_index", &self.account_index)
      .field("api_key_index", &self.api_key_index)
      .field("public_key", &self.public_key)
      .field("market_ids", &self.market_ids)
      .field("valid_until", &self.valid_until)
      .field("timestamp", &self.timestamp)
      .field("signature", &"[REDACTED]")
      .field("series", &self.series)
      .field("allowed_ips", &self.allowed_ips)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for SetApiKeyRestrictions {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = ResultCode;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.api_key_index.is_nil() {
      return Err(EncodeError::InvalidInput(
        "setApiKeyRestrictions requires a concrete api_key_index in 0..=254",
      ));
    }
    if self.public_key.is_empty() {
      return Err(EncodeError::InvalidInput("public_key must not be empty"));
    }
    if self.market_ids.is_empty() {
      return Err(EncodeError::InvalidInput(
        "market_ids must not be empty (use \"[]\" for unrestricted)",
      ));
    }
    if self.signature.is_empty() {
      return Err(EncodeError::InvalidInput("signature must not be empty"));
    }
    let mut form = FormBuilder::new();
    form.push_display("account_index", self.account_index);
    form.push_display("api_key_index", self.api_key_index);
    form.push_str("public_key", self.public_key.as_str());
    form.push_str("market_ids", self.market_ids.as_str());
    if let Some(series) = self.series.as_deref() {
      form.push_str("series", series);
    }
    if let Some(allowed_ips) = self.allowed_ips.as_deref() {
      form.push_str("allowed_ips", allowed_ips);
    }
    form.push_display("valid_until", self.valid_until);
    form.push_display("timestamp", self.timestamp);
    form.push_str("signature", self.signature.as_str());
    Ok(EncodedRequest::post(
      Self::ENDPOINT,
      "/api/v1/setApiKeyRestrictions",
      FORM_CONTENT_TYPE,
      form.finish(),
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, ResultCode::code, ResultCode::message)
  }
}

/// `GET /api/v1/accountOrderFills` — Fetches filled orders plus deleverage and market-settlement
/// fills for an account in one market and Unix-second window (Lighter Core, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetAccountOrderFills {
  /// Owning account index.
  account_index: AccountIndex,
  /// Target market ID.
  market_id: MarketId,
  /// Window start timestamp in Unix seconds (must be strictly less than `end_timestamp_sec`).
  start_timestamp_sec: i64,
  /// Window end timestamp in Unix seconds.
  end_timestamp_sec: i64,
  /// Maximum number of filled orders to return (`1..=1000`).
  limit: u32,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional pagination cursor returned by the previous response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
}

impl core::fmt::Debug for GetAccountOrderFills {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetAccountOrderFills")
      .field("account_index", &self.account_index)
      .field("market_id", &self.market_id)
      .field("start_timestamp_sec", &self.start_timestamp_sec)
      .field("end_timestamp_sec", &self.end_timestamp_sec)
      .field("limit", &self.limit)
      .field("auth_token", &"[REDACTED]")
      .field("cursor", &self.cursor)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetAccountOrderFills {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = OrderFills;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.limit == 0 {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    if self.start_timestamp_sec >= self.end_timestamp_sec {
      return Err(EncodeError::InvalidInput(
        "start_timestamp_sec must be strictly less than end_timestamp_sec",
      ));
    }
    let mut qb = QueryBuilder::new("/api/v1/accountOrderFills");
    qb.push_display("account_index", self.account_index);
    qb.push_display("market_id", self.market_id);
    let between = format!("{}-{}", self.start_timestamp_sec, self.end_timestamp_sec);
    qb.push_str("between_timestamps", between.as_str());
    qb.push_opt_str("cursor", self.cursor.as_deref());
    qb.push_display("limit", self.limit);
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, OrderFills::code, OrderFills::message)
  }
}

/// `GET /api/v1/export` — Requests a presigned download URL for an account's funding or trade
/// history (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetExport {
  /// Export record category (`funding` or `trade`).
  record_type: ExportRecordType,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional account index filter (defaults to the authenticated token's account).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  account_index: Option<AccountIndex>,
  /// Optional market ID filter.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  market_id: Option<MarketId>,
  /// Optional inclusive start timestamp in Unix milliseconds.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  start_timestamp_ms: Option<i64>,
  /// Optional exclusive end timestamp in Unix milliseconds.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  end_timestamp_ms: Option<i64>,
  /// Optional side filter (`all`, `long`, or `short`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  side: Option<ExportSideFilter>,
  /// Optional maker/taker role filter (`all`, `maker`, or `taker`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  role: Option<TradeRoleFilter>,
  /// Optional trade type filter (`all`, `trade`, `liquidation`, `deleverage`, `market-settlement`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  trade_type: Option<ExportTradeTypeFilter>,
  /// Optional flag to aggregate fills per order.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  aggregate: Option<bool>,
}

impl core::fmt::Debug for GetExport {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetExport")
      .field("record_type", &self.record_type)
      .field("auth_token", &"[REDACTED]")
      .field("account_index", &self.account_index)
      .field("market_id", &self.market_id)
      .field("start_timestamp_ms", &self.start_timestamp_ms)
      .field("end_timestamp_ms", &self.end_timestamp_ms)
      .field("side", &self.side)
      .field("role", &self.role)
      .field("trade_type", &self.trade_type)
      .field("aggregate", &self.aggregate)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetExport {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = ExportData;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    match (self.start_timestamp_ms, self.end_timestamp_ms) {
      (Some(start), Some(end)) if start >= end => {
        return Err(EncodeError::InvalidInput(
          "start_timestamp_ms must be strictly less than end_timestamp_ms",
        ));
      }
      (Some(_), None) | (None, Some(_)) => {
        return Err(EncodeError::InvalidInput(
          "export requires both start_timestamp_ms and end_timestamp_ms or neither",
        ));
      }
      _ => {}
    }
    let mut qb = QueryBuilder::new("/api/v1/export");
    qb.push_opt_display("account_index", self.account_index);
    qb.push_opt_display("market_id", self.market_id);
    qb.push_str("type", self.record_type.as_str());
    qb.push_opt_display("start_timestamp", self.start_timestamp_ms);
    qb.push_opt_display("end_timestamp", self.end_timestamp_ms);
    qb.push_opt_str("side", self.side.as_ref().map(ExportSideFilter::as_str));
    qb.push_opt_str("role", self.role.as_ref().map(TradeRoleFilter::as_str));
    qb.push_opt_str(
      "trade_type",
      self.trade_type.as_ref().map(ExportTradeTypeFilter::as_str),
    );
    if let Some(aggregate) = self.aggregate {
      qb.push_bool("aggregate", aggregate);
    }
    Ok(
      EncodedRequest::get(Self::ENDPOINT, qb.finish(), self.weight())
        .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, ExportData::code, ExportData::message)
  }
}

/// `GET /api/v1/export/historicalTrades` — Requests a presigned S3 URL for one UTC day of global
/// historical trades (legacy endpoint, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetHistoricalTradesExport {
  /// Owning Ethereum L1 wallet address.
  #[view(get(by = copy))]
  l1_address: Address,
  /// UTC day string in `"YYYY-MM-DD"` format.
  #[view(new(into), get(const = false))]
  date: Utf8Bytes,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for GetHistoricalTradesExport {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetHistoricalTradesExport")
      .field("l1_address", &self.l1_address)
      .field("date", &self.date)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetHistoricalTradesExport {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = HistoricalTradesExportData;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.date.is_empty() {
      return Err(EncodeError::InvalidInput("date must not be empty"));
    }
    let mut qb = QueryBuilder::new("/api/v1/export/historicalTrades");
    let hex = format!("{:#x}", self.l1_address);
    qb.push_str("l1_address", hex.as_str());
    qb.push_str("date", self.date.as_str());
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
      HistoricalTradesExportData::code,
      HistoricalTradesExportData::message,
    )
  }
}

/// `POST /api/v1/setAccountMetadata` — Sets JSON display metadata (`name`, `description`,
/// `metadata.color`) on a target account under the same L1 wallet (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct SetAccountMetadata {
  /// Master account index under the owning L1 address.
  master_account_index: AccountIndex,
  /// Target account index to update (master or sub-account under the same L1 address).
  target_account_index: AccountIndex,
  /// Signing API key index (`0..=254`).
  api_key_index: ApiKeyIndex,
  /// JSON-encoded metadata object string.
  #[view(new(into), get(const = false))]
  metadata: String,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for SetAccountMetadata {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("SetAccountMetadata")
      .field("master_account_index", &self.master_account_index)
      .field("target_account_index", &self.target_account_index)
      .field("api_key_index", &self.api_key_index)
      .field("metadata", &self.metadata)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for SetAccountMetadata {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 3_000;
  type Output = ResultCode;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.api_key_index.is_nil() {
      return Err(EncodeError::InvalidInput(
        "setAccountMetadata requires a concrete api_key_index in 0..=254",
      ));
    }
    if self.metadata.is_empty() {
      return Err(EncodeError::InvalidInput("metadata must not be empty"));
    }
    let mut form = FormBuilder::new();
    form.push_display("master_account_index", self.master_account_index);
    form.push_display("target_account_index", self.target_account_index);
    form.push_display("api_key_index", self.api_key_index);
    form.push_str("metadata", self.metadata.as_str());
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/setAccountMetadata",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, ResultCode::code, ResultCode::message)
  }
}
