//! Account notification acknowledgement and history HTTP operations.

use std::{string::String, vec::Vec};

#[cfg(feature = "serde")]
use lightercurl_types::rest::{notifications::RespGetNotificationHistory, system::ResultCode};
use lightercurl_types::{Utf8Bytes, enums::NotificationKind, ids::AccountIndex};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedRequest, FORM_CONTENT_TYPE, FormBuilder, HttpOperation, QueryBuilder},
  network::{EndpointKind, HttpMethod},
};

/// `POST /api/v1/notification/ack` — Acknowledges a single notification or all notifications for
/// an account (authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct AckNotification {
  /// Target account index.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional identifier of a specific notification to acknowledge.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  notif_id: Option<Utf8Bytes>,
  /// Optional flag acknowledging all notifications for the account when `true`.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  ack_all: Option<bool>,
}

impl AckNotification {
  /// Constructs a request acknowledging a single notification `notif_id`.
  #[inline]
  pub fn notification(
    account_index: AccountIndex,
    notif_id: impl Into<Utf8Bytes>,
    auth_token: impl Into<Utf8Bytes>,
  ) -> Self {
    Self::new(account_index, auth_token).with_notif_id(notif_id)
  }

  /// Constructs a request acknowledging all notifications for `account_index`.
  #[inline]
  pub fn all(account_index: AccountIndex, auth_token: impl Into<Utf8Bytes>) -> Self {
    Self::new(account_index, auth_token).with_ack_all(true)
  }
}

impl core::fmt::Debug for AckNotification {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("AckNotification")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .field("notif_id", &self.notif_id)
      .field("ack_all", &self.ack_all)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for AckNotification {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Post;
  const WEIGHT: u32 = 3_000;
  type Output = ResultCode;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if let Some(notif_id) = self.notif_id.as_ref()
      && notif_id.is_empty()
    {
      return Err(EncodeError::InvalidInput(
        "notif_id must not be empty when Some",
      ));
    }
    let mut form = FormBuilder::new();
    if let Some(notif_id) = self.notif_id.as_ref() {
      form.push_str("notif_id", notif_id.as_str());
    }
    form.push_display("account_index", self.account_index);
    if let Some(ack_all) = self.ack_all {
      form.push_bool("ack_all", ack_all);
    }
    Ok(
      EncodedRequest::post(
        Self::ENDPOINT,
        "/api/v1/notification/ack",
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

/// `GET /api/v1/notification/history` — Returns paginated account notifications, newest first
/// (Lighter Core, authenticated).
///
/// Redacts [`auth_token`](Self::auth_token) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct GetNotificationHistory {
  /// Account index to fetch notifications for.
  account_index: AccountIndex,
  /// Lighter authentication token sent in the `Authorization` header.
  #[view(new(into), get(const = false))]
  auth_token: Utf8Bytes,
  /// Optional list of notification kinds to return, encoded as comma-separated values.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(attrs(inline))
  )]
  kinds: Option<Vec<NotificationKind>>,
  /// Optional pagination cursor from a previous response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  cursor: Option<String>,
  /// Optional maximum number of records per page (`1..=100`, server default `20`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  limit: Option<u32>,
}

impl core::fmt::Debug for GetNotificationHistory {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("GetNotificationHistory")
      .field("account_index", &self.account_index)
      .field("auth_token", &"[REDACTED]")
      .field("kinds", &self.kinds)
      .field("cursor", &self.cursor)
      .field("limit", &self.limit)
      .finish()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for GetNotificationHistory {
  const ENDPOINT: EndpointKind = EndpointKind::Rest;
  const METHOD: HttpMethod = HttpMethod::Get;
  const WEIGHT: u32 = 300;
  type Output = RespGetNotificationHistory<serde_json::Value>;

  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    if self.auth_token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    if self.limit == Some(0) {
      return Err(EncodeError::InvalidInput("limit must be greater than zero"));
    }
    let mut qb = QueryBuilder::new("/api/v1/notification/history");
    qb.push_display("account_index", self.account_index);
    if let Some(kinds) = self.kinds.as_deref() {
      if kinds.is_empty() {
        return Err(EncodeError::InvalidInput(
          "kinds must not be empty when Some",
        ));
      }
      let mut csv = String::new();
      for (idx, kind) in kinds.iter().enumerate() {
        if idx > 0 {
          csv.push(',');
        }
        csv.push_str(kind.as_str());
      }
      qb.push_str("kind", csv.as_str());
    }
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
      RespGetNotificationHistory::<serde_json::Value>::code,
      RespGetNotificationHistory::<serde_json::Value>::message,
    )
  }
}
