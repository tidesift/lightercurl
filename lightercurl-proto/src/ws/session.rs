//! Deterministic, transport-blind Sans-I/O WebSocket session state machine for Lighter `/stream`.

use std::{
  boxed::Box,
  collections::{BTreeMap, VecDeque},
  format,
  string::String,
  vec::Vec,
};

use lightercurl_types::{
  ids::MarketId,
  ws::{
    AuthRequest, SubscribeRequest, Subscription, UnsubscribeRequest, WsConnected, WsErrorEnvelope,
    WsMessage, WsRequest, WsSendTxBatchData, WsSendTxBatchResponse, WsSendTxData, WsSendTxResponse,
    WsShutdown,
  },
};
use vitrina::View;

use super::{
  codec::{decode_ws_message, decode_ws_message_str, encode_ws_request},
  limits::{
    DEFAULT_MAX_OUTBOUND_MESSAGES_PER_MINUTE, DEFAULT_PING_INTERVAL_MS, DEFAULT_PONG_TIMEOUT_MS,
    MAX_MARKET_IDS_PER_SUBSCRIPTION, MAX_SUBSCRIPTIONS_PER_CONNECTION, OUTBOUND_RATE_WINDOW_MS,
  },
};
use crate::{
  auth::AuthToken,
  batch::validate_batch_arrays,
  error::{DecodeError, EncodeError},
  rate_limit::{RateLimitBudget, RateLimitConfig},
};

/// Configuration for [`WsSession`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)), with(const, attrs(inline)))]
pub struct WsSessionConfig {
  /// Duration of inbound silence in milliseconds before scheduling an application `ping`
  /// (`0` disables client-initiated application pings).
  ping_interval_ms: u64,
  /// Duration in milliseconds to wait for `pong` before emitting [`WsEvent::HeartbeatTimeout`].
  pong_timeout_ms: u64,
  /// Maximum concurrent channel subscriptions tracked by this session.
  max_subscriptions: usize,
  /// Maximum outbound JSON messages permitted per [`outbound_rate_window_ms`](Self::outbound_rate_window_ms)
  /// (`0` disables local outbound pacing).
  max_outbound_messages_per_minute: u32,
  /// Rolling outbound rate-limit window duration in milliseconds.
  outbound_rate_window_ms: u64,
}

impl WsSessionConfig {
  /// Creates a configuration with Lighter's documented defaults and limits.
  #[inline]
  pub const fn public_default() -> Self {
    Self {
      ping_interval_ms: DEFAULT_PING_INTERVAL_MS,
      pong_timeout_ms: DEFAULT_PONG_TIMEOUT_MS,
      max_subscriptions: MAX_SUBSCRIPTIONS_PER_CONNECTION,
      max_outbound_messages_per_minute: DEFAULT_MAX_OUTBOUND_MESSAGES_PER_MINUTE,
      outbound_rate_window_ms: OUTBOUND_RATE_WINDOW_MS,
    }
  }
}

impl Default for WsSessionConfig {
  #[inline]
  fn default() -> Self {
    Self::public_default()
  }
}

/// Lifecycle state of a tracked subscription inside [`WsSession`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum SubscriptionState {
  /// Subscribe frame queued or transmitted; waiting for server `subscribed/*` snapshot.
  PendingSubscribe,
  /// Server delivered `subscribed/*` snapshot; stream is active.
  Active,
  /// Unsubscribe frame queued or transmitted; awaiting removal.
  PendingUnsubscribe,
}

/// Classification of an outbound Lighter WebSocket JSON frame produced by
/// [`WsSession::poll_transmit`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum WsOutboundKind {
  /// `"type": "subscribe"` frame.
  Subscribe,
  /// `"type": "unsubscribe"` frame.
  Unsubscribe,
  /// `"type": "auth"` frame.
  Auth,
  /// `"type": "ping"` heartbeat frame.
  Ping,
  /// `"type": "pong"` reply to a server ping.
  Pong,
  /// `"type": "jsonapi/sendtx"` frame.
  SendTx,
  /// `"type": "jsonapi/sendtxbatch"` frame.
  SendTxBatch,
}

/// Outbound UTF-8 JSON text frame ready to be written to the WebSocket transport.
///
/// Redacts the frame payload in [`Debug`](core::fmt::Debug) output (printing only `kind` and
/// `payload_len`) because `auth` and private `subscribe` frames carry authentication tokens.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(get(attrs(inline)))]
pub struct WsOutboundMessage {
  /// Classification of this outbound frame.
  #[view(get(const))]
  kind: WsOutboundKind,
  /// Compact UTF-8 JSON text payload.
  #[view(
    get(rename = as_str),
    get(name = as_bytes, type = &[u8], fn = String::as_bytes, attrs(inline)),
    into(rename = into_string, attrs(inline))
  )]
  payload: String,
}

impl core::fmt::Debug for WsOutboundMessage {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("WsOutboundMessage")
      .field("kind", &self.kind)
      .field("payload_len", &self.payload.len())
      .finish()
  }
}

impl WsOutboundMessage {
  #[inline]
  const fn new(kind: WsOutboundKind, payload: String) -> Self {
    Self { kind, payload }
  }
}

/// Application-level event emitted by [`WsSession::poll_event`].
#[derive(Debug, Clone, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsEvent {
  /// Server sent the initial `"connected"` greeting frame.
  Connected(WsConnected),
  /// Server confirmed in-band connection authentication (`"authenticated"`).
  Authenticated,
  /// Server acknowledged a tracked subscription via its initial `subscribed/*` snapshot.
  Subscribed(Subscription),
  /// A tracked subscription was removed after unsubscribing.
  Unsubscribed(Subscription),
  /// Server replied to an application `ping`, carrying measured RTT in ms if correlated.
  Pong(Option<u64>),
  /// No `pong` arrived within [`WsSessionConfig::pong_timeout_ms`]; driver should reconnect.
  HeartbeatTimeout,
  /// Server sent `"shutdown"` (`close_in_ms`) ahead of WebSocket close code `1012`.
  ServerDraining(WsShutdown),
  /// Server reported a WebSocket protocol or subscription error envelope.
  ProtocolError(WsErrorEnvelope),
  /// Server accepted a single WebSocket transaction submission (`"type": "jsonapi/sendtx"`).
  SendTxResponse(WsSendTxResponse),
  /// Server accepted a WebSocket batch transaction submission (`"type": "jsonapi/sendtxbatch"`).
  SendTxBatchResponse(WsSendTxBatchResponse),
  /// Decoded inbound Lighter data or snapshot message.
  Message(Box<WsMessage>),
}

#[derive(Debug, Clone)]
struct TrackedSubscription {
  subscription: Subscription,
  state: SubscriptionState,
  auth: Option<AuthToken>,
  market_ids: Option<Vec<MarketId>>,
  partial: Option<bool>,
}

/// Deterministic, transport-blind Sans-I/O Lighter WebSocket application state machine.
///
/// Tracks connection authentication, slash-vs-colon subscription correlation, automatic replay on
/// reconnect, server-initiated `ping` -> `pong` replies, client-initiated keepalive timeouts,
/// graceful `shutdown` draining alerts, and outbound message pacing.
#[derive(Debug, Clone)]
pub struct WsSession {
  config: WsSessionConfig,
  connected: bool,
  authenticated: bool,
  connection_auth: Option<AuthToken>,
  /// Tracked subscriptions keyed by canonical slash-delimited `channel_name`.
  subscriptions: BTreeMap<String, TrackedSubscription>,
  /// Reverse index for responses whose channels identify the full subscription.
  response_to_channel: BTreeMap<String, String>,
  outbound: VecDeque<WsOutboundMessage>,
  events: VecDeque<WsEvent>,
  outbound_budget: Option<RateLimitBudget>,
  outbound_unblock_at_ms: Option<u64>,
  last_inbound_ms: u64,
  ping_queued: bool,
  ping_sent_at_ms: Option<u64>,
  heartbeat_timed_out: bool,
}

impl WsSession {
  /// Creates a new disconnected [`WsSession`] with `config`.
  pub fn new(config: WsSessionConfig) -> Self {
    let outbound_budget = if config.max_outbound_messages_per_minute > 0 {
      Some(RateLimitBudget::new(
        RateLimitConfig::new(
          config.max_outbound_messages_per_minute,
          config.outbound_rate_window_ms,
        ),
        0,
      ))
    } else {
      None
    };
    Self {
      config,
      connected: false,
      authenticated: false,
      connection_auth: None,
      subscriptions: BTreeMap::new(),
      response_to_channel: BTreeMap::new(),
      outbound: VecDeque::new(),
      events: VecDeque::new(),
      outbound_budget,
      outbound_unblock_at_ms: None,
      last_inbound_ms: 0,
      ping_queued: false,
      ping_sent_at_ms: None,
      heartbeat_timed_out: false,
    }
  }

  /// Creates a new disconnected [`WsSession`] using [`WsSessionConfig::public_default`].
  #[inline]
  pub fn with_defaults() -> Self {
    Self::new(WsSessionConfig::public_default())
  }

  /// Returns the session configuration.
  #[inline]
  pub const fn config(&self) -> WsSessionConfig {
    self.config
  }

  /// Returns `true` if the underlying transport is currently connected.
  #[inline]
  pub const fn is_connected(&self) -> bool {
    self.connected
  }

  /// Returns `true` if the current connection has received `"type": "authenticated"`.
  #[inline]
  pub const fn is_authenticated(&self) -> bool {
    self.authenticated
  }

  /// Returns the number of tracked subscriptions (excluding already removed entries).
  #[inline]
  pub fn subscription_count(&self) -> usize {
    self.subscriptions.len()
  }

  /// Returns the tracked lifecycle state for `subscription`, if present.
  #[inline]
  pub fn subscription_state(&self, subscription: &Subscription) -> Option<SubscriptionState> {
    let key = subscription.channel_name();
    self.subscriptions.get(&key).map(|entry| entry.state)
  }

  /// Configures an in-band connection authentication token (`{"type":"auth","auth":"..."}`).
  ///
  /// If already connected, immediately queues an `auth` frame; on future reconnects, the token is
  /// replayed automatically before subscriptions.
  pub fn set_connection_auth(&mut self, token: impl Into<String>) -> Result<(), EncodeError> {
    let token = token.into();
    if token.is_empty() {
      return Err(EncodeError::MissingAuth);
    }
    let auth_token = AuthToken::from(token);
    if self.connected {
      let frame = encode_ws_request(&WsRequest::Auth(AuthRequest::new(auth_token.as_str())))?;
      self
        .outbound
        .push_back(WsOutboundMessage::new(WsOutboundKind::Auth, frame));
    }
    self.connection_auth = Some(auth_token);
    self.authenticated = false;
    Ok(())
  }

  /// Clears any stored connection-level authentication token.
  #[inline]
  pub fn clear_connection_auth(&mut self) {
    self.connection_auth = None;
    self.authenticated = false;
  }

  /// Registers a channel subscription and queues a `"subscribe"` frame if connected.
  ///
  /// Returns `Ok(true)` if a new subscription was added or re-activated, or `Ok(false)` if it was
  /// already tracked as pending or active. Private channels requiring an `"auth"` field return
  /// [`EncodeError::MissingAuth`] when `auth_token` is absent or empty.
  pub fn subscribe(
    &mut self,
    subscription: Subscription,
    auth_token: Option<String>,
  ) -> Result<bool, EncodeError> {
    self.subscribe_with_options(subscription, auth_token, None, None)
  }

  /// Registers a channel subscription with optional `market_ids` (up to 500) and `partial` flags
  /// for multi-market `market_stats` / `spot_market_stats` / `bo_market_stats` streams.
  pub fn subscribe_with_options(
    &mut self,
    subscription: Subscription,
    auth_token: Option<String>,
    market_ids: Option<Vec<MarketId>>,
    partial: Option<bool>,
  ) -> Result<bool, EncodeError> {
    if subscription.requires_auth() && auth_token.as_deref().is_none_or(|token| token.is_empty()) {
      return Err(EncodeError::MissingAuth);
    }
    if let Some(ref ids) = market_ids {
      if ids.is_empty() {
        return Err(EncodeError::InvalidInput(
          "market_ids must not be empty when specified",
        ));
      }
      if ids.len() > MAX_MARKET_IDS_PER_SUBSCRIPTION {
        return Err(EncodeError::InvalidInput(
          "market_ids exceeds MAX_MARKET_IDS_PER_SUBSCRIPTION (500)",
        ));
      }
    }

    let key = subscription.channel_name();
    if let Some(existing) = self.subscriptions.get(&key)
      && existing.state != SubscriptionState::PendingUnsubscribe
      && existing.market_ids == market_ids
      && existing.partial == partial
    {
      return Ok(false);
    }
    if !self.subscriptions.contains_key(&key)
      && self.subscriptions.len() >= self.config.max_subscriptions
    {
      return Err(EncodeError::InvalidInput(
        "maximum concurrent WebSocket subscriptions exceeded",
      ));
    }

    let response_key = if matches!(&subscription, Subscription::AccountOrders(_)) {
      None
    } else {
      Some(subscription.response_channel())
    };
    let entry = TrackedSubscription {
      subscription,
      state: SubscriptionState::PendingSubscribe,
      auth: auth_token.map(AuthToken::from),
      market_ids,
      partial,
    };
    if self.connected {
      let frame = encode_tracked_subscribe(&entry)?;
      self
        .outbound
        .push_back(WsOutboundMessage::new(WsOutboundKind::Subscribe, frame));
    }
    if let Some(response_key) = response_key {
      self.response_to_channel.insert(response_key, key.clone());
    }
    self.subscriptions.insert(key, entry);
    Ok(true)
  }

  /// Re-queues a `"subscribe"` frame for an already-tracked subscription without unsubscribing
  /// first (for example after a server-side `trade id gap` error on `trade/all`).
  ///
  /// Preserves the tracked authentication token, `market_ids`, and `partial` flags:
  /// - If tracked and connected: sets state to [`SubscriptionState::PendingSubscribe`], queues the
  ///   same `"subscribe"` frame again, and returns `Ok(true)`.
  /// - If tracked and disconnected: sets state to [`SubscriptionState::PendingSubscribe`] without
  ///   queuing a frame (connect replay sends it) and returns `Ok(true)`.
  /// - If not tracked: returns `Ok(false)`.
  pub fn resubscribe(&mut self, subscription: &Subscription) -> Result<bool, EncodeError> {
    let key = subscription.channel_name();
    let Some(entry) = self.subscriptions.get_mut(&key) else {
      return Ok(false);
    };
    if self.connected {
      let frame = encode_tracked_subscribe(entry)?;
      entry.state = SubscriptionState::PendingSubscribe;
      self
        .outbound
        .push_back(WsOutboundMessage::new(WsOutboundKind::Subscribe, frame));
    } else {
      entry.state = SubscriptionState::PendingSubscribe;
    }
    Ok(true)
  }

  /// Removes a tracked subscription and queues an `"unsubscribe"` frame if connected.
  ///
  /// Returns `Ok(true)` if the subscription was tracked, or `Ok(false)` if unknown.
  pub fn unsubscribe(&mut self, subscription: &Subscription) -> Result<bool, EncodeError> {
    let key = subscription.channel_name();
    let Some(entry) = self.subscriptions.remove(&key) else {
      return Ok(false);
    };
    if !matches!(&entry.subscription, Subscription::AccountOrders(_)) {
      self
        .response_to_channel
        .remove(&entry.subscription.response_channel());
    }
    if self.connected {
      let mut req = UnsubscribeRequest::from_subscription(&entry.subscription);
      if let Some(ids) = entry.market_ids {
        req = req.with_market_ids(ids);
      }
      let frame = encode_ws_request(&WsRequest::Unsubscribe(req))?;
      self
        .outbound
        .push_back(WsOutboundMessage::new(WsOutboundKind::Unsubscribe, frame));
    }
    self
      .events
      .push_back(WsEvent::Unsubscribed(entry.subscription));
    Ok(true)
  }

  /// Queues a single signed L2 transaction over WebSocket (`"type": "jsonapi/sendtx"`).
  pub fn send_tx(&mut self, data: WsSendTxData) -> Result<(), EncodeError> {
    if !self.connected {
      return Err(EncodeError::InvalidInput(
        "cannot send WebSocket transaction while disconnected",
      ));
    }
    if data.tx_info().is_empty() {
      return Err(EncodeError::InvalidInput("tx_info must not be empty"));
    }
    let frame = encode_ws_request(&WsRequest::SendTx(data))?;
    self
      .outbound
      .push_back(WsOutboundMessage::new(WsOutboundKind::SendTx, frame));
    Ok(())
  }

  /// Queues a batch of signed L2 transactions over WebSocket (`"type": "jsonapi/sendtxbatch"`).
  pub fn send_tx_batch(&mut self, data: WsSendTxBatchData) -> Result<(), EncodeError> {
    if !self.connected {
      return Err(EncodeError::InvalidInput(
        "cannot send WebSocket transaction batch while disconnected",
      ));
    }
    validate_batch_arrays(data.tx_types(), data.tx_infos())?;
    let frame = encode_ws_request(&WsRequest::SendTxBatch(data))?;
    self
      .outbound
      .push_back(WsOutboundMessage::new(WsOutboundKind::SendTxBatch, frame));
    Ok(())
  }

  /// Notifies the session that the WebSocket transport connected at `now_ms`.
  ///
  /// Automatically queues connection-level `auth` (if configured) and replays all tracked
  /// subscriptions in deterministic channel order.
  pub fn handle_connected(&mut self, now_ms: u64) -> Result<(), EncodeError> {
    self.connected = true;
    self.authenticated = false;
    self.last_inbound_ms = now_ms;
    self.ping_queued = false;
    self.ping_sent_at_ms = None;
    self.heartbeat_timed_out = false;
    self.outbound.clear();
    self.outbound_unblock_at_ms = None;
    if self.config.max_outbound_messages_per_minute > 0 {
      self.outbound_budget = Some(RateLimitBudget::new(
        RateLimitConfig::new(
          self.config.max_outbound_messages_per_minute,
          self.config.outbound_rate_window_ms,
        ),
        now_ms,
      ));
    }

    if let Some(ref token) = self.connection_auth {
      let frame = encode_ws_request(&WsRequest::Auth(AuthRequest::new(token.as_str())))?;
      self
        .outbound
        .push_back(WsOutboundMessage::new(WsOutboundKind::Auth, frame));
    }

    for entry in self.subscriptions.values_mut() {
      entry.state = SubscriptionState::PendingSubscribe;
      let frame = encode_tracked_subscribe(entry)?;
      self
        .outbound
        .push_back(WsOutboundMessage::new(WsOutboundKind::Subscribe, frame));
    }
    Ok(())
  }

  /// Notifies the session that the underlying WebSocket transport disconnected.
  ///
  /// Preserves all active/pending subscriptions (marking them [`SubscriptionState::PendingSubscribe`])
  /// so [`handle_connected`](Self::handle_connected) replays them automatically on reconnect.
  pub fn handle_disconnected(&mut self) {
    self.connected = false;
    self.authenticated = false;
    self.ping_queued = false;
    self.ping_sent_at_ms = None;
    self.heartbeat_timed_out = false;
    self.outbound.clear();
    self.outbound_unblock_at_ms = None;
    for entry in self.subscriptions.values_mut() {
      entry.state = SubscriptionState::PendingSubscribe;
    }
  }

  /// Feeds a raw UTF-8 JSON message byte slice received at `now_ms`.
  #[inline]
  pub fn handle_message_bytes(&mut self, bytes: &[u8], now_ms: u64) -> Result<(), DecodeError> {
    let msg = decode_ws_message(bytes)?;
    self.handle_message(msg, now_ms);
    Ok(())
  }

  /// Feeds a UTF-8 JSON text frame string received at `now_ms`.
  #[inline]
  pub fn handle_message_str(&mut self, text: &str, now_ms: u64) -> Result<(), DecodeError> {
    let msg = decode_ws_message_str(text)?;
    self.handle_message(msg, now_ms);
    Ok(())
  }

  /// Processes an already-decoded inbound [`WsMessage`] at `now_ms`.
  pub fn handle_message(&mut self, msg: WsMessage, now_ms: u64) {
    self.last_inbound_ms = now_ms;
    match msg {
      WsMessage::Connected(connected) => {
        self.events.push_back(WsEvent::Connected(connected));
      }
      WsMessage::Authenticated => {
        self.authenticated = true;
        self.events.push_back(WsEvent::Authenticated);
      }
      WsMessage::Ping => {
        if self.connected {
          // Server-initiated application ping expects an immediate `{"type":"pong"}` reply.
          self.outbound.push_front(WsOutboundMessage::new(
            WsOutboundKind::Pong,
            String::from(r#"{"type":"pong"}"#),
          ));
        }
      }
      WsMessage::Pong => {
        let rtt = self
          .ping_sent_at_ms
          .take()
          .map(|sent| now_ms.saturating_sub(sent));
        self.heartbeat_timed_out = false;
        self.events.push_back(WsEvent::Pong(rtt));
      }
      WsMessage::Shutdown(shutdown) => {
        self.events.push_back(WsEvent::ServerDraining(shutdown));
      }
      WsMessage::Unsubscribed(_) => {
        // `unsubscribe()` already removed the local subscription and emitted
        // `WsEvent::Unsubscribed`; ignore server acknowledgements (including delayed ones
        // arriving after a subsequent resubscription) to prevent duplicate events or state loss.
      }
      WsMessage::SendTxResponse(resp) => {
        self.events.push_back(WsEvent::SendTxResponse(resp));
      }
      WsMessage::SendTxBatchResponse(resp) => {
        self.events.push_back(WsEvent::SendTxBatchResponse(resp));
      }
      WsMessage::Error(err) => {
        self.events.push_back(WsEvent::ProtocolError(err));
      }
      other => {
        // Account-order responses carry the account separately from the market channel.
        let key = match &other {
          WsMessage::SubscribedAccountOrders(snapshot) => snapshot
            .channel()
            .strip_prefix("account_orders:")
            .map(|market| format!("account_orders/{market}/{}", snapshot.account())),
          _ => subscribed_response_channel(&other)
            .and_then(|channel| self.response_to_channel.get(channel).cloned()),
        };
        if let Some(key) = key
          && let Some(entry) = self.subscriptions.get_mut(&key)
          && entry.state == SubscriptionState::PendingSubscribe
        {
          entry.state = SubscriptionState::Active;
          self
            .events
            .push_back(WsEvent::Subscribed(entry.subscription.clone()));
        }
        self.events.push_back(WsEvent::Message(Box::new(other)));
      }
    }
  }

  /// Returns the earliest monotonic millisecond timestamp at which the driver must call
  /// [`handle_timeout`](Self::handle_timeout) or retry [`poll_transmit`](Self::poll_transmit).
  pub fn poll_timeout(&self) -> Option<u64> {
    if !self.connected {
      return None;
    }
    let mut earliest: Option<u64> = self.outbound_unblock_at_ms;
    if let Some(sent_at) = self.ping_sent_at_ms {
      if !self.heartbeat_timed_out && self.config.pong_timeout_ms > 0 {
        let deadline = sent_at.saturating_add(self.config.pong_timeout_ms);
        earliest = Some(earliest.map_or(deadline, |prev| prev.min(deadline)));
      }
    } else if !self.ping_queued && self.config.ping_interval_ms > 0 {
      let deadline = self
        .last_inbound_ms
        .saturating_add(self.config.ping_interval_ms);
      earliest = Some(earliest.map_or(deadline, |prev| prev.min(deadline)));
    }
    earliest
  }

  /// Advances internal keepalive timers to `now_ms`.
  pub fn handle_timeout(&mut self, now_ms: u64) {
    if !self.connected {
      return;
    }
    if let Some(unblock) = self.outbound_unblock_at_ms
      && now_ms >= unblock
    {
      self.outbound_unblock_at_ms = None;
    }
    if let Some(sent_at) = self.ping_sent_at_ms {
      if !self.heartbeat_timed_out
        && self.config.pong_timeout_ms > 0
        && now_ms >= sent_at.saturating_add(self.config.pong_timeout_ms)
      {
        self.heartbeat_timed_out = true;
        self.events.push_back(WsEvent::HeartbeatTimeout);
      }
    } else if !self.ping_queued
      && self.config.ping_interval_ms > 0
      && now_ms
        >= self
          .last_inbound_ms
          .saturating_add(self.config.ping_interval_ms)
    {
      self.ping_queued = true;
      self.outbound.push_back(WsOutboundMessage::new(
        WsOutboundKind::Ping,
        String::from(r#"{"type":"ping"}"#),
      ));
    }
  }

  /// Pops the next outbound WebSocket text frame ready to transmit at `now_ms`, respecting local
  /// outbound pacing (`Pong` replies bypass throttling).
  pub fn poll_transmit(&mut self, now_ms: u64) -> Option<WsOutboundMessage> {
    if !self.connected {
      return None;
    }
    let front = self.outbound.front()?;
    if front.kind == WsOutboundKind::Pong {
      return self.outbound.pop_front();
    }
    if let Some(ref mut budget) = self.outbound_budget {
      if let Err(wait_ms) = budget.try_acquire(1, now_ms) {
        self.outbound_unblock_at_ms = Some(now_ms.saturating_add(wait_ms));
        return None;
      }
      self.outbound_unblock_at_ms = None;
    }
    let message = self.outbound.pop_front()?;
    if message.kind == WsOutboundKind::Ping {
      self.ping_queued = false;
      self.ping_sent_at_ms = Some(now_ms);
    }
    Some(message)
  }

  /// Pops the next buffered application [`WsEvent`].
  #[inline]
  pub fn poll_event(&mut self) -> Option<WsEvent> {
    self.events.pop_front()
  }
}

fn encode_tracked_subscribe(entry: &TrackedSubscription) -> Result<String, EncodeError> {
  let mut req = SubscribeRequest::from_subscription(&entry.subscription);
  if let Some(ref token) = entry.auth {
    req = req.with_auth(token.as_str());
  }
  if let Some(ref ids) = entry.market_ids {
    req = req.with_market_ids(ids.clone());
  }
  if let Some(partial) = entry.partial {
    req = req.with_partial(partial);
  }
  encode_ws_request(&WsRequest::Subscribe(req))
}

fn subscribed_response_channel(msg: &WsMessage) -> Option<&str> {
  match msg {
    WsMessage::SubscribedOrderBook(v) => Some(v.channel()),
    WsMessage::SubscribedTicker(v) => Some(v.channel()),
    WsMessage::SubscribedMarketStats(v) => Some(v.channel()),
    WsMessage::SubscribedSpotMarketStats(v) => Some(v.channel()),
    WsMessage::SubscribedTrade(v) => Some(v.channel()),
    WsMessage::SubscribedCandle(v) => Some(v.channel()),
    WsMessage::SubscribedMarkPriceCandle(v) => Some(v.channel()),
    WsMessage::SubscribedHeight(v) => Some(v.channel()),
    WsMessage::SubscribedAccountAll(v) => Some(v.channel()),
    WsMessage::SubscribedAccountMarket(v) => Some(v.channel()),
    WsMessage::SubscribedUserStats(v) => Some(v.channel()),
    WsMessage::SubscribedAccountTx(v) => Some(v.channel()),
    WsMessage::SubscribedAccountAllOrders(v) => Some(v.channel()),
    WsMessage::SubscribedAccountAllTrades(v) => Some(v.channel()),
    WsMessage::SubscribedAccountAggregatedTrades(v) => Some(v.channel()),
    WsMessage::SubscribedAccountAllPositions(v) => Some(v.channel()),
    WsMessage::SubscribedAccountAllAssets(v) => Some(v.channel()),
    WsMessage::SubscribedAccountSpotAvgEntryPrices(v) => Some(v.channel()),
    WsMessage::SubscribedPoolData(v) => Some(v.channel()),
    WsMessage::SubscribedPoolInfo(v) => Some(v.channel()),
    WsMessage::SubscribedNotification(v) => Some(v.channel()),
    WsMessage::SubscribedLivePoints(v) => Some(v.channel()),
    _ => None,
  }
}
