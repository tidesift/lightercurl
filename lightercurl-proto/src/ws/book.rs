//! Deterministic Sans-I/O incremental L2 order-book state applier for Lighter's
//! `order_book/{market_id}` channel.

use core::cmp::Reverse;
use std::{format, vec::Vec};

use lightercurl_types::{
  Decimal, Utf8Bytes,
  ids::{MarketId, Nonce},
  ws::{WsOrderBookLevel, WsOrderBookUpdate},
};
use tidecurl_utils::utf8_from_string;
use vitrina::View;

/// Channel mismatch details carried by [`L2BookError::ChannelMismatch`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[error("L2 update channel mismatch: expected `{expected}`, got `{got}`")]
pub struct L2ChannelMismatch {
  /// Expected colon-delimited channel name (`"order_book:{market_id}"`).
  #[view(get(const = false))]
  expected: Utf8Bytes,
  /// Incoming channel name received on the update frame.
  #[view(get(const = false))]
  got: Utf8Bytes,
}

/// Nonce continuity gap details carried by [`L2BookError::NonceGap`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[error("L2 update nonce discontinuity: expected begin_nonce {expected}, got {got:?}")]
pub struct L2NonceGap {
  /// Previous applied `order_book.nonce` expected as the incoming `begin_nonce`.
  expected: Nonce,
  /// Incoming `order_book.begin_nonce` value (`None` if omitted by the frame).
  got: Option<Nonce>,
}

/// Error returned when initializing or applying a [`WsOrderBookUpdate`] to [`L2BookState`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum L2BookError {
  /// The snapshot or delta targeted a different channel than this book state.
  #[error(transparent)]
  ChannelMismatch(#[from] L2ChannelMismatch),
  /// An incremental delta did not chain cleanly from the previous `order_book.nonce`.
  #[error(transparent)]
  NonceGap(#[from] L2NonceGap),
}

/// Transport-blind, in-memory L2 order book reconstructed from a Lighter `subscribed/order_book`
/// snapshot and subsequent `update/order_book` 50 ms batched deltas.
///
/// Maintains `bids` sorted descending by price (`bids()[0]` is best bid) and `asks` sorted
/// ascending by price (`asks()[0]` is best ask). Any incoming level with `size == 0` removes that
/// price level; non-zero sizes insert or overwrite the price level.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
pub struct L2BookState {
  /// Market ID tracked by this order book.
  market_id: MarketId,
  /// Canonical response channel name (`"order_book:{market_id}"`).
  #[view(get(const = false))]
  channel: Utf8Bytes,
  /// Latest applied matching-engine nonce (`order_book.nonce`).
  last_nonce: Nonce,
  /// Latest applied API-server offset.
  last_offset: i64,
  /// Server message timestamp of the latest applied frame in Unix milliseconds.
  last_timestamp_ms: i64,
  /// Bid levels sorted descending by price.
  bids: Vec<WsOrderBookLevel>,
  /// Ask levels sorted ascending by price.
  asks: Vec<WsOrderBookLevel>,
}

impl L2BookState {
  /// Initializes an [`L2BookState`] for `market_id` from a `subscribed/order_book` snapshot.
  pub fn from_snapshot(
    market_id: MarketId,
    snapshot: &WsOrderBookUpdate,
  ) -> Result<Self, L2BookError> {
    let expected = utf8_from_string(format!("order_book:{market_id}"));
    if snapshot.channel() != expected.as_str() {
      return Err(L2BookError::ChannelMismatch(L2ChannelMismatch::new(
        expected,
        Utf8Bytes::copy_from_str(snapshot.channel()),
      )));
    }
    let book = snapshot.order_book();
    let mut bids: Vec<WsOrderBookLevel> = book
      .bids()
      .iter()
      .copied()
      .filter(|lvl| !lvl.size().is_zero())
      .collect();
    let mut asks: Vec<WsOrderBookLevel> = book
      .asks()
      .iter()
      .copied()
      .filter(|lvl| !lvl.size().is_zero())
      .collect();
    bids.sort_by_key(|lvl| Reverse(lvl.price()));
    asks.sort_by_key(|lvl| lvl.price());

    Ok(Self {
      market_id,
      channel: expected,
      last_nonce: book.nonce(),
      last_offset: snapshot.offset(),
      last_timestamp_ms: snapshot.timestamp(),
      bids,
      asks,
    })
  }

  /// Replaces the entire book state with a fresh `subscribed/order_book` snapshot (for example
  /// after reconnect or recovering from [`L2BookError::NonceGap`]).
  pub fn reset_snapshot(&mut self, snapshot: &WsOrderBookUpdate) -> Result<(), L2BookError> {
    if snapshot.channel() != self.channel.as_str() {
      return Err(L2BookError::ChannelMismatch(L2ChannelMismatch::new(
        self.channel.clone(),
        Utf8Bytes::copy_from_str(snapshot.channel()),
      )));
    }
    let book = snapshot.order_book();
    self.bids.clear();
    self.bids.extend(
      book
        .bids()
        .iter()
        .copied()
        .filter(|lvl| !lvl.size().is_zero()),
    );
    self.bids.sort_by_key(|lvl| Reverse(lvl.price()));
    self.asks.clear();
    self.asks.extend(
      book
        .asks()
        .iter()
        .copied()
        .filter(|lvl| !lvl.size().is_zero()),
    );
    self.asks.sort_by_key(|lvl| lvl.price());
    self.last_nonce = book.nonce();
    self.last_offset = snapshot.offset();
    self.last_timestamp_ms = snapshot.timestamp();
    Ok(())
  }

  /// Applies an incremental `update/order_book` delta atomically.
  ///
  /// Validates channel identity and Lighter's continuity invariant
  /// (`update.order_book().begin_nonce() == Some(self.last_nonce())`) before mutating levels.
  pub fn apply_update(&mut self, update: &WsOrderBookUpdate) -> Result<(), L2BookError> {
    if update.channel() != self.channel.as_str() {
      return Err(L2BookError::ChannelMismatch(L2ChannelMismatch::new(
        self.channel.clone(),
        Utf8Bytes::copy_from_str(update.channel()),
      )));
    }
    let book = update.order_book();
    if book.begin_nonce() != Some(self.last_nonce) {
      return Err(L2BookError::NonceGap(L2NonceGap::new(
        self.last_nonce,
        book.begin_nonce(),
      )));
    }

    apply_side_updates(&mut self.bids, book.bids(), true);
    apply_side_updates(&mut self.asks, book.asks(), false);
    self.last_nonce = book.nonce();
    self.last_offset = update.offset();
    self.last_timestamp_ms = update.timestamp();
    Ok(())
  }

  /// Returns the best (highest) bid level, if the bid side is non-empty.
  #[inline]
  pub fn best_bid(&self) -> Option<WsOrderBookLevel> {
    self.bids.first().copied()
  }

  /// Returns the best (lowest) ask level, if the ask side is non-empty.
  #[inline]
  pub fn best_ask(&self) -> Option<WsOrderBookLevel> {
    self.asks.first().copied()
  }

  /// Returns the mid price `(best_bid + best_ask) / 2` when both sides are non-empty.
  #[inline]
  pub fn mid_price(&self) -> Option<Decimal> {
    let bid = self.best_bid()?.price();
    let ask = self.best_ask()?.price();
    let two = Decimal::ONE.checked_add(Decimal::ONE)?;
    bid.checked_add(ask)?.checked_div(two)
  }

  /// Returns the top-of-book spread `best_ask - best_bid` when both sides are non-empty.
  #[inline]
  pub fn spread(&self) -> Option<Decimal> {
    let bid = self.best_bid()?.price();
    let ask = self.best_ask()?.price();
    ask.checked_sub(bid)
  }
}

fn apply_side_updates(
  levels: &mut Vec<WsOrderBookLevel>,
  updates: &[WsOrderBookLevel],
  descending: bool,
) {
  for &update in updates {
    let pos = levels.binary_search_by(|existing| {
      let ord = existing.price().cmp(&update.price());
      if descending { ord.reverse() } else { ord }
    });
    match (pos, update.size().is_zero()) {
      (Ok(idx), true) => {
        levels.remove(idx);
      }
      (Ok(idx), false) => {
        levels[idx] = update;
      }
      (Err(_), true) => {}
      (Err(idx), false) => {
        levels.insert(idx, update);
      }
    }
  }
}
