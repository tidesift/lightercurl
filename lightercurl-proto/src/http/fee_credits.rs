//! LIT fee-credit lease HTTP operations (`leaseOptions`, `leases`, `litLease`).

use std::string::String;

#[cfg(feature = "serde")]
use lightercurl_types::rest::{
  fee_credits::{RespGetLeaseOptions, RespGetLeases},
  tx::TxHash,
};
use lightercurl_types::{Utf8Bytes, ids::AccountIndex};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, FORM_CONTENT_TYPE, FormBuilder, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod},
};

/// `GET /api/v1/leaseOptions` — Returns available LIT lease duration and annual rate tiers, sorted
/// by duration descending.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetLeaseOptions;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetLeaseOptions {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetLeaseOptions;

  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::get(
      Self::ENDPOINT,
      "/api/v1/leaseOptions",
      self.weight(),
    ))
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(
      status,
      body,
      RespGetLeaseOptions::code,
      RespGetLeaseOptions::message,
    )
  }
}

/// `GET /api/v1/leases` — Returns paginated LIT lease entries for an account, most recent first
/// (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetLeases {
  /// Account index to fetch leases for.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional pagination cursor from a previous response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
  /// Optional page size (`1..=100`, server default `20`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  limit: Option<u32>,
}

impl core::fmt::Debug for GetLeases {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetLeases")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .field("cursor", &self.cursor)
      .field("limit", &self.limit)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetLeases {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetLeases;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/leases");
    qb.push_display("account_index", self.account_index);
    qb.push_opt_str("cursor", self.cursor.as_deref());
    qb.push_opt_display("limit", self.limit);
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
      RespGetLeases::code,
      RespGetLeases::message,
    )
  }
}

/// `POST /api/v1/litLease` — Submits a signed LIT lease transfer (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct LitLease {
  /// Signed transaction info JSON string.
  #[view(new(into), get(const = false))]
  tx_info: String,
  /// Amount of LIT to lease in raw units (`1 LIT = 100_000_000`).
  lease_amount: i64,
  /// Lease duration in days (must match an option returned by [`GetLeaseOptions`]).
  duration_days: i32,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
}

impl core::fmt::Debug for LitLease {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("LitLease")
      .field("tx_info", &self.tx_info)
      .field("lease_amount", &self.lease_amount)
      .field("duration_days", &self.duration_days)
      .field("auth_token", &"[REDACTED]")
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for LitLease {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 300;
  type Output = TxHash;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.tx_info.is_empty() {
      return Err(EncodeError::InvalidInput("tx_info must not be empty"));
    }
    if self.lease_amount <= 0 {
      return Err(EncodeError::InvalidInput(
        "lease_amount must be greater than zero",
      ));
    }
    if self.duration_days <= 0 {
      return Err(EncodeError::InvalidInput(
        "duration_days must be greater than zero",
      ));
    }
    let mut form = FormBuilder::new();
    form.push_str("tx_info", self.tx_info.as_str());
    form.push_display("lease_amount", self.lease_amount);
    form.push_display("duration_days", self.duration_days);
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/litLease",
        FORM_CONTENT_TYPE,
        form.finish(),
        self.weight(),
      )
      .with_auth_token(self.auth_token.clone()),
    )
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    crate::http::decode_enveloped_response(status, body, TxHash::code, TxHash::message)
  }
}
