//! Retry policy for notification handlers.
//!
//! A notification handler may fail because of a transient dependency outage
//! (database connection reset, temporary network error). Instead of returning
//! the failure acknowledgement immediately and waiting for the provider's next
//! retry, [`NotifyRouter`](crate::NotifyRouter) can retry the handler a few
//! times with exponential backoff when configured with a [`RetryPolicy`].

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rspay_core::Error;

/// Default maximum number of handler attempts (1 initial + 2 retries).
pub const DEFAULT_MAX_ATTEMPTS: u32 = 3;
/// Default backoff before the first retry.
pub const DEFAULT_INITIAL_BACKOFF: Duration = Duration::from_millis(100);
/// Default upper bound for a single backoff delay.
pub const DEFAULT_MAX_BACKOFF: Duration = Duration::from_secs(2);

/// Predicate deciding whether a handler error should be retried.
type RetryPredicate = Arc<dyn Fn(&Error) -> bool + Send + Sync>;

/// Retry policy applied to notification handlers.
///
/// Backoff grows exponentially (`initial_backoff * multiplier^(attempt - 1)`)
/// capped at `max_backoff`. Jitter adds up to 25% of the computed delay to
/// avoid synchronized retries across instances.
#[derive(Clone)]
pub struct RetryPolicy {
  max_attempts: u32,
  initial_backoff: Duration,
  max_backoff: Duration,
  multiplier: u32,
  jitter: bool,
  predicate: RetryPredicate,
}

impl std::fmt::Debug for RetryPolicy {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("RetryPolicy")
      .field("max_attempts", &self.max_attempts)
      .field("initial_backoff", &self.initial_backoff)
      .field("max_backoff", &self.max_backoff)
      .field("multiplier", &self.multiplier)
      .field("jitter", &self.jitter)
      .finish_non_exhaustive()
  }
}

impl Default for RetryPolicy {
  fn default() -> Self {
    Self::new(DEFAULT_MAX_ATTEMPTS)
  }
}

impl RetryPolicy {
  /// Create a policy with up to `max_attempts` total handler attempts
  /// (values below 1 are treated as 1).
  ///
  /// By default every handler error except [`Error::InvalidParam`] and
  /// [`Error::Config`] is retried.
  pub fn new(max_attempts: u32) -> Self {
    Self {
      max_attempts: max_attempts.max(1),
      initial_backoff: DEFAULT_INITIAL_BACKOFF,
      max_backoff: DEFAULT_MAX_BACKOFF,
      multiplier: 2,
      jitter: true,
      predicate: Arc::new(default_retry_predicate),
    }
  }

  /// Set the backoff before the first retry.
  #[must_use]
  pub fn initial_backoff(mut self, backoff: Duration) -> Self {
    self.initial_backoff = backoff;
    self
  }

  /// Set the maximum backoff between attempts.
  #[must_use]
  pub fn max_backoff(mut self, backoff: Duration) -> Self {
    self.max_backoff = backoff;
    self
  }

  /// Set the exponential backoff multiplier (values below 1 are treated as 1).
  #[must_use]
  pub fn multiplier(mut self, multiplier: u32) -> Self {
    self.multiplier = multiplier.max(1);
    self
  }

  /// Enable or disable jitter (enabled by default).
  #[must_use]
  pub fn jitter(mut self, jitter: bool) -> Self {
    self.jitter = jitter;
    self
  }

  /// Replace the predicate deciding which handler errors are retried.
  ///
  /// Verification errors are never retried regardless of this predicate.
  #[must_use]
  pub fn retry_if<F>(mut self, predicate: F) -> Self
  where
    F: Fn(&Error) -> bool + Send + Sync + 'static,
  {
    self.predicate = Arc::new(predicate);
    self
  }

  /// Maximum number of handler attempts.
  pub fn max_attempts(&self) -> u32 {
    self.max_attempts
  }

  /// Returns true when `attempt` (1-based) should be retried after a failure.
  pub fn should_retry(&self, attempt: u32, err: &Error) -> bool {
    attempt < self.max_attempts && (self.predicate)(err)
  }

  /// Backoff delay before `attempt` (1-based: the delay after attempt 1 is
  /// the backoff before attempt 2).
  pub fn backoff(&self, attempt: u32) -> Duration {
    let exponent = attempt.saturating_sub(1);
    let mut delay = self.initial_backoff;
    for _ in 0..exponent {
      delay = delay.saturating_mul(self.multiplier);
      if delay >= self.max_backoff {
        return self.max_backoff;
      }
    }
    let delay = delay.min(self.max_backoff);
    if self.jitter && !delay.is_zero() {
      delay + jitter_fraction(delay)
    } else {
      delay
    }
  }
}

/// Default retry predicate: transient failures are retried, while parameter
/// and configuration errors indicate a programming mistake.
fn default_retry_predicate(err: &Error) -> bool {
  !matches!(err, Error::InvalidParam(_) | Error::Config(_))
}

/// Deterministic jitter of up to 25% of `delay`, seeded from the clock.
fn jitter_fraction(delay: Duration) -> Duration {
  let nanos = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_or(0, |elapsed| elapsed.subsec_nanos());
  let max_jitter = u64::try_from((delay.as_nanos() / 4).min(u128::from(u64::MAX))).unwrap_or(u64::MAX);
  if max_jitter == 0 {
    return Duration::ZERO;
  }
  let mixed = u64::from(nanos).wrapping_mul(6_364_136_223_846_793_005) >> 32;
  Duration::from_nanos(mixed % (max_jitter + 1))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn backoff_grows_exponentially_and_caps() {
    let policy = RetryPolicy::new(5)
      .initial_backoff(Duration::from_millis(100))
      .max_backoff(Duration::from_millis(500))
      .multiplier(2)
      .jitter(false);
    assert_eq!(policy.backoff(1), Duration::from_millis(100));
    assert_eq!(policy.backoff(2), Duration::from_millis(200));
    assert_eq!(policy.backoff(3), Duration::from_millis(400));
    assert_eq!(policy.backoff(4), Duration::from_millis(500));
    assert_eq!(policy.backoff(10), Duration::from_millis(500));
  }

  #[test]
  fn jitter_stays_within_bounds() {
    let policy = RetryPolicy::new(3)
      .initial_backoff(Duration::from_millis(100))
      .jitter(true);
    for _ in 0..50 {
      let delay = policy.backoff(1);
      assert!(delay >= Duration::from_millis(100), "delay = {delay:?}");
      assert!(delay <= Duration::from_millis(125), "delay = {delay:?}");
    }
  }

  #[test]
  fn should_retry_respects_max_attempts_and_predicate() {
    let policy = RetryPolicy::new(3).jitter(false);
    let transient = Error::UnexpectedResponse("database timeout".into());
    let invalid = Error::invalid_param("bad order");

    assert!(policy.should_retry(1, &transient));
    assert!(policy.should_retry(2, &transient));
    assert!(!policy.should_retry(3, &transient));
    assert!(!policy.should_retry(1, &invalid));
    assert!(!policy.should_retry(1, &Error::config("missing key")));

    // Custom predicate overrides the default.
    let policy = RetryPolicy::new(2).retry_if(|err| matches!(err, Error::InvalidParam(_)));
    assert!(policy.should_retry(1, &invalid));
    assert!(!policy.should_retry(1, &transient));

    // Attempts below 1 are clamped to 1.
    let single = RetryPolicy::new(0);
    assert_eq!(single.max_attempts(), 1);
    assert!(!single.should_retry(1, &transient));
  }
}
