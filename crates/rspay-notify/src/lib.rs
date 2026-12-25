//! # rspay-notify
//!
//! Framework-agnostic dispatch for asynchronous payment notifications.
//!
//! A [`NotifyRouter`] maps a channel name (or URL path segment) to any type
//! implementing [`PaymentChannel`], verifies the incoming notification through
//! [`PaymentChannel::verify_notify_async`] and produces the channel-specific
//! HTTP acknowledgement via [`PaymentChannel::notify_ack`] /
//! [`PaymentChannel::notify_failure_ack`].
//!
//! Business logic is supplied as an async handler; the router takes care of
//! verification, error handling and the acknowledgement body so a desirable
//! (or any other) HTTP endpoint stays a few lines long. Use
//! [`NotifyRouter::register_typed`] when the handler also needs the original
//! [`NotifyRequest`] to decrypt or parse a channel-specific payload,
//! [`NotifyRouter::with_idempotency`] to skip duplicate deliveries with an
//! [`IdempotencyStore`], and [`NotifyRouter::with_retry`] to retry transient
//! handler failures with exponential backoff. For providers that share a
//! single callback URL, [`NotifyRouter::handle_any`] tries every registered
//! channel (exposed over HTTP by `desirable_handler::notify_any_router` /
//! `notify_any_handler`).
//!
//! ## Example
//!
//! ```no_run
//! use std::sync::Arc;
//!
//! use rspay_core::{NotifyAck, NotifyEvent, NotifyRequest, PaymentChannel};
//! use rspay_notify::NotifyRouter;
//!
//! # async fn demo(channel: Arc<dyn PaymentChannel>, request: NotifyRequest) -> rspay_core::Result<NotifyAck> {
//! let mut router = NotifyRouter::new();
//! router.register("alipay", channel, |event: NotifyEvent| async move {
//!   println!("paid: {} {}", event.channel, event.out_trade_no);
//!   Ok(())
//! });
//! router.dispatch("alipay", &request).await
//! # }
//! ```

#![doc(html_root_url = "https://docs.rs/rspay-notify/0.2.0")]

use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use rspay_core::{Error, NotifyAck, NotifyEvent, NotifyRequest, PaymentChannel, Result};

pub mod desirable_handler;
/// Idempotency helpers for duplicate notification suppression.
pub mod idempotency;
/// Retry policy for notification handlers.
pub mod retry;

pub use idempotency::{DEFAULT_IDEMPOTENCY_TTL, IdempotencyStore, MemoryIdempotencyStore, idempotency_key};
pub use retry::{DEFAULT_INITIAL_BACKOFF, DEFAULT_MAX_ATTEMPTS, DEFAULT_MAX_BACKOFF, RetryPolicy};

pub use rspay_core::NotifyAck as Ack;

/// Result type returned by notification handlers.
pub type HandlerFuture<'a> = std::pin::Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>>;

/// A registered notification handler.
type Handler = Arc<dyn Fn(NotifyEvent) -> HandlerFuture<'static> + Send + Sync>;

/// A handler that also receives the original request for channel-specific
/// typed parsing (e.g. `WechatClient::parse_notify` + `decrypt_notify_pay`).
type TypedHandler = Arc<dyn Fn(NotifyRequest, NotifyEvent) -> HandlerFuture<'static> + Send + Sync>;

/// Route table for asynchronous payment notifications.
///
/// Each channel is registered under a name (e.g. `"alipay"`, `"wechat"`) with
/// its [`PaymentChannel`] implementation and a handler that is invoked after
/// the notification has been verified.
#[derive(Clone, Default)]
pub struct NotifyRouter {
  channels: Arc<HashMap<String, RegisteredChannel>>,
  idempotency: Option<Arc<dyn IdempotencyStore>>,
  idempotency_ttl: Option<Duration>,
  retry: Option<RetryPolicy>,
}

struct RegisteredChannel {
  channel: Arc<dyn PaymentChannel>,
  handler: Option<Handler>,
  typed_handler: Option<TypedHandler>,
}

impl Clone for RegisteredChannel {
  fn clone(&self) -> Self {
    Self {
      channel: Arc::clone(&self.channel),
      handler: self.handler.clone(),
      typed_handler: self.typed_handler.clone(),
    }
  }
}

impl std::fmt::Debug for NotifyRouter {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let names: Vec<&str> = self.channels.keys().map(String::as_str).collect();
    f.debug_struct("NotifyRouter")
      .field("channels", &names)
      .field("idempotency", &self.idempotency.is_some())
      .field("idempotency_ttl", &self.effective_idempotency_ttl())
      .field("retry", &self.retry)
      .finish()
  }
}

impl NotifyRouter {
  /// Create an empty router.
  pub fn new() -> Self {
    Self::default()
  }

  /// Register a channel without a handler (verification only).
  pub fn register_channel(&mut self, name: impl Into<String>, channel: Arc<dyn PaymentChannel>) -> &mut Self {
    self.channels_mut().insert(
      name.into(),
      RegisteredChannel {
        channel,
        handler: None,
        typed_handler: None,
      },
    );
    self
  }

  /// Register a channel together with an async handler that receives the
  /// verified [`NotifyEvent`].
  ///
  /// The handler runs after signature verification; its `Err` result causes
  /// the failure acknowledgement to be returned so the provider retries.
  pub fn register<F, Fut>(
    &mut self,
    name: impl Into<String>,
    channel: Arc<dyn PaymentChannel>,
    handler: F,
  ) -> &mut Self
  where
    F: Fn(NotifyEvent) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<()>> + Send + 'static,
  {
    let handler: Handler = Arc::new(move |event| Box::pin(handler(event)));
    self.channels_mut().insert(
      name.into(),
      RegisteredChannel {
        channel,
        handler: Some(handler),
        typed_handler: None,
      },
    );
    self
  }

  /// Register a channel with a handler that receives both the verified
  /// [`NotifyEvent`] and the original [`NotifyRequest`].
  ///
  /// Use this when business logic needs channel-specific typed payloads, e.g.
  /// `WechatClient::parse_notify` + `decrypt_notify_pay`,
  /// `DouyinClient::parse_notify` + `decrypt_notify_pay`,
  /// `AlipayClient::parse_notify` or `CmbpayClient::parse_notify_data`.
  /// The router still performs signature verification before invoking the
  /// handler; a typed handler takes precedence over a plain handler registered
  /// for the same channel.
  pub fn register_typed<F, Fut>(
    &mut self,
    name: impl Into<String>,
    channel: Arc<dyn PaymentChannel>,
    handler: F,
  ) -> &mut Self
  where
    F: Fn(NotifyRequest, NotifyEvent) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<()>> + Send + 'static,
  {
    let typed_handler: TypedHandler = Arc::new(move |request, event| Box::pin(handler(request, event)));
    self.channels_mut().insert(
      name.into(),
      RegisteredChannel {
        channel,
        handler: None,
        typed_handler: Some(typed_handler),
      },
    );
    self
  }

  /// Builder-style variant of [`Self::register_typed`].
  #[must_use]
  pub fn with_typed_channel<F, Fut>(
    mut self,
    name: impl Into<String>,
    channel: Arc<dyn PaymentChannel>,
    handler: F,
  ) -> Self
  where
    F: Fn(NotifyRequest, NotifyEvent) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<()>> + Send + 'static,
  {
    self.register_typed(name, channel, handler);
    self
  }

  /// Builder-style variant of [`Self::register`].
  #[must_use]
  pub fn with_channel<F, Fut>(
    mut self,
    name: impl Into<String>,
    channel: Arc<dyn PaymentChannel>,
    handler: F,
  ) -> Self
  where
    F: Fn(NotifyEvent) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<()>> + Send + 'static,
  {
    self.register(name, channel, handler);
    self
  }

  /// Enable duplicate notification suppression with `store`.
  ///
  /// After a notification has been verified, the router claims its
  /// [`idempotency_key`] in `store`. Duplicate deliveries skip the handler and
  /// still receive the channel's success acknowledgement; a handler failure
  /// releases the claim so the provider's retry is processed again.
  #[must_use]
  pub fn with_idempotency(mut self, store: Arc<dyn IdempotencyStore>) -> Self {
    self.idempotency = Some(store);
    self
  }

  /// Set the idempotency store on an existing router.
  pub fn set_idempotency(&mut self, store: Arc<dyn IdempotencyStore>) -> &mut Self {
    self.idempotency = Some(store);
    self
  }

  /// Override how long a processed notification key is remembered
  /// (defaults to [`DEFAULT_IDEMPOTENCY_TTL`], 24 hours).
  #[must_use]
  pub fn idempotency_ttl(mut self, ttl: Duration) -> Self {
    self.idempotency_ttl = Some(ttl);
    self
  }

  /// Disable duplicate notification suppression.
  pub fn clear_idempotency(&mut self) -> &mut Self {
    self.idempotency = None;
    self
  }

  /// Returns true when an idempotency store is configured.
  pub fn has_idempotency(&self) -> bool {
    self.idempotency.is_some()
  }

  fn effective_idempotency_ttl(&self) -> Duration {
    self.idempotency_ttl.unwrap_or(DEFAULT_IDEMPOTENCY_TTL)
  }

  /// Enable retrying transient handler failures with `policy`.
  ///
  /// Verification errors are never retried; only handler failures selected by
  /// [`RetryPolicy::should_retry`] are retried with the policy's exponential
  /// backoff. When all attempts fail, the last error is returned (and mapped
  /// to the channel's failure acknowledgement by
  /// [`Self::handle`]).
  #[must_use]
  pub fn with_retry(mut self, policy: RetryPolicy) -> Self {
    self.retry = Some(policy);
    self
  }

  /// Set the retry policy on an existing router.
  pub fn set_retry(&mut self, policy: RetryPolicy) -> &mut Self {
    self.retry = Some(policy);
    self
  }

  /// Disable handler retries.
  pub fn clear_retry(&mut self) -> &mut Self {
    self.retry = None;
    self
  }

  /// Returns true when a retry policy is configured.
  pub fn has_retry(&self) -> bool {
    self.retry.is_some()
  }

  /// Remove a channel by name.
  pub fn remove(&mut self, name: &str) -> Option<()> {
    self.channels_mut().remove(name).map(|_| ())
  }

  /// Registered channel names.
  pub fn channel_names(&self) -> Vec<&str> {
    self.channels.keys().map(String::as_str).collect()
  }

  /// Returns true when a channel is registered.
  pub fn contains(&self, name: &str) -> bool {
    self.channels.contains_key(name)
  }

  /// Look up the registered channel by name.
  pub fn channel(&self, name: &str) -> Option<Arc<dyn PaymentChannel>> {
    self.channels.get(name).map(|entry| Arc::clone(&entry.channel))
  }

  /// Verify a notification for `name` and run the registered handler.
  ///
  /// Returns the channel's success acknowledgement on success, or its failure
  /// acknowledgement when verification or the handler fails.
  pub async fn dispatch(&self, name: &str, request: &NotifyRequest) -> Result<NotifyAck> {
    let entry = self
      .channels
      .get(name)
      .ok_or_else(|| Error::invalid_param(format!("no notification channel registered for {name:?}")))?;
    self.dispatch_entry(entry, request).await
  }

  /// Verify a notification and run the handler, always returning an HTTP
  /// acknowledgement (never an `Err`).
  ///
  /// This is the convenience entry point for HTTP handlers: verification and
  /// handler errors are logged and converted to
  /// [`PaymentChannel::notify_failure_ack`].
  pub async fn handle(&self, name: &str, request: &NotifyRequest) -> NotifyAck {
    match self.dispatch(name, request).await {
      Ok(ack) => ack,
      Err(err) => {
        tracing::warn!("notification handler for {name:?} failed: {err}");
        match self.channels.get(name) {
          Some(entry) => entry.channel.notify_failure_ack(&err.to_string()),
          None => NotifyAck::text(404, "unknown channel"),
        }
      }
    }
  }

  /// Try every registered channel in turn until one verifies the request.
  ///
  /// Useful when a provider does not give a distinct URL per channel. Returns
  /// `(channel_name, ack)`. Once a channel verifies the request its handler
  /// runs; a handler failure returns that channel's failure acknowledgement
  /// instead of falling through to the remaining channels. When no channel
  /// accepts the notification the failure acknowledgement of the last
  /// attempted channel is returned with `None`.
  pub async fn handle_any(&self, request: &NotifyRequest) -> (Option<String>, NotifyAck) {
    let mut names: Vec<&String> = self.channels.keys().collect();
    names.sort();
    let mut last_ack = NotifyAck::text(400, "failure");
    for name in names {
      let entry = &self.channels[name];
      match entry.channel.verify_notify_async(request).await {
        Ok(event) => {
          return match self.process_event(entry, request, event).await {
            Ok(ack) => (Some(name.clone()), ack),
            Err(err) => {
              tracing::warn!("notification handler for {name:?} failed: {err}");
              (
                Some(name.clone()),
                entry.channel.notify_failure_ack(&err.to_string()),
              )
            }
          };
        }
        Err(err) => {
          tracing::debug!("notification channel {name:?} rejected request: {err}");
          last_ack = entry.channel.notify_failure_ack(&err.to_string());
        }
      }
    }
    (None, last_ack)
  }

  async fn dispatch_entry(&self, entry: &RegisteredChannel, request: &NotifyRequest) -> Result<NotifyAck> {
    let event = entry.channel.verify_notify_async(request).await?;
    self.process_event(entry, request, event).await
  }

  /// Apply idempotency and retry to an already verified event and run the handler.
  async fn process_event(
    &self,
    entry: &RegisteredChannel,
    request: &NotifyRequest,
    event: NotifyEvent,
  ) -> Result<NotifyAck> {
    let key = if let Some(store) = &self.idempotency {
      let key = idempotency_key(&event);
      let first_delivery = store.claim(&key, self.effective_idempotency_ttl()).await?;
      if !first_delivery {
        tracing::debug!("duplicate notification {} for channel {}", key, event.channel);
        return Ok(entry.channel.notify_ack());
      }
      Some((Arc::clone(store), key))
    } else {
      None
    };
    match self.run_handler(entry, request, event).await {
      Ok(()) => Ok(entry.channel.notify_ack()),
      Err(err) => {
        if let Some((store, key)) = key {
          let _ = store.release(&key).await;
        }
        Err(err)
      }
    }
  }

  async fn run_handler(
    &self,
    entry: &RegisteredChannel,
    request: &NotifyRequest,
    event: NotifyEvent,
  ) -> Result<()> {
    let Some(policy) = &self.retry else {
      return invoke_handler(entry, request, event).await;
    };
    let mut attempt = 1u32;
    loop {
      let attempt_event = event.clone();
      match invoke_handler(entry, request, attempt_event).await {
        Ok(()) => return Ok(()),
        Err(err) if policy.should_retry(attempt, &err) => {
          let backoff = policy.backoff(attempt);
          tracing::warn!(
            "notification handler for channel {} failed on attempt {}/{}: {err}; retrying in {:?}",
            event.channel,
            attempt,
            policy.max_attempts(),
            backoff
          );
          tokio::time::sleep(backoff).await;
          attempt += 1;
        }
        Err(err) => return Err(err),
      }
    }
  }

  fn channels_mut(&mut self) -> &mut HashMap<String, RegisteredChannel> {
    // Copy-on-write so clones of the router do not observe mutations.
    Arc::make_mut(&mut self.channels)
  }
}

/// Invoke the registered handler for a channel (typed handler takes precedence).
async fn invoke_handler(
  entry: &RegisteredChannel,
  request: &NotifyRequest,
  event: NotifyEvent,
) -> Result<()> {
  if let Some(handler) = &entry.typed_handler {
    handler(request.clone(), event).await
  } else if let Some(handler) = &entry.handler {
    handler(event).await
  } else {
    Ok(())
  }
}

/// Parse a channel name from a request path.
///
/// Accepts paths like `/notify/alipay`, `/pay/wechat/notify` or `/alipay`;
/// returns the last non-empty path segment (lower-cased).
pub fn channel_from_path(path: &str) -> Option<String> {
  let trimmed = path.trim_end_matches('/');
  let segment = trimmed.rsplit('/').next()?;
  if segment.is_empty() || segment == "notify" || segment == "callback" {
    // Fall back to the previous segment for `/notify/alipay/notify`-style paths.
    let mut parts = trimmed.rsplit('/');
    parts.next();
    let previous = parts.next()?;
    if previous.is_empty() {
      return None;
    }
    return Some(previous.to_ascii_lowercase());
  }
  Some(segment.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn channel_from_path_extracts_last_segment() {
    assert_eq!(channel_from_path("/notify/alipay").as_deref(), Some("alipay"));
    assert_eq!(channel_from_path("/pay/wechat/notify").as_deref(), Some("wechat"));
    assert_eq!(channel_from_path("/alipay/").as_deref(), Some("alipay"));
    assert_eq!(channel_from_path("/").as_deref(), None);
  }
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
