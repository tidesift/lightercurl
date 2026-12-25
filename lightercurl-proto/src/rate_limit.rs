//! Deterministic, Sans-I/O rolling-window rate-limit budget tracker for Lighter HTTP and WS APIs.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

/// Minimum per-request weight charged on Lighter Standard accounts (`400`, yielding at most `60`
/// requests per minute or `24,000 / weight` when lower).
pub const DEFAULT_STANDARD_MIN_WEIGHT: u32 = 400;

/// Default Lighter Standard and Premium REST weight limit per minute (`24,000` weight / 60 s).
pub const DEFAULT_PREMIUM_WEIGHT_LIMIT: u32 = 24_000;

/// Default Lighter Builder-account REST weight limit per minute (`240,000` weight / 60 s).
pub const DEFAULT_BUILDER_WEIGHT_LIMIT: u32 = 240_000;

/// Default Lighter on Robinhood Chain Builder-account REST weight limit per minute
/// (`150,000` weight / 60 s).
pub const DEFAULT_ROBINHOOD_BUILDER_WEIGHT_LIMIT: u32 = 150_000;

/// Default Lighter on Robinhood Chain Plus-account REST weight limit per minute
/// (`120,000` weight / 60 s).
pub const DEFAULT_ROBINHOOD_PLUS_WEIGHT_LIMIT: u32 = 120_000;

/// Default rolling rate-limit window duration in milliseconds (60 seconds).
pub const DEFAULT_WINDOW_MS: u64 = 60_000;

/// Configuration for [`RateLimitBudget`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  new(const, attrs(inline)),
  get(const, attrs(inline)),
  with(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RateLimitConfig {
  /// Maximum weight permitted per rolling window.
  max_weight: u32,
  /// Rolling refill window duration in milliseconds.
  window_ms: u64,
  /// Minimum weight charged per non-zero request (`0` disables the per-request floor).
  #[view(new(init(value = 0)))]
  #[cfg_attr(feature = "serde", serde(default))]
  min_weight: u32,
}

impl RateLimitConfig {
  /// Creates the default Lighter Standard-tier REST rate-limit configuration
  /// (`24,000` weight / `60,000` ms, minimum charge `400` per non-zero request).
  ///
  /// Matches Lighter's documented Standard rule: at most `60` requests per minute, or
  /// `24,000 / weight` where that is lower.
  #[inline]
  pub const fn standard_default() -> Self {
    Self::new(DEFAULT_PREMIUM_WEIGHT_LIMIT, DEFAULT_WINDOW_MS)
      .with_min_weight(DEFAULT_STANDARD_MIN_WEIGHT)
  }

  /// Creates the default Lighter Premium-tier REST rate-limit configuration
  /// (`24,000` weight / `60,000` ms, no minimum weight floor).
  #[inline]
  pub const fn premium_default() -> Self {
    Self::new(DEFAULT_PREMIUM_WEIGHT_LIMIT, DEFAULT_WINDOW_MS)
  }

  /// Creates the default Lighter Builder-tier REST rate-limit configuration
  /// (`240,000` weight / `60,000` ms, no minimum weight floor).
  #[inline]
  pub const fn builder_default() -> Self {
    Self::new(DEFAULT_BUILDER_WEIGHT_LIMIT, DEFAULT_WINDOW_MS)
  }

  /// Creates the default Lighter on Robinhood Chain Builder-tier REST rate-limit configuration
  /// (`150,000` weight / `60,000` ms, no minimum weight floor).
  #[inline]
  pub const fn robinhood_builder_default() -> Self {
    Self::new(DEFAULT_ROBINHOOD_BUILDER_WEIGHT_LIMIT, DEFAULT_WINDOW_MS)
  }

  /// Creates the default Lighter on Robinhood Chain Plus-tier REST rate-limit configuration
  /// (`120,000` weight / `60,000` ms, no minimum weight floor).
  #[inline]
  pub const fn robinhood_plus_default() -> Self {
    Self::new(DEFAULT_ROBINHOOD_PLUS_WEIGHT_LIMIT, DEFAULT_WINDOW_MS)
  }
}

impl Default for RateLimitConfig {
  #[inline]
  fn default() -> Self {
    Self::standard_default()
  }
}

/// Deterministic, Sans-I/O weight-based rate-limit budget tracker for Lighter APIs.
///
/// Tracks weight consumption across a rolling refill window and explicit server `Retry-After`
/// cool-downs using caller-supplied monotonic millisecond timestamps (`now_ms`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
pub struct RateLimitBudget {
  /// The normalized rate-limit configuration.
  config: RateLimitConfig,
  /// Remaining weight scaled by `window_ms` for exact integer refill arithmetic without drift.
  #[view(skip)]
  scaled_available: u128,
  #[view(skip)]
  last_refill_ms: u64,
  #[view(skip)]
  blocked_until_ms: u64,
}

impl RateLimitBudget {
  /// Creates a new full budget initialized at `now_ms`.
  #[inline]
  pub const fn new(config: RateLimitConfig, now_ms: u64) -> Self {
    let window_ms = if config.window_ms == 0 {
      1
    } else {
      config.window_ms
    };
    let normalized = RateLimitConfig {
      max_weight: config.max_weight,
      window_ms,
      min_weight: config.min_weight,
    };
    Self {
      config: normalized,
      scaled_available: (normalized.max_weight as u128) * (window_ms as u128),
      last_refill_ms: now_ms,
      blocked_until_ms: now_ms,
    }
  }

  /// Creates a budget initialized with [`RateLimitConfig::standard_default`] at `now_ms`.
  #[inline]
  pub const fn with_standard_defaults(now_ms: u64) -> Self {
    Self::new(RateLimitConfig::standard_default(), now_ms)
  }

  /// Creates a budget initialized with [`RateLimitConfig::premium_default`] at `now_ms`.
  #[inline]
  pub const fn with_premium_defaults(now_ms: u64) -> Self {
    Self::new(RateLimitConfig::premium_default(), now_ms)
  }

  /// Creates a budget initialized with [`RateLimitConfig::builder_default`] at `now_ms`.
  #[inline]
  pub const fn with_builder_defaults(now_ms: u64) -> Self {
    Self::new(RateLimitConfig::builder_default(), now_ms)
  }

  /// Creates a budget initialized with [`RateLimitConfig::robinhood_builder_default`] at `now_ms`.
  #[inline]
  pub const fn with_robinhood_builder_defaults(now_ms: u64) -> Self {
    Self::new(RateLimitConfig::robinhood_builder_default(), now_ms)
  }

  /// Creates a budget initialized with [`RateLimitConfig::robinhood_plus_default`] at `now_ms`.
  #[inline]
  pub const fn with_robinhood_plus_defaults(now_ms: u64) -> Self {
    Self::new(RateLimitConfig::robinhood_plus_default(), now_ms)
  }

  fn refill(&mut self, now_ms: u64) {
    let elapsed = now_ms.saturating_sub(self.last_refill_ms);
    if elapsed == 0 {
      return;
    }
    self.last_refill_ms = now_ms;
    let capacity = (self.config.max_weight as u128) * (self.config.window_ms as u128);
    let added = (elapsed as u128).saturating_mul(self.config.max_weight as u128);
    self.scaled_available = self.scaled_available.saturating_add(added).min(capacity);
  }

  /// Returns the whole-unit weight currently available at `now_ms` (`0` while a server cooldown is active).
  #[inline]
  pub fn available(&mut self, now_ms: u64) -> u32 {
    self.refill(now_ms);
    if now_ms < self.blocked_until_ms {
      return 0;
    }
    (self.scaled_available / (self.config.window_ms as u128)) as u32
  }

  /// Attempts to reserve `weight` units at `now_ms`.
  ///
  /// Non-zero weights are charged `weight.max(config.min_weight())`; a `weight` of `0` stays free
  /// (unless a server cooldown is active).
  ///
  /// Returns `Ok(())` if the budget covers the effective charge, or `Err(wait_ms)` indicating how
  /// many milliseconds to wait before retrying.
  pub fn try_acquire(&mut self, weight: u32, now_ms: u64) -> Result<(), u64> {
    self.refill(now_ms);
    if now_ms < self.blocked_until_ms {
      return Err(self.blocked_until_ms - now_ms);
    }
    if weight == 0 {
      return Ok(());
    }
    let max_weight = self.config.max_weight;
    if max_weight == 0 {
      return Err(self.config.window_ms);
    }

    let charge = weight.max(self.config.min_weight);
    let needed = (charge as u128) * (self.config.window_ms as u128);
    if self.scaled_available >= needed {
      self.scaled_available -= needed;
      return Ok(());
    }

    let deficit = needed - self.scaled_available;
    let wait_ms = deficit.div_ceil(max_weight as u128);
    Err(u64::try_from(wait_ms).unwrap_or(u64::MAX))
  }

  /// Records a server-requested cooldown (`HTTP 429` / `Retry-After`) lasting `cooldown_ms` from `now_ms`.
  ///
  /// Lighter enforces two distinct cooldown regimes: `60` seconds from the firewall, and
  /// `weight / (total weight / 60)` seconds from the API servers.
  #[inline]
  pub fn record_rate_limited(&mut self, now_ms: u64, cooldown_ms: u64) {
    self.refill(now_ms);
    self.scaled_available = 0;
    let until = now_ms.saturating_add(cooldown_ms);
    if until > self.blocked_until_ms {
      self.blocked_until_ms = until;
    }
  }

  /// Returns the remaining server cooldown in milliseconds at `now_ms`, or `0` if unblocked.
  #[inline]
  pub const fn cooldown_remaining_ms(&self, now_ms: u64) -> u64 {
    self.blocked_until_ms.saturating_sub(now_ms)
  }
}
