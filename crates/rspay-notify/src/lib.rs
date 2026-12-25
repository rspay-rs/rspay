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
//! [`NotifyRequest`] to decrypt or parse a channel-specific payload.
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

use rspay_core::{Error, NotifyAck, NotifyEvent, NotifyRequest, PaymentChannel, Result};

pub mod desirable_handler;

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
    f.debug_struct("NotifyRouter").field("channels", &names).finish()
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
  /// `(channel_name, ack)`; when no channel accepts the notification the
  /// failure acknowledgement of the last attempted channel is returned with
  /// `None`.
  pub async fn handle_any(&self, request: &NotifyRequest) -> (Option<String>, NotifyAck) {
    let mut names: Vec<&String> = self.channels.keys().collect();
    names.sort();
    let mut last_ack = NotifyAck::text(400, "failure");
    for name in names {
      let entry = &self.channels[name];
      match self.dispatch_entry(entry, request).await {
        Ok(ack) => return (Some(name.clone()), ack),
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
    if let Some(handler) = &entry.typed_handler {
      handler(request.clone(), event).await?;
    } else if let Some(handler) = &entry.handler {
      handler(event).await?;
    }
    Ok(entry.channel.notify_ack())
  }

  fn channels_mut(&mut self) -> &mut HashMap<String, RegisteredChannel> {
    // Copy-on-write so clones of the router do not observe mutations.
    Arc::make_mut(&mut self.channels)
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
