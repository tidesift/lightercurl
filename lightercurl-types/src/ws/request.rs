use std::{string::String, vec::Vec};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use super::Subscription;
use crate::{Utf8Bytes, enums::TxType, ids::MarketId};

/// Payload of a client `"subscribe"` WebSocket frame.
///
/// Redacts [`auth`](Self::auth) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct SubscribeRequest {
  /// The target channel name.
  #[view(new(into))]
  channel: String,
  /// The optional authentication token for private channels.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(into, attrs(inline))
  )]
  auth: Option<String>,
  /// The optional explicit market IDs list (up to 500 markets for bare `market_stats` / `spot_market_stats` / `bo_market_stats`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(attrs(inline))
  )]
  market_ids: Option<Vec<MarketId>>,
  /// The optional partial-updates flag (`market_stats/all` or multi-market `market_stats`).
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  partial: Option<bool>,
}

impl SubscribeRequest {
  /// Creates a subscribe request from a typed [`Subscription`].
  #[inline]
  pub fn from_subscription(subscription: &Subscription) -> Self {
    Self::new(subscription.channel_name())
  }
}

impl core::fmt::Debug for SubscribeRequest {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("SubscribeRequest")
      .field("channel", &self.channel)
      .field("auth", &self.auth.as_ref().map(|_| "[REDACTED]"))
      .field("market_ids", &self.market_ids)
      .field("partial", &self.partial)
      .finish()
  }
}

/// Payload of a client `"unsubscribe"` WebSocket frame.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct UnsubscribeRequest {
  /// The target channel name.
  #[view(new(into))]
  channel: String,
  /// The optional market IDs subset to remove from a multi-market `market_stats` subscription.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(attrs(inline))
  )]
  market_ids: Option<Vec<MarketId>>,
}

impl UnsubscribeRequest {
  /// Creates an unsubscribe request from a typed [`Subscription`].
  #[inline]
  pub fn from_subscription(subscription: &Subscription) -> Self {
    Self::new(subscription.channel_name())
  }
}

/// Payload of an in-band connection `"auth"` frame (`{"type":"auth","auth":"..."}`).
///
/// Redacts [`auth`](Self::auth) in [`Debug`](core::fmt::Debug) output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct AuthRequest {
  /// The authentication token.
  #[view(new(into))]
  auth: String,
}

impl core::fmt::Debug for AuthRequest {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("AuthRequest")
      .field("auth", &"[REDACTED]")
      .finish()
  }
}

/// Payload of `"type": "jsonapi/sendtx"` WebSocket transaction submission.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSendTxData {
  /// The optional client correlation ID echoed in the response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  id: Option<Utf8Bytes>,
  /// The transaction type.
  tx_type: TxType,
  /// The JSON-encoded signed transaction payload.
  ///
  /// Serialized as a nested JSON object on the WebSocket wire (`"data": {"tx_info": {...}}`),
  /// matching Lighter's `jsonapi/sendtx` handler.
  #[view(new(into))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde_helpers::json_object_str")
  )]
  tx_info: String,
  /// The optional price-protection flag.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price_protection: Option<bool>,
}

/// Payload of `"type": "jsonapi/sendtxbatch"` WebSocket batch submission (up to 50 txs).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSendTxBatchData {
  /// The optional client correlation ID echoed in the response.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    get(const = false),
    with(into, attrs(inline))
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  id: Option<Utf8Bytes>,
  /// The JSON-encoded transaction types array string.
  #[view(new(into))]
  tx_types: String,
  /// The JSON-encoded transaction infos array string.
  #[view(new(into))]
  tx_infos: String,
}

/// Outbound client-to-server Lighter WebSocket JSON frame.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsRequest {
  /// Subscribe to a public or private channel (`"type": "subscribe"`).
  Subscribe(SubscribeRequest),
  /// Unsubscribe from a channel (`"type": "unsubscribe"`).
  Unsubscribe(UnsubscribeRequest),
  /// Authenticate an open connection (`"type": "auth"`).
  Auth(AuthRequest),
  /// Application-level ping (`{"type":"ping"}`).
  Ping,
  /// Application-level pong reply (`{"type":"pong"}`).
  Pong,
  /// Submit a single signed L2 transaction (`"type": "jsonapi/sendtx"`).
  SendTx(WsSendTxData),
  /// Submit a batch of up to 50 signed L2 transactions (`"type": "jsonapi/sendtxbatch"`).
  SendTxBatch(WsSendTxBatchData),
}

#[cfg(feature = "serde")]
mod serde_impls {
  use serde::{Deserialize, Deserializer, Serialize, Serializer};

  use super::*;

  #[derive(Serialize)]
  #[serde(tag = "type")]
  enum WsRequestWireRef<'a> {
    #[serde(rename = "subscribe")]
    Subscribe {
      channel: &'a str,
      #[serde(skip_serializing_if = "Option::is_none")]
      auth: Option<&'a str>,
      #[serde(skip_serializing_if = "Option::is_none")]
      market_ids: Option<&'a [MarketId]>,
      #[serde(skip_serializing_if = "Option::is_none")]
      partial: Option<bool>,
    },
    #[serde(rename = "unsubscribe")]
    Unsubscribe {
      channel: &'a str,
      #[serde(skip_serializing_if = "Option::is_none")]
      market_ids: Option<&'a [MarketId]>,
    },
    #[serde(rename = "auth")]
    Auth { auth: &'a str },
    #[serde(rename = "ping")]
    Ping,
    #[serde(rename = "pong")]
    Pong,
    #[serde(rename = "jsonapi/sendtx")]
    SendTx { data: &'a WsSendTxData },
    #[serde(rename = "jsonapi/sendtxbatch")]
    SendTxBatch { data: &'a WsSendTxBatchData },
  }

  #[derive(Deserialize)]
  #[serde(tag = "type")]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  enum WsRequestWire {
    #[serde(rename = "subscribe")]
    Subscribe {
      channel: String,
      #[serde(default)]
      auth: Option<String>,
      #[serde(default)]
      market_ids: Option<Vec<MarketId>>,
      #[serde(default)]
      partial: Option<bool>,
    },
    #[serde(rename = "unsubscribe")]
    Unsubscribe {
      channel: String,
      #[serde(default)]
      market_ids: Option<Vec<MarketId>>,
    },
    #[serde(rename = "auth")]
    Auth { auth: String },
    #[serde(rename = "ping")]
    Ping {},
    #[serde(rename = "pong")]
    Pong {},
    #[serde(rename = "jsonapi/sendtx")]
    SendTx { data: WsSendTxData },
    #[serde(rename = "jsonapi/sendtxbatch")]
    SendTxBatch { data: WsSendTxBatchData },
  }

  impl Serialize for WsRequest {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let wire = match self {
        Self::Subscribe(req) => WsRequestWireRef::Subscribe {
          channel: req.channel.as_str(),
          auth: req.auth.as_deref(),
          market_ids: req.market_ids.as_deref(),
          partial: req.partial,
        },
        Self::Unsubscribe(req) => WsRequestWireRef::Unsubscribe {
          channel: req.channel.as_str(),
          market_ids: req.market_ids.as_deref(),
        },
        Self::Auth(req) => WsRequestWireRef::Auth {
          auth: req.auth.as_str(),
        },
        Self::Ping => WsRequestWireRef::Ping,
        Self::Pong => WsRequestWireRef::Pong,
        Self::SendTx(data) => WsRequestWireRef::SendTx { data },
        Self::SendTxBatch(data) => WsRequestWireRef::SendTxBatch { data },
      };
      wire.serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for WsRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let wire = WsRequestWire::deserialize(deserializer)?;
      Ok(match wire {
        WsRequestWire::Subscribe {
          channel,
          auth,
          market_ids,
          partial,
        } => Self::Subscribe(SubscribeRequest {
          channel,
          auth,
          market_ids,
          partial,
        }),
        WsRequestWire::Unsubscribe {
          channel,
          market_ids,
        } => Self::Unsubscribe(UnsubscribeRequest {
          channel,
          market_ids,
        }),
        WsRequestWire::Auth { auth } => Self::Auth(AuthRequest { auth }),
        WsRequestWire::Ping {} => Self::Ping,
        WsRequestWire::Pong {} => Self::Pong,
        WsRequestWire::SendTx { data } => Self::SendTx(data),
        WsRequestWire::SendTxBatch { data } => Self::SendTxBatch(data),
      })
    }
  }
}
