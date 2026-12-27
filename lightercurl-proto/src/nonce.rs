//! Deterministic Sans-I/O per-API-key nonce state machine and multi-key pool for Lighter.
//!
//! Each `(AccountIndex, ApiKeyIndex)` pair on Lighter owns an independent, strictly increasing
//! nonce sequence (`0..=2^48 - 1`). Separating workloads (such as quoting/cancels vs taker orders
//! vs transfers) onto distinct API keys avoids sequencer speed-bump head-of-line blocking.

#[cfg(any(feature = "std", feature = "alloc"))]
use std::collections::BTreeMap;

use lightercurl_types::{
  enums::ErrorCode,
  ids::{AccountIndex, ApiKeyIndex, MAX_NONCE, MAX_SKIP_NONCE_JUMP, Nonce},
};
use vitrina::View;

/// Error returned by [`OptimisticNonceState`] operations.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(view = copy, is(attrs(inline)))]
#[non_exhaustive]
pub enum NonceError {
  /// The nonce counter has not been seeded from `GET /api/v1/nextNonce` yet.
  #[error("nonce state is uninitialized; seed from /api/v1/nextNonce first")]
  Uninitialized,
  /// A sequencer pre-apply rejection invalidated the local counter; caller must resync from server.
  #[error("nonce state requires server resync from /api/v1/nextNonce")]
  ResyncRequired,
  /// Allocating the next nonce would exceed [`MAX_NONCE`].
  #[error("nonce counter exhausted (exceeds MAX_NONCE)")]
  Exhausted,
  /// A rollback was requested when no in-flight nonce matched the local head.
  #[error("cannot roll back nonce: does not match the latest allocated nonce")]
  RollbackMismatch,
  /// A `SkipTxNonce` jump target was not strictly greater than the current nonce or exceeded
  /// [`MAX_SKIP_NONCE_JUMP`].
  #[error("skip-nonce target is out of protocol bounds")]
  InvalidSkipTarget,
}

/// Outcome of submitting a signed transaction, used to drive nonce recovery.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline))
)]
#[non_exhaustive]
pub enum NonceOutcome {
  /// Synchronous API rejection (`sendTx` returned `code != 200`): nonce was NOT consumed.
  ApiRejected(ErrorCode),
  /// Sequencer pre-apply rejection (expired `ExpiredAt`, insufficient resting margin, inactive
  /// market, wrong nonce): nonce was NOT consumed and higher in-flight nonces are invalidated.
  SequencerPreApplyRejected(ErrorCode),
  /// Sequencer accepted and applied the tx (including apply-time no-ops such as post-only cross,
  /// unfilled IOC, or duplicate `clientOrderIndex`): nonce WAS consumed.
  Consumed,
  /// Transport timeout or disconnect after `code == 200`: outcome is unknown; caller must query
  /// `/api/v1/tx` or observe `account_tx` + `/api/v1/nextNonce` before re-signing.
  Ambiguous,
}

/// Recovery directive returned by [`OptimisticNonceState::record_outcome`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
#[non_exhaustive]
pub enum NonceRecoveryAction {
  /// Nonce counter remains valid and ready for the next transaction.
  Continue,
  /// Local counter was rolled back to the rejected nonce; caller may retry with that same nonce.
  RetrySameNonce,
  /// Local state is now marked dirty; caller must query `GET /api/v1/nextNonce`, call
  /// [`OptimisticNonceState::sync_from_server`], and re-sign pending transactions.
  ResyncFromServer,
  /// Outcome is uncertain; caller must inspect `GET /api/v1/tx` (or `account_tx` WS) and
  /// `GET /api/v1/nextNonce` before deciding whether to retry or re-sign.
  QueryStatusBeforeRetry,
}

/// Deterministic Sans-I/O optimistic nonce tracker for one `(AccountIndex, ApiKeyIndex)` slot.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy, get(const, attrs(inline)))]
pub struct OptimisticNonceState {
  /// Next nonce to allocate, or `None` before initial seeding.
  next_nonce: Option<Nonce>,
  /// Highest nonce confirmed consumed by the sequencer, if known.
  confirmed_nonce: Option<Nonce>,
  /// Number of optimistic allocations issued since the last confirmed or synced watermark.
  inflight_count: u32,
  /// Whether a pre-apply / wrong-nonce error requires calling `sync_from_server`.
  needs_resync: bool,
}

impl OptimisticNonceState {
  /// Creates an uninitialized nonce state (call [`sync_from_server`](Self::sync_from_server) first).
  #[inline]
  pub const fn uninitialized() -> Self {
    Self {
      next_nonce: None,
      confirmed_nonce: None,
      inflight_count: 0,
      needs_resync: false,
    }
  }

  /// Creates a nonce state seeded with `next_nonce` from `GET /api/v1/nextNonce`.
  #[inline]
  pub const fn seeded(next_nonce: Nonce) -> Self {
    Self {
      next_nonce: Some(next_nonce),
      confirmed_nonce: None,
      inflight_count: 0,
      needs_resync: false,
    }
  }

  /// Resets the local counter to the authoritative `next_nonce` returned by `GET /api/v1/nextNonce`.
  #[inline]
  pub const fn sync_from_server(&mut self, next_nonce: Nonce) {
    self.next_nonce = Some(next_nonce);
    self.inflight_count = 0;
    self.needs_resync = false;
  }

  /// Allocates the next strictly increasing [`Nonce`] for signing a transaction.
  pub const fn allocate(&mut self) -> Result<Nonce, NonceError> {
    if self.needs_resync {
      return Err(NonceError::ResyncRequired);
    }
    let Some(current) = self.next_nonce else {
      return Err(NonceError::Uninitialized);
    };
    let raw = current.get();
    if raw < 0 || raw > MAX_NONCE {
      return Err(NonceError::Exhausted);
    }
    let next = if raw == MAX_NONCE {
      None
    } else {
      Some(Nonce::new(raw + 1))
    };
    self.next_nonce = next;
    self.inflight_count = self.inflight_count.saturating_add(1);
    Ok(current)
  }

  /// Validates and advances the local counter to an explicit `SkipTxNonce` target.
  ///
  /// Lighter permits jumping forward with `L2TxAttributeType::SkipTxNonce` by strictly less than
  /// `2^47 - 1` (`MAX_SKIP_NONCE_JUMP`) up to `MAX_NONCE`.
  pub const fn allocate_skip(&mut self, target: Nonce) -> Result<Nonce, NonceError> {
    if self.needs_resync {
      return Err(NonceError::ResyncRequired);
    }
    let Some(current) = self.next_nonce else {
      return Err(NonceError::Uninitialized);
    };
    let cur = current.get();
    if cur < 0 || cur > MAX_NONCE {
      return Err(NonceError::Exhausted);
    }
    let dst = target.get();
    if dst <= cur || dst > MAX_NONCE {
      return Err(NonceError::InvalidSkipTarget);
    }
    let jump = dst - cur;
    if jump >= MAX_SKIP_NONCE_JUMP {
      return Err(NonceError::InvalidSkipTarget);
    }
    self.next_nonce = if dst == MAX_NONCE {
      None
    } else {
      Some(Nonce::new(dst + 1))
    };
    self.inflight_count = self.inflight_count.saturating_add(1);
    Ok(target)
  }

  /// Rolls back the single most recently allocated nonce (for synchronous `sendTx` API rejection).
  pub const fn rollback_last(&mut self, rejected_nonce: Nonce) -> Result<(), NonceError> {
    if self.inflight_count == 0 {
      return Err(NonceError::RollbackMismatch);
    }
    let expected_next = match self.next_nonce {
      Some(n) => n.get() - 1,
      None => MAX_NONCE,
    };
    if rejected_nonce.get() != expected_next {
      return Err(NonceError::RollbackMismatch);
    }
    self.next_nonce = Some(rejected_nonce);
    self.inflight_count -= 1;
    Ok(())
  }

  /// Applies a transaction [`NonceOutcome`] and returns the required [`NonceRecoveryAction`].
  pub const fn record_outcome(
    &mut self,
    nonce: Nonce,
    outcome: NonceOutcome,
  ) -> NonceRecoveryAction {
    match outcome {
      NonceOutcome::Consumed => {
        self.inflight_count = self.inflight_count.saturating_sub(1);
        match self.confirmed_nonce {
          Some(prev) if prev.get() >= nonce.get() => {}
          _ => self.confirmed_nonce = Some(nonce),
        }
        NonceRecoveryAction::Continue
      }
      NonceOutcome::ApiRejected(code) => {
        if code.get() == ErrorCode::INVALID_NONCE.get()
          || code.get() == ErrorCode::NON_INCREASING_NONCE.get()
          || code.get() == ErrorCode::ACCOUNT_NONCE_NOT_FOUND.get()
        {
          self.needs_resync = true;
          return NonceRecoveryAction::ResyncFromServer;
        }
        if self.rollback_last(nonce).is_ok() {
          NonceRecoveryAction::RetrySameNonce
        } else {
          self.needs_resync = true;
          NonceRecoveryAction::ResyncFromServer
        }
      }
      NonceOutcome::SequencerPreApplyRejected(_) => {
        self.needs_resync = true;
        NonceRecoveryAction::ResyncFromServer
      }
      NonceOutcome::Ambiguous => {
        self.needs_resync = true;
        NonceRecoveryAction::QueryStatusBeforeRetry
      }
    }
  }
}

/// Key identifying an independent Lighter nonce stream.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct NonceSlotKey {
  /// Owning Lighter account index.
  account_index: AccountIndex,
  /// Delegated API key slot index (`0..=254`).
  api_key_index: ApiKeyIndex,
}

/// Multi-key deterministic nonce pool tracking independent [`OptimisticNonceState`] streams per
/// `(AccountIndex, ApiKeyIndex)` pair.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KeyNoncePool {
  slots: BTreeMap<NonceSlotKey, OptimisticNonceState>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl KeyNoncePool {
  /// Creates an empty multi-key nonce pool.
  #[inline]
  pub const fn new() -> Self {
    Self {
      slots: BTreeMap::new(),
    }
  }

  /// Seeds or resyncs the nonce stream for `(account_index, api_key_index)`.
  #[inline]
  pub fn sync_from_server(
    &mut self,
    account_index: AccountIndex,
    api_key_index: ApiKeyIndex,
    next_nonce: Nonce,
  ) {
    let key = NonceSlotKey::new(account_index, api_key_index);
    self
      .slots
      .entry(key)
      .and_modify(|state| state.sync_from_server(next_nonce))
      .or_insert_with(|| OptimisticNonceState::seeded(next_nonce));
  }

  /// Allocates the next optimistic nonce for `(account_index, api_key_index)`.
  #[inline]
  pub fn allocate(
    &mut self,
    account_index: AccountIndex,
    api_key_index: ApiKeyIndex,
  ) -> Result<Nonce, NonceError> {
    let key = NonceSlotKey::new(account_index, api_key_index);
    let state = self.slots.get_mut(&key).ok_or(NonceError::Uninitialized)?;
    state.allocate()
  }

  /// Records a transaction outcome for `(account_index, api_key_index)`.
  #[inline]
  pub fn record_outcome(
    &mut self,
    account_index: AccountIndex,
    api_key_index: ApiKeyIndex,
    nonce: Nonce,
    outcome: NonceOutcome,
  ) -> Result<NonceRecoveryAction, NonceError> {
    let key = NonceSlotKey::new(account_index, api_key_index);
    let state = self.slots.get_mut(&key).ok_or(NonceError::Uninitialized)?;
    Ok(state.record_outcome(nonce, outcome))
  }

  /// Inspects the tracked [`OptimisticNonceState`] for `(account_index, api_key_index)`.
  #[inline]
  pub fn get(
    &self,
    account_index: AccountIndex,
    api_key_index: ApiKeyIndex,
  ) -> Option<&OptimisticNonceState> {
    self
      .slots
      .get(&NonceSlotKey::new(account_index, api_key_index))
  }

  /// Returns the number of tracked `(AccountIndex, ApiKeyIndex)` nonce streams.
  #[inline]
  pub fn len(&self) -> usize {
    self.slots.len()
  }

  /// Returns `true` if no nonce streams are currently tracked.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.slots.is_empty()
  }
}
