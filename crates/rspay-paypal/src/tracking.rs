//! PayPal Orders v2 shipment tracking APIs.
//!
//! - `POST /v2/checkout/orders/{id}/track` — add tracking information
//! - `PATCH /v2/checkout/orders/{id}/trackers/{tracker_id}` — update or cancel
//!   a tracker

use rspay_core::{Error, Result};
use serde_json::to_value;

use crate::client::PaypalClient;
use crate::models::{OrderDetail, Patch, TrackingRequest};

impl PaypalClient {
  /// `POST /v2/checkout/orders/{id}/track` — add shipment tracking
  /// information to an order.
  pub async fn add_tracking_number(&self, order_id: &str, request: &TrackingRequest) -> Result<OrderDetail> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    if request.tracking_number.trim().is_empty() {
      return Err(Error::invalid_param("tracking_number must not be empty"));
    }
    if request.carrier.trim().is_empty() {
      return Err(Error::invalid_param("carrier must not be empty"));
    }
    if request.capture_id.trim().is_empty() {
      return Err(Error::invalid_param("capture_id must not be empty"));
    }
    let body = to_value(request)?;
    let value = self
      .post_json(&format!("/v2/checkout/orders/{order_id}/track"), body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PATCH /v2/checkout/orders/{id}/trackers/{tracker_id}` — update or
  /// cancel a shipment tracker.
  ///
  /// Only `replace` / `add` operations are supported; `status` may only be
  /// replaced with `CANCELLED`.
  pub async fn update_tracker(&self, order_id: &str, tracker_id: &str, patches: &[Patch]) -> Result<()> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    if tracker_id.trim().is_empty() {
      return Err(Error::invalid_param("tracker_id must not be empty"));
    }
    self
      .patch_no_content(
        &format!("/v2/checkout/orders/{order_id}/trackers/{tracker_id}"),
        patches,
      )
      .await
  }
}
