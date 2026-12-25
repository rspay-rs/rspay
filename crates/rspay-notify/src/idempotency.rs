//! Idempotency helpers for payment notifications.
//!
//! Payment providers retry notifications until they receive the success
//! acknowledgement. [`NotifyRouter`](crate::NotifyRouter) can be configured
//! with an [`IdempotencyStore`] so duplicate deliveries skip the business
//! handler and still return the channel's success acknowledgement.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use rspay_core::{NotifyEvent, Result};

/// Default time-to-live for a processed notification key (24 hours).
pub const DEFAULT_IDEMPOTENCY_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Build a stable deduplication key for a verified notification.
///
/// Prefers the provider notification id when present (Alipay `notify_id`,
/// WeChat v3 `id`, Douyin `id`, PayPal event id), otherwise falls back to
/// channel, event type, order number, transaction number and state.
pub fn idempotency_key(event: &NotifyEvent) -> String {
  if let Some(id) = event
    .notify_id
    .as_deref()
    .map(str::trim)
    .filter(|id| !id.is_empty())
  {
    return format!("{}:{id}", event.channel);
  }
  let trade_no = event.trade_no.as_deref().unwrap_or_default();
  format!(
    "{}:{}:{}:{}:{:?}",
    event.channel, event.event_type, event.out_trade_no, trade_no, event.state
  )
}

/// Store used by [`NotifyRouter`](crate::NotifyRouter) to suppress duplicate
/// notifications.
///
/// [`claim`](Self::claim) must atomically mark `key` as processed and return
/// `true` only for the first caller; [`release`](Self::release) removes a claim
/// and is called when the business handler fails so the provider's retry can
/// be processed again.
#[async_trait]
pub trait IdempotencyStore: Send + Sync {
  /// Try to claim `key` for `ttl`.
  ///
  /// Returns `true` when the key was not claimed yet (first delivery) and
  /// `false` when it is a duplicate.
  async fn claim(&self, key: &str, ttl: Duration) -> Result<bool>;

  /// Release a previously claimed key (e.g. after a handler failure).
  async fn release(&self, key: &str) -> Result<()>;
}

/// In-memory [`IdempotencyStore`] with per-entry expiry.
///
/// Suitable for a single-process service; use a shared store (Redis, database,
/// ...) when running multiple instances behind a load balancer.
pub struct MemoryIdempotencyStore {
  entries: Mutex<HashMap<String, Instant>>,
  max_entries: usize,
}

impl Default for MemoryIdempotencyStore {
  fn default() -> Self {
    Self::new()
  }
}

impl std::fmt::Debug for MemoryIdempotencyStore {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let len = self.len();
    f.debug_struct("MemoryIdempotencyStore")
      .field("len", &len)
      .field("max_entries", &self.max_entries)
      .finish_non_exhaustive()
  }
}

impl MemoryIdempotencyStore {
  /// Create an empty store.
  pub fn new() -> Self {
    Self {
      entries: Mutex::new(HashMap::new()),
      max_entries: 4096,
    }
  }

  /// Bound the number of tracked keys; expired entries are purged when the
  /// store reaches this size.
  #[must_use]
  pub fn max_entries(mut self, max_entries: usize) -> Self {
    self.max_entries = max_entries.max(1);
    self
  }

  /// Number of tracked keys (including expired entries not yet purged).
  pub fn len(&self) -> usize {
    self.lock().len()
  }

  /// Returns true when no keys are tracked.
  pub fn is_empty(&self) -> bool {
    self.len() == 0
  }

  /// Remove all keys.
  pub fn clear(&self) {
    self.lock().clear();
  }

  fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Instant>> {
    self
      .entries
      .lock()
      .unwrap_or_else(std::sync::PoisonError::into_inner)
  }
}

#[async_trait]
impl IdempotencyStore for MemoryIdempotencyStore {
  async fn claim(&self, key: &str, ttl: Duration) -> Result<bool> {
    let now = Instant::now();
    let mut entries = self.lock();
    if entries.len() >= self.max_entries {
      entries.retain(|_, expires_at| *expires_at > now);
    }
    if let Some(expires_at) = entries.get(key)
      && *expires_at > now
    {
      return Ok(false);
    }
    entries.insert(key.to_string(), now + ttl);
    Ok(true)
  }

  async fn release(&self, key: &str) -> Result<()> {
    self.lock().remove(key);
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[tokio::test]
  async fn memory_store_claim_release_and_expiry() {
    let store = MemoryIdempotencyStore::new();
    assert!(store.is_empty());

    assert!(store.claim("k1", Duration::from_secs(60)).await.unwrap());
    assert!(!store.claim("k1", Duration::from_secs(60)).await.unwrap());
    assert_eq!(store.len(), 1);

    store.release("k1").await.unwrap();
    assert!(store.is_empty());
    assert!(store.claim("k1", Duration::from_secs(60)).await.unwrap());

    // Expired entries can be claimed again.
    assert!(store.claim("short", Duration::from_millis(1)).await.unwrap());
    tokio::time::sleep(Duration::from_millis(10)).await;
    assert!(store.claim("short", Duration::from_secs(60)).await.unwrap());

    store.clear();
    assert!(store.is_empty());
  }

  #[tokio::test]
  async fn memory_store_purges_expired_entries_when_full() {
    let store = MemoryIdempotencyStore::new().max_entries(2);
    assert!(store.claim("a", Duration::from_millis(1)).await.unwrap());
    assert!(store.claim("b", Duration::from_millis(1)).await.unwrap());
    tokio::time::sleep(Duration::from_millis(10)).await;
    // The map is full, so expired entries are purged before inserting.
    assert!(store.claim("c", Duration::from_secs(60)).await.unwrap());
    assert_eq!(store.len(), 1);
  }

  #[test]
  fn idempotency_key_prefers_notify_id() {
    let event = NotifyEvent {
      channel: "alipay".into(),
      event_type: "TRADE_SUCCESS".into(),
      out_trade_no: "ORDER_1".into(),
      trade_no: Some("20240101".into()),
      state: rspay_core::TradeState::Paid,
      total_amount: None,
      notify_id: Some("NOTIFY_1".into()),
      raw: serde_json::Value::Null,
    };
    assert_eq!(idempotency_key(&event), "alipay:NOTIFY_1");

    let event = NotifyEvent {
      notify_id: None,
      ..event
    };
    assert_eq!(
      idempotency_key(&event),
      "alipay:TRADE_SUCCESS:ORDER_1:20240101:Paid"
    );
  }
}
