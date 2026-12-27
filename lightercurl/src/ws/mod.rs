//! Synchronous and asynchronous WebSocket clients for Lighter's `/stream` API built on
//! [`tidecurl_transport`] and [`lightercurl_proto::ws`].

use core::{fmt, time::Duration};
use std::time::Instant;

use lightercurl_proto::{
  DecodeError, EncodeError, EndpointConfigError, EndpointOptions, Endpoints, Environment,
  ws::{WsEvent, WsSession, WsSessionConfig},
};
use lightercurl_types::{
  ids::MarketId,
  ws::{Subscription, WsSendTxBatchData, WsSendTxData},
};
use tidecurl_transport::{
  AsyncWsConnector, AsyncWsTransport, ResolvedWsConnectOptions, SyncWsConnector, SyncWsTransport,
  WsConnectOptions, WsFrame, WsOptionsError,
};
#[cfg(feature = "tokio-tungstenite")]
use tidecurl_transport::{TokioTungsteniteConnector, TokioTungsteniteTransport};
#[cfg(feature = "tungstenite")]
use tidecurl_transport::{TungsteniteConnector, TungsteniteTransport};
use vitrina::View;

/// Error returned by [`SyncWsClient`] and [`AsyncWsClient`].
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum WsClientError<E> {
  /// Lighter endpoint configuration validation failed.
  #[error("invalid Lighter endpoint configuration: {0}")]
  EndpointConfig(#[from] EndpointConfigError),

  /// WebSocket connection option validation failed.
  #[error("invalid WebSocket connection options: {0}")]
  Options(#[from] WsOptionsError),

  /// Encoding a Lighter WebSocket request failed.
  #[error("failed to encode Lighter WebSocket message: {0}")]
  Encode(#[from] EncodeError),

  /// The backing WebSocket transport failed.
  #[error("WebSocket transport failed: {0}")]
  Transport(#[source] E),

  /// Decoding an inbound Lighter WebSocket message failed.
  #[error("failed to decode Lighter WebSocket message: {0}")]
  Decode(#[from] DecodeError),

  /// The WebSocket stream closed cleanly or reached EOF.
  #[error("WebSocket connection closed")]
  Closed,
}

/// Configuration bundle for connecting a [`SyncWsClient`] or [`AsyncWsClient`] to Lighter `/stream`.
///
/// Redacts authentication tokens in `Debug` output.
#[derive(Clone, PartialEq, Eq)]
pub struct WsClientOptions {
  endpoints: EndpointOptions,
  connect: WsConnectOptions,
  session: WsSessionConfig,
  readonly: bool,
  query_auth_token: Option<String>,
  connection_auth_token: Option<String>,
}

impl fmt::Debug for WsClientOptions {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("WsClientOptions")
      .field("endpoints", &self.endpoints)
      .field("connect", &self.connect)
      .field("session", &self.session)
      .field("readonly", &self.readonly)
      .field(
        "query_auth_token",
        &self.query_auth_token.as_ref().map(|_| "[REDACTED]"),
      )
      .field(
        "connection_auth_token",
        &self.connection_auth_token.as_ref().map(|_| "[REDACTED]"),
      )
      .finish()
  }
}

impl Default for WsClientOptions {
  #[inline]
  fn default() -> Self {
    Self::mainnet()
  }
}

impl WsClientOptions {
  /// Creates WebSocket client options targeting Lighter Mainnet.
  #[inline]
  pub fn mainnet() -> Self {
    Self::official(Environment::LIGHTER_MAINNET)
  }

  /// Creates WebSocket client options targeting Lighter Testnet.
  #[inline]
  pub fn testnet() -> Self {
    Self::official(Environment::LIGHTER_TESTNET)
  }

  /// Creates WebSocket client options targeting `environment`.
  #[inline]
  pub fn official(environment: Environment) -> Self {
    Self {
      endpoints: EndpointOptions::official(environment),
      connect: WsConnectOptions::new(environment.ws_url()),
      session: WsSessionConfig::public_default(),
      readonly: false,
      query_auth_token: None,
      connection_auth_token: None,
    }
  }

  /// Replaces the endpoint configuration options.
  #[must_use]
  #[inline]
  pub fn with_endpoints(mut self, endpoints: EndpointOptions) -> Self {
    self.endpoints = endpoints;
    self
  }

  /// Replaces the underlying [`WsConnectOptions`] (timeouts, handshake headers, reconnect policy).
  ///
  /// The target URL on `connect` is overwritten during [`resolve`](Self::resolve) with the
  /// resolved Lighter stream URL (including `readonly` and query `auth` parameters).
  #[must_use]
  #[inline]
  pub fn with_connect_options(mut self, connect: WsConnectOptions) -> Self {
    self.connect = connect;
    self
  }

  /// Replaces the Sans-I/O [`WsSessionConfig`].
  #[must_use]
  #[inline]
  pub const fn with_session_config(mut self, session: WsSessionConfig) -> Self {
    self.session = session;
    self
  }

  /// Toggles the `?readonly=true` query parameter on the Lighter `/stream` URL.
  #[must_use]
  #[inline]
  pub const fn with_readonly(mut self, readonly: bool) -> Self {
    self.readonly = readonly;
    self
  }

  /// Sets an optional `?auth=<token>` handshake query parameter on the `/stream` URL.
  #[must_use]
  #[inline]
  pub fn with_query_auth_token(mut self, token: impl Into<String>) -> Self {
    self.query_auth_token = Some(token.into());
    self
  }

  /// Sets an optional in-band connection authentication token (`{"type":"auth","auth":"..."}`)
  /// transmitted automatically upon connect and replay.
  #[must_use]
  #[inline]
  pub fn with_connection_auth_token(mut self, token: impl Into<String>) -> Self {
    self.connection_auth_token = Some(token.into());
    self
  }

  /// Returns the endpoint options.
  #[inline]
  pub const fn endpoints(&self) -> &EndpointOptions {
    &self.endpoints
  }

  /// Returns the transport connection options.
  #[inline]
  pub const fn connect_options(&self) -> &WsConnectOptions {
    &self.connect
  }

  /// Returns the Sans-I/O session configuration.
  #[inline]
  pub const fn session_config(&self) -> WsSessionConfig {
    self.session
  }

  /// Returns whether `?readonly=true` is enabled.
  #[inline]
  pub const fn is_readonly(&self) -> bool {
    self.readonly
  }

  /// Validates endpoints and transport connection options into resolved descriptors.
  pub fn resolve(
    &self,
  ) -> Result<
    (Endpoints, ResolvedWsConnectOptions, WsSessionConfig),
    WsClientError<core::convert::Infallible>,
  > {
    let endpoints = self.endpoints.resolve()?;
    let url = endpoints.ws_url_with_params(self.readonly, self.query_auth_token.as_deref());
    let resolved = self.connect.clone().with_url(url).resolve()?;
    Ok((endpoints, resolved, self.session))
  }
}

fn elapsed_ms(started_at: Instant) -> u64 {
  u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
}

fn build_connected_session(
  options: &WsClientOptions,
  session_cfg: WsSessionConfig,
  now_ms: u64,
) -> Result<WsSession, EncodeError> {
  let mut session = WsSession::new(session_cfg);
  if let Some(ref token) = options.connection_auth_token {
    session.set_connection_auth(token.clone())?;
  }
  session.handle_connected(now_ms)?;
  Ok(session)
}

/// Synchronous Lighter WebSocket client driving [`WsSession`] over any [`SyncWsTransport`].
#[derive(Debug)]
pub struct SyncWsClient<T> {
  endpoints: Endpoints,
  session: WsSession,
  transport: T,
  started_at: Instant,
}

impl<T> SyncWsClient<T> {
  /// Returns the resolved Lighter [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns a shared reference to the underlying Sans-I/O [`WsSession`].
  #[inline]
  pub const fn session(&self) -> &WsSession {
    &self.session
  }

  /// Returns a mutable reference to the underlying Sans-I/O [`WsSession`].
  #[inline]
  pub const fn session_mut(&mut self) -> &mut WsSession {
    &mut self.session
  }

  /// Returns a shared reference to the backing WebSocket transport.
  #[inline]
  pub const fn transport(&self) -> &T {
    &self.transport
  }

  /// Returns a mutable reference to the backing WebSocket transport.
  #[inline]
  pub const fn transport_mut(&mut self) -> &mut T {
    &mut self.transport
  }

  /// Consumes this client and returns the backing WebSocket transport.
  #[inline]
  pub fn into_transport(self) -> T {
    self.transport
  }

  /// Returns the duration until the next Sans-I/O heartbeat or outbound-pacing deadline, if any.
  #[inline]
  pub fn next_timeout_delay(&self) -> Option<Duration> {
    let deadline_ms = self.session.poll_timeout()?;
    let now_ms = elapsed_ms(self.started_at);
    Some(Duration::from_millis(deadline_ms.saturating_sub(now_ms)))
  }
}

impl<T: SyncWsTransport> SyncWsClient<T> {
  /// Establishes a synchronous Lighter WebSocket connection using `connector` and `options`.
  pub fn connect<C>(
    connector: &C,
    options: &WsClientOptions,
  ) -> Result<Self, WsClientError<T::Error>>
  where
    C: SyncWsConnector<Transport = T>,
  {
    let (endpoints, resolved, session_cfg) = match options.resolve() {
      Ok(parts) => parts,
      Err(WsClientError::EndpointConfig(err)) => return Err(WsClientError::EndpointConfig(err)),
      Err(WsClientError::Options(err)) => return Err(WsClientError::Options(err)),
      Err(WsClientError::Encode(err)) => return Err(WsClientError::Encode(err)),
      Err(WsClientError::Decode(err)) => return Err(WsClientError::Decode(err)),
      Err(WsClientError::Closed) => return Err(WsClientError::Closed),
      Err(WsClientError::Transport(never)) => match never {},
    };
    let transport = connector
      .connect(&resolved)
      .map_err(WsClientError::Transport)?;
    let started_at = Instant::now();
    let session = build_connected_session(options, session_cfg, 0)?;
    let mut client = Self {
      endpoints,
      session,
      transport,
      started_at,
    };
    client.flush_outbound()?;
    Ok(client)
  }

  /// Flushes all ready outbound JSON frames from [`WsSession`] through the transport.
  pub fn flush_outbound(&mut self) -> Result<usize, WsClientError<T::Error>> {
    let mut sent = 0;
    while let Some(msg) = self.session.poll_transmit(elapsed_ms(self.started_at)) {
      self
        .transport
        .send_frame(WsFrame::Text(msg.into_string()))
        .map_err(|err| {
          self.session.handle_disconnected();
          WsClientError::Transport(err)
        })?;
      sent += 1;
    }
    Ok(sent)
  }

  /// Registers a channel subscription and flushes its outbound `"subscribe"` frame immediately.
  pub fn subscribe(
    &mut self,
    subscription: Subscription,
    auth_token: Option<String>,
  ) -> Result<bool, WsClientError<T::Error>> {
    let added = self.session.subscribe(subscription, auth_token)?;
    self.flush_outbound()?;
    Ok(added)
  }

  /// Registers a channel subscription with optional `market_ids` and `partial` flags and flushes.
  pub fn subscribe_with_options(
    &mut self,
    subscription: Subscription,
    auth_token: Option<String>,
    market_ids: Option<Vec<MarketId>>,
    partial: Option<bool>,
  ) -> Result<bool, WsClientError<T::Error>> {
    let added =
      self
        .session
        .subscribe_with_options(subscription, auth_token, market_ids, partial)?;
    self.flush_outbound()?;
    Ok(added)
  }

  /// Re-queues and flushes a `"subscribe"` frame for an already-tracked subscription without
  /// unsubscribing first.
  pub fn resubscribe(
    &mut self,
    subscription: &Subscription,
  ) -> Result<bool, WsClientError<T::Error>> {
    let queued = self.session.resubscribe(subscription)?;
    self.flush_outbound()?;
    Ok(queued)
  }

  /// Removes a tracked subscription and flushes its outbound `"unsubscribe"` frame.
  pub fn unsubscribe(
    &mut self,
    subscription: &Subscription,
  ) -> Result<bool, WsClientError<T::Error>> {
    let removed = self.session.unsubscribe(subscription)?;
    self.flush_outbound()?;
    Ok(removed)
  }

  /// Sends a single signed L2 transaction over WebSocket (`"type": "jsonapi/sendtx"`).
  pub fn send_tx(&mut self, data: WsSendTxData) -> Result<(), WsClientError<T::Error>> {
    self.session.send_tx(data)?;
    self.flush_outbound()?;
    Ok(())
  }

  /// Sends a batch of signed L2 transactions over WebSocket (`"type": "jsonapi/sendtxbatch"`).
  pub fn send_tx_batch(&mut self, data: WsSendTxBatchData) -> Result<(), WsClientError<T::Error>> {
    self.session.send_tx_batch(data)?;
    self.flush_outbound()?;
    Ok(())
  }

  /// Advances keepalive timers, flushes outbound frames, and waits up to `read_timeout` for the
  /// next application-level [`WsEvent`].
  ///
  /// Returns `Ok(None)` when `read_timeout` (or a non-event heartbeat tick) elapses without an
  /// event ready. Automatically replies to RFC 6455 Ping frames and server application pings.
  pub fn next_event(
    &mut self,
    read_timeout: Option<Duration>,
  ) -> Result<Option<WsEvent>, WsClientError<T::Error>> {
    loop {
      if let Some(ev) = self.session.poll_event() {
        return Ok(Some(ev));
      }
      self.session.handle_timeout(elapsed_ms(self.started_at));
      self.flush_outbound()?;
      if let Some(ev) = self.session.poll_event() {
        return Ok(Some(ev));
      }

      let effective_timeout = match (read_timeout, self.next_timeout_delay()) {
        (Some(user), Some(session)) => Some(user.min(session)),
        (Some(user), None) => Some(user),
        (None, Some(session)) => Some(session),
        (None, None) => None,
      };

      match self
        .transport
        .read_frame(effective_timeout)
        .map_err(|err| {
          self.session.handle_disconnected();
          WsClientError::Transport(err)
        })? {
        Some(WsFrame::Text(text)) => {
          self
            .session
            .handle_message_str(&text, elapsed_ms(self.started_at))?;
          self.flush_outbound()?;
        }
        Some(WsFrame::Binary(bytes)) => {
          self
            .session
            .handle_message_bytes(&bytes, elapsed_ms(self.started_at))?;
          self.flush_outbound()?;
        }
        Some(WsFrame::Ping(payload)) => {
          self
            .transport
            .send_frame(WsFrame::Pong(payload))
            .map_err(|err| {
              self.session.handle_disconnected();
              WsClientError::Transport(err)
            })?;
        }
        Some(WsFrame::Pong(_)) => {}
        Some(WsFrame::Close) => {
          self.session.handle_disconnected();
          return Err(WsClientError::Closed);
        }
        None => {
          self.session.handle_timeout(elapsed_ms(self.started_at));
          self.flush_outbound()?;
          return Ok(self.session.poll_event());
        }
      }
    }
  }

  /// Marks the session disconnected and sends a clean WebSocket close frame.
  pub fn close(&mut self) -> Result<(), WsClientError<T::Error>> {
    self.session.handle_disconnected();
    self.transport.close().map_err(WsClientError::Transport)
  }
}

/// Asynchronous Lighter WebSocket client driving [`WsSession`] over any [`AsyncWsTransport`].
#[derive(Debug)]
pub struct AsyncWsClient<T> {
  endpoints: Endpoints,
  session: WsSession,
  transport: T,
  started_at: Instant,
}

impl<T> AsyncWsClient<T> {
  /// Returns the resolved Lighter [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns a shared reference to the underlying Sans-I/O [`WsSession`].
  #[inline]
  pub const fn session(&self) -> &WsSession {
    &self.session
  }

  /// Returns a mutable reference to the underlying Sans-I/O [`WsSession`].
  #[inline]
  pub const fn session_mut(&mut self) -> &mut WsSession {
    &mut self.session
  }

  /// Returns a shared reference to the backing WebSocket transport.
  #[inline]
  pub const fn transport(&self) -> &T {
    &self.transport
  }

  /// Returns a mutable reference to the backing WebSocket transport.
  #[inline]
  pub const fn transport_mut(&mut self) -> &mut T {
    &mut self.transport
  }

  /// Consumes this client and returns the backing WebSocket transport.
  #[inline]
  pub fn into_transport(self) -> T {
    self.transport
  }

  /// Returns the duration until the next Sans-I/O heartbeat or outbound-pacing deadline, if any.
  #[inline]
  pub fn next_timeout_delay(&self) -> Option<Duration> {
    let deadline_ms = self.session.poll_timeout()?;
    let now_ms = elapsed_ms(self.started_at);
    Some(Duration::from_millis(deadline_ms.saturating_sub(now_ms)))
  }
}

impl<T: AsyncWsTransport> AsyncWsClient<T> {
  /// Establishes an asynchronous Lighter WebSocket connection using `connector` and `options`.
  pub async fn connect<C>(
    connector: &C,
    options: &WsClientOptions,
  ) -> Result<Self, WsClientError<T::Error>>
  where
    C: AsyncWsConnector<Transport = T>,
  {
    let (endpoints, resolved, session_cfg) = match options.resolve() {
      Ok(parts) => parts,
      Err(WsClientError::EndpointConfig(err)) => return Err(WsClientError::EndpointConfig(err)),
      Err(WsClientError::Options(err)) => return Err(WsClientError::Options(err)),
      Err(WsClientError::Encode(err)) => return Err(WsClientError::Encode(err)),
      Err(WsClientError::Decode(err)) => return Err(WsClientError::Decode(err)),
      Err(WsClientError::Closed) => return Err(WsClientError::Closed),
      Err(WsClientError::Transport(never)) => match never {},
    };
    let transport = connector
      .connect(&resolved)
      .await
      .map_err(WsClientError::Transport)?;
    let started_at = Instant::now();
    let session = build_connected_session(options, session_cfg, 0)?;
    let mut client = Self {
      endpoints,
      session,
      transport,
      started_at,
    };
    client.flush_outbound().await?;
    Ok(client)
  }

  /// Flushes all ready outbound JSON frames from [`WsSession`] through the transport asynchronously.
  pub async fn flush_outbound(&mut self) -> Result<usize, WsClientError<T::Error>> {
    let mut sent = 0;
    while let Some(msg) = self.session.poll_transmit(elapsed_ms(self.started_at)) {
      self
        .transport
        .send_frame(WsFrame::Text(msg.into_string()))
        .await
        .map_err(|err| {
          self.session.handle_disconnected();
          WsClientError::Transport(err)
        })?;
      sent += 1;
    }
    Ok(sent)
  }

  /// Advances keepalive and outbound-pacing timers to the current monotonic clock, flushing any
  /// newly scheduled frames and returning any triggered event (such as [`WsEvent::HeartbeatTimeout`]).
  pub async fn tick_timeout(&mut self) -> Result<Option<WsEvent>, WsClientError<T::Error>> {
    self.session.handle_timeout(elapsed_ms(self.started_at));
    self.flush_outbound().await?;
    Ok(self.session.poll_event())
  }

  /// Registers a channel subscription and flushes its outbound `"subscribe"` frame asynchronously.
  pub async fn subscribe(
    &mut self,
    subscription: Subscription,
    auth_token: Option<String>,
  ) -> Result<bool, WsClientError<T::Error>> {
    let added = self.session.subscribe(subscription, auth_token)?;
    self.flush_outbound().await?;
    Ok(added)
  }

  /// Registers a channel subscription with optional `market_ids` and `partial` flags and flushes.
  pub async fn subscribe_with_options(
    &mut self,
    subscription: Subscription,
    auth_token: Option<String>,
    market_ids: Option<Vec<MarketId>>,
    partial: Option<bool>,
  ) -> Result<bool, WsClientError<T::Error>> {
    let added =
      self
        .session
        .subscribe_with_options(subscription, auth_token, market_ids, partial)?;
    self.flush_outbound().await?;
    Ok(added)
  }

  /// Re-queues and flushes a `"subscribe"` frame for an already-tracked subscription asynchronously
  /// without unsubscribing first.
  pub async fn resubscribe(
    &mut self,
    subscription: &Subscription,
  ) -> Result<bool, WsClientError<T::Error>> {
    let queued = self.session.resubscribe(subscription)?;
    self.flush_outbound().await?;
    Ok(queued)
  }

  /// Removes a tracked subscription and flushes its outbound `"unsubscribe"` frame asynchronously.
  pub async fn unsubscribe(
    &mut self,
    subscription: &Subscription,
  ) -> Result<bool, WsClientError<T::Error>> {
    let removed = self.session.unsubscribe(subscription)?;
    self.flush_outbound().await?;
    Ok(removed)
  }

  /// Sends a single signed L2 transaction over WebSocket (`"type": "jsonapi/sendtx"`).
  pub async fn send_tx(&mut self, data: WsSendTxData) -> Result<(), WsClientError<T::Error>> {
    self.session.send_tx(data)?;
    self.flush_outbound().await?;
    Ok(())
  }

  /// Sends a batch of signed L2 transactions over WebSocket (`"type": "jsonapi/sendtxbatch"`).
  pub async fn send_tx_batch(
    &mut self,
    data: WsSendTxBatchData,
  ) -> Result<(), WsClientError<T::Error>> {
    self.session.send_tx_batch(data)?;
    self.flush_outbound().await?;
    Ok(())
  }

  /// Awaits the next application-level [`WsEvent`], automatically replying to RFC 6455 Ping frames
  /// and server application pings.
  pub async fn next_event(&mut self) -> Result<WsEvent, WsClientError<T::Error>> {
    loop {
      if let Some(ev) = self.session.poll_event() {
        return Ok(ev);
      }
      if let Some(ev) = self.tick_timeout().await? {
        return Ok(ev);
      }
      match self.transport.read_frame().await.map_err(|err| {
        self.session.handle_disconnected();
        WsClientError::Transport(err)
      })? {
        Some(WsFrame::Text(text)) => {
          self
            .session
            .handle_message_str(&text, elapsed_ms(self.started_at))?;
          self.flush_outbound().await?;
        }
        Some(WsFrame::Binary(bytes)) => {
          self
            .session
            .handle_message_bytes(&bytes, elapsed_ms(self.started_at))?;
          self.flush_outbound().await?;
        }
        Some(WsFrame::Ping(payload)) => {
          self
            .transport
            .send_frame(WsFrame::Pong(payload))
            .await
            .map_err(|err| {
              self.session.handle_disconnected();
              WsClientError::Transport(err)
            })?;
        }
        Some(WsFrame::Pong(_)) => {}
        Some(WsFrame::Close) | None => {
          self.session.handle_disconnected();
          return Err(WsClientError::Closed);
        }
      }
    }
  }

  /// Marks the session disconnected and initiates a clean WebSocket close handshake asynchronously.
  pub async fn close(&mut self) -> Result<(), WsClientError<T::Error>> {
    self.session.handle_disconnected();
    self
      .transport
      .close()
      .await
      .map_err(WsClientError::Transport)
  }
}

/// Blocking Lighter WebSocket client backed by [`tidecurl_transport::TungsteniteTransport`].
#[cfg(feature = "tungstenite")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "std", feature = "tungstenite", feature = "serde")))
)]
pub type TungsteniteWsClient = SyncWsClient<TungsteniteTransport>;

#[cfg(feature = "tungstenite")]
impl TungsteniteWsClient {
  /// Connects to Lighter `/stream` synchronously using `tungstenite` and the shared default
  /// `rustls` configuration.
  pub fn connect_default(
    options: &WsClientOptions,
  ) -> Result<Self, WsClientError<<TungsteniteTransport as SyncWsTransport>::Error>> {
    let connector = TungsteniteConnector::new();
    Self::connect(&connector, options)
  }
}

/// Asynchronous Lighter WebSocket client backed by
/// [`tidecurl_transport::TokioTungsteniteTransport`].
#[cfg(feature = "tokio-tungstenite")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "std", feature = "tokio-tungstenite", feature = "serde")))
)]
pub type TokioTungsteniteWsClient = AsyncWsClient<TokioTungsteniteTransport>;

#[cfg(feature = "tokio-tungstenite")]
impl TokioTungsteniteWsClient {
  /// Connects to Lighter `/stream` asynchronously using `tokio-tungstenite` and the shared default
  /// `rustls` configuration.
  pub async fn connect_default(
    options: &WsClientOptions,
  ) -> Result<Self, WsClientError<<TokioTungsteniteTransport as AsyncWsTransport>::Error>> {
    let connector = TokioTungsteniteConnector::new();
    Self::connect(&connector, options).await
  }
}
