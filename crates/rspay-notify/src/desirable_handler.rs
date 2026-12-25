//! desirable integration for [`crate::NotifyRouter`].
//!
//! ```no_run
//! use std::sync::Arc;
//!
//! use desirable::Router;
//! use rspay_core::{NotifyEvent, PaymentChannel};
//! use rspay_notify::NotifyRouter;
//! use rspay_notify::desirable_handler::{notify_handler, notify_router};
//!
//! # fn demo(channel: Arc<dyn PaymentChannel>) -> Router {
//! let mut router = NotifyRouter::new();
//! router.register("alipay", channel, |_event: NotifyEvent| async { Ok(()) });
//! let router = Arc::new(router);
//!
//! let mut app = Router::new();
//! app.merge(notify_router("/notify", router.clone()));
//! app.post("/alipay/notify", notify_handler("alipay", router));
//! app
//! # }
//! ```

use std::sync::Arc;

use async_trait::async_trait;
use desirable::http::{HeaderMap, StatusCode};
use desirable::{Bytes, Endpoint, Request, Response, Result, Router};
use rspay_core::NotifyRequest;

use crate::NotifyRouter;

/// Convert desirable headers and a body into a [`NotifyRequest`].
pub fn notify_request_from_parts(headers: &HeaderMap, body: Bytes) -> NotifyRequest {
  let mut map = std::collections::HashMap::with_capacity(headers.len());
  for (name, value) in headers {
    if let Ok(value) = value.to_str() {
      map.insert(name.as_str().to_ascii_lowercase(), value.to_string());
    }
  }
  NotifyRequest::new(map, body)
}

/// Build a desirable [`Response`] from a channel acknowledgement.
pub fn ack_into_response(ack: rspay_core::NotifyAck) -> Result<Response> {
  let status = StatusCode::from_u16(ack.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
  Response::builder()
    .status(status)
    .header_str("content-type", &ack.content_type)
    .body(ack.body)
}

/// A desirable endpoint that dispatches a fixed channel name.
#[derive(Clone)]
pub struct NotifyHandler {
  channel: &'static str,
  router: Arc<NotifyRouter>,
}

impl NotifyHandler {
  /// Create a handler for a fixed channel name.
  pub fn new(channel: &'static str, router: Arc<NotifyRouter>) -> Self {
    Self { channel, router }
  }
}

#[async_trait]
impl Endpoint for NotifyHandler {
  async fn call(&self, mut req: Request) -> Result<Response> {
    let headers = req.hyper().headers().clone();
    let body = req.bytes().await?;
    let request = notify_request_from_parts(&headers, body);
    let ack = self.router.handle(self.channel, &request).await;
    ack_into_response(ack)
  }
}

/// Build a desirable endpoint that dispatches a fixed channel name.
pub fn notify_handler(channel: &'static str, router: Arc<NotifyRouter>) -> NotifyHandler {
  NotifyHandler::new(channel, router)
}

/// Build a desirable router with a `POST {prefix}/:channel` route that
/// dispatches by the channel path segment.
pub fn notify_router(prefix: &str, router: Arc<NotifyRouter>) -> Router {
  let prefix = prefix.trim_end_matches('/');
  let path = format!("{prefix}/:channel");
  let mut app = Router::new().with_state(router);
  app.post(&path, dynamic_notify_handler);
  app
}

async fn dynamic_notify_handler(mut req: Request) -> Result<Response> {
  let channel = req.param_str("channel")?;
  let router = req.require_state::<Arc<NotifyRouter>>()?;
  let headers = req.hyper().headers().clone();
  let body = req.bytes().await?;
  let request = notify_request_from_parts(&headers, body);
  let ack = router.handle(&channel, &request).await;
  ack_into_response(ack)
}

/// A desirable endpoint that dispatches any registered channel through
/// [`NotifyRouter::handle_any`] (for providers sharing a single callback URL).
#[derive(Clone)]
pub struct NotifyAnyHandler {
  router: Arc<NotifyRouter>,
}

impl NotifyAnyHandler {
  /// Create a handler for a single catch-all callback URL.
  pub fn new(router: Arc<NotifyRouter>) -> Self {
    Self { router }
  }
}

#[async_trait]
impl Endpoint for NotifyAnyHandler {
  async fn call(&self, mut req: Request) -> Result<Response> {
    let headers = req.hyper().headers().clone();
    let body = req.bytes().await?;
    let request = notify_request_from_parts(&headers, body);
    let (_, ack) = self.router.handle_any(&request).await;
    ack_into_response(ack)
  }
}

/// Build a desirable endpoint that tries every registered channel
/// ([`NotifyRouter::handle_any`]).
pub fn notify_any_handler(router: Arc<NotifyRouter>) -> NotifyAnyHandler {
  NotifyAnyHandler::new(router)
}

/// Build a desirable router with a single `POST {prefix}` route that
/// dispatches any registered channel via [`NotifyRouter::handle_any`].
///
/// Unlike [`notify_router`] (which expects `{prefix}/:channel`), this is for
/// providers that share one callback URL across channels.
pub fn notify_any_router(prefix: &str, router: Arc<NotifyRouter>) -> Router {
  let prefix = prefix.trim_end_matches('/');
  let path = if prefix.is_empty() { "/" } else { prefix };
  let mut app = Router::new().with_state(router);
  app.post(path, any_notify_handler);
  app
}

async fn any_notify_handler(mut req: Request) -> Result<Response> {
  let router = req.require_state::<Arc<NotifyRouter>>()?;
  let headers = req.hyper().headers().clone();
  let body = req.bytes().await?;
  let request = notify_request_from_parts(&headers, body);
  let (_, ack) = router.handle_any(&request).await;
  ack_into_response(ack)
}

/// Dispatch a notification and return the handler result directly (without
/// converting errors to an acknowledgement).
pub async fn dispatch(
  router: &NotifyRouter,
  channel: &str,
  headers: &HeaderMap,
  body: Bytes,
) -> rspay_core::Result<rspay_core::NotifyAck> {
  let request = notify_request_from_parts(headers, body);
  router.dispatch(channel, &request).await
}
