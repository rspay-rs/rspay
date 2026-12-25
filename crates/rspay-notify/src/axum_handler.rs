//! Axum integration for [`crate::NotifyRouter`].
//!
//! ```no_run
//! use std::sync::Arc;
//!
//! use axum::Router;
//! use axum::routing::post;
//! use rspay_core::{NotifyEvent, PaymentChannel};
//! use rspay_notify::NotifyRouter;
//! use rspay_notify::axum_handler::{notify_handler, notify_router};
//!
//! # fn demo(channel: Arc<dyn PaymentChannel>) -> Router {
//! let mut router = NotifyRouter::new();
//! router.register("alipay", channel, |_event: NotifyEvent| async { Ok(()) });
//! let router = Arc::new(router);
//!
//! Router::new()
//!   .route("/notify/alipay", post(notify_handler("alipay", router.clone())))
//!   .merge(notify_router("/notify", router))
//! # }
//! ```

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use rspay_core::{NotifyRequest, Result};

use crate::NotifyRouter;

/// Convert Axum headers and a body into a [`NotifyRequest`].
pub fn notify_request_from_parts(headers: &HeaderMap, body: Bytes) -> NotifyRequest {
  let mut map = std::collections::HashMap::with_capacity(headers.len());
  for (name, value) in headers {
    if let Ok(value) = value.to_str() {
      map.insert(name.as_str().to_ascii_lowercase(), value.to_string());
    }
  }
  NotifyRequest::new(map, body.to_vec())
}

/// Build a [`Response`] from a channel acknowledgement.
pub fn ack_into_response(ack: rspay_core::NotifyAck) -> Response {
  let status = StatusCode::from_u16(ack.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
  (
    status,
    [(axum::http::header::CONTENT_TYPE, ack.content_type)],
    ack.body,
  )
    .into_response()
}

/// Build an Axum handler that dispatches a fixed channel name.
pub fn notify_handler(
  channel: &'static str,
  router: Arc<NotifyRouter>,
) -> impl Fn(HeaderMap, Bytes) -> Pin<Box<dyn Future<Output = Response> + Send>> + Clone + Send + 'static {
  move |headers: HeaderMap, body: Bytes| {
    let router = Arc::clone(&router);
    Box::pin(async move {
      let request = notify_request_from_parts(&headers, body);
      let ack = router.handle(channel, &request).await;
      ack_into_response(ack)
    })
  }
}

/// Build a router with a `POST {prefix}/:channel` route that dispatches by the
/// channel path segment.
pub fn notify_router(prefix: &str, router: Arc<NotifyRouter>) -> Router {
  let prefix = prefix.trim_end_matches('/').to_string();
  let path = format!("{prefix}/{{channel}}");
  Router::new()
    .route(&path, post(dynamic_notify_handler))
    .with_state(router)
}

async fn dynamic_notify_handler(
  State(router): State<Arc<NotifyRouter>>,
  Path(channel): Path<String>,
  headers: HeaderMap,
  body: Bytes,
) -> Response {
  let request = notify_request_from_parts(&headers, body);
  let ack = router.handle(&channel, &request).await;
  ack_into_response(ack)
}

/// Dispatch a notification and return the handler result directly (without
/// converting errors to an acknowledgement).
pub async fn dispatch(
  router: &NotifyRouter,
  channel: &str,
  headers: &HeaderMap,
  body: Bytes,
) -> Result<rspay_core::NotifyAck> {
  let request = notify_request_from_parts(headers, body);
  router.dispatch(channel, &request).await
}
