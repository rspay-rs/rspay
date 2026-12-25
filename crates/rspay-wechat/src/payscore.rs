//! WeChat Pay API v3 pay score (支付分) APIs.
//!
//! - Merchant pre-authorization: `POST /v3/payscore/permissions`,
//!   `GET /v3/payscore/permissions/authorization-code/{code}`,
//!   `POST /v3/payscore/permissions/authorization-code/{code}/terminate`,
//!   `GET /v3/payscore/permissions/openid/{openid}`,
//!   `POST /v3/payscore/permissions/openid/{openid}/terminate`
//! - Service order: `POST /v3/payscore/serviceorder`,
//!   `GET /v3/payscore/serviceorder`,
//!   `POST /v3/payscore/serviceorder/{out_order_no}/{cancel,modify,complete,pay,sync}`
//! - Direct complete: `POST /v3/payscore/serviceorder/direct-complete`

use rspay_core::{Error, Result};
use serde_json::{Value, json};

use crate::client::WechatClient;
use crate::models::{
  ScoreOrderCompleteRequest, ScoreOrderCreateRequest, ScoreOrderModifyRequest, ScoreOrderResponse,
  ScoreOrderSyncRequest, ScorePermissionQueryResponse, ScorePermissionRequest, ScorePermissionResponse,
};

impl WechatClient {
  // ------------------------------------------------------------------
  // Merchant pre-authorization (商户预授权)
  // ------------------------------------------------------------------

  /// `POST /v3/payscore/permissions` — create a merchant pre-authorization.
  pub async fn score_permission(&self, request: &ScorePermissionRequest) -> Result<ScorePermissionResponse> {
    if request.service_id.trim().is_empty() {
      return Err(Error::invalid_param("service_id must not be empty"));
    }
    let mut body = serde_json::to_value(request)?;
    if let Value::Object(map) = &mut body {
      map
        .entry("appid".to_string())
        .or_insert_with(|| json!(self.config.app_id));
    }
    let value = self.post("/v3/payscore/permissions", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/payscore/permissions/authorization-code/{code}` — query an
  /// authorization record by authorization code.
  pub async fn score_permission_query(
    &self,
    authorization_code: &str,
    service_id: &str,
  ) -> Result<ScorePermissionQueryResponse> {
    if authorization_code.trim().is_empty() || service_id.trim().is_empty() {
      return Err(Error::invalid_param(
        "authorization_code and service_id must not be empty",
      ));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("service_id", service_id);
    let value = self
      .get(&format!(
        "/v3/payscore/permissions/authorization-code/{authorization_code}?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/payscore/permissions/authorization-code/{code}/terminate` —
  /// terminate an authorization by authorization code.
  pub async fn score_permission_terminate(
    &self,
    authorization_code: &str,
    service_id: &str,
    reason: &str,
  ) -> Result<()> {
    if authorization_code.trim().is_empty() || service_id.trim().is_empty() {
      return Err(Error::invalid_param(
        "authorization_code and service_id must not be empty",
      ));
    }
    if reason.trim().is_empty() {
      return Err(Error::invalid_param("reason must not be empty"));
    }
    self
      .post_no_content(
        &format!("/v3/payscore/permissions/authorization-code/{authorization_code}/terminate"),
        json!({ "service_id": service_id, "reason": reason }),
      )
      .await
  }

  /// `GET /v3/payscore/permissions/openid/{openid}` — query an authorization
  /// record by user openid.
  pub async fn score_permission_openid_query(
    &self,
    openid: &str,
    appid: &str,
    service_id: &str,
  ) -> Result<ScorePermissionQueryResponse> {
    if openid.trim().is_empty() || appid.trim().is_empty() || service_id.trim().is_empty() {
      return Err(Error::invalid_param(
        "openid, appid and service_id must not be empty",
      ));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("appid", appid);
    serializer.append_pair("service_id", service_id);
    let value = self
      .get(&format!(
        "/v3/payscore/permissions/openid/{openid}?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/payscore/permissions/openid/{openid}/terminate` — terminate an
  /// authorization by user openid.
  pub async fn score_permission_openid_terminate(
    &self,
    openid: &str,
    appid: &str,
    service_id: &str,
    reason: &str,
  ) -> Result<()> {
    if openid.trim().is_empty() || appid.trim().is_empty() || service_id.trim().is_empty() {
      return Err(Error::invalid_param(
        "openid, appid and service_id must not be empty",
      ));
    }
    if reason.trim().is_empty() {
      return Err(Error::invalid_param("reason must not be empty"));
    }
    self
      .post_no_content(
        &format!("/v3/payscore/permissions/openid/{openid}/terminate"),
        json!({ "appid": appid, "service_id": service_id, "reason": reason }),
      )
      .await
  }

  // ------------------------------------------------------------------
  // Service orders (支付分订单)
  // ------------------------------------------------------------------

  /// `POST /v3/payscore/serviceorder` — create a pay-score service order.
  pub async fn score_order_create(&self, request: &ScoreOrderCreateRequest) -> Result<ScoreOrderResponse> {
    validate_create(request)?;
    let body = serde_json::to_value(request)?;
    let value = self.post("/v3/payscore/serviceorder", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/payscore/serviceorder/direct-complete` — create and complete a
  /// pay-score order in one call (免确认订单模式).
  pub async fn score_direct_complete(&self, request: &ScoreOrderCreateRequest) -> Result<ScoreOrderResponse> {
    validate_create(request)?;
    if request.total_amount.is_none_or(|amount| amount < 0) {
      return Err(Error::invalid_param(
        "total_amount is required and must be non-negative for direct-complete",
      ));
    }
    let body = serde_json::to_value(request)?;
    let value = self
      .post("/v3/payscore/serviceorder/direct-complete", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/payscore/serviceorder` — query a pay-score order by merchant
  /// order number.
  pub async fn score_order_query(
    &self,
    service_id: &str,
    out_order_no: &str,
    appid: Option<&str>,
  ) -> Result<ScoreOrderResponse> {
    if service_id.trim().is_empty() || out_order_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "service_id and out_order_no must not be empty",
      ));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("service_id", service_id);
    serializer.append_pair("out_order_no", out_order_no);
    if let Some(appid) = appid.filter(|value| !value.trim().is_empty()) {
      serializer.append_pair("appid", appid);
    }
    let value = self
      .get(&format!("/v3/payscore/serviceorder?{}", serializer.finish()))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/payscore/serviceorder?query_id=...` — query a pay-score order by
  /// WeChat query id.
  pub async fn score_order_query_by_query_id(
    &self,
    service_id: &str,
    query_id: &str,
    appid: Option<&str>,
  ) -> Result<ScoreOrderResponse> {
    if service_id.trim().is_empty() || query_id.trim().is_empty() {
      return Err(Error::invalid_param("service_id and query_id must not be empty"));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("service_id", service_id);
    serializer.append_pair("query_id", query_id);
    if let Some(appid) = appid.filter(|value| !value.trim().is_empty()) {
      serializer.append_pair("appid", appid);
    }
    let value = self
      .get(&format!("/v3/payscore/serviceorder?{}", serializer.finish()))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/payscore/serviceorder/{out_order_no}/cancel` — cancel a
  /// pay-score order.
  pub async fn score_order_cancel(
    &self,
    out_order_no: &str,
    service_id: &str,
    reason: &str,
  ) -> Result<ScoreOrderResponse> {
    if out_order_no.trim().is_empty() || service_id.trim().is_empty() {
      return Err(Error::invalid_param(
        "out_order_no and service_id must not be empty",
      ));
    }
    if reason.trim().is_empty() {
      return Err(Error::invalid_param("reason must not be empty"));
    }
    let value = self
      .post(
        &format!("/v3/payscore/serviceorder/{out_order_no}/cancel"),
        json!({ "service_id": service_id, "reason": reason }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/payscore/serviceorder/{out_order_no}/modify` — modify the amount
  /// of a pay-score order.
  pub async fn score_order_modify(
    &self,
    out_order_no: &str,
    request: &ScoreOrderModifyRequest,
  ) -> Result<ScoreOrderResponse> {
    if out_order_no.trim().is_empty() {
      return Err(Error::invalid_param("out_order_no must not be empty"));
    }
    if request.service_id.trim().is_empty() {
      return Err(Error::invalid_param("service_id must not be empty"));
    }
    if request.total_amount < 0 {
      return Err(Error::invalid_param("total_amount must be non-negative"));
    }
    let body = serde_json::to_value(request)?;
    let value = self
      .post(&format!("/v3/payscore/serviceorder/{out_order_no}/modify"), body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/payscore/serviceorder/{out_order_no}/complete` — complete a
  /// pay-score order.
  pub async fn score_order_complete(
    &self,
    out_order_no: &str,
    request: &ScoreOrderCompleteRequest,
  ) -> Result<ScoreOrderResponse> {
    if out_order_no.trim().is_empty() {
      return Err(Error::invalid_param("out_order_no must not be empty"));
    }
    if request.service_id.trim().is_empty() {
      return Err(Error::invalid_param("service_id must not be empty"));
    }
    if request.total_amount < 0 {
      return Err(Error::invalid_param("total_amount must be non-negative"));
    }
    let body = serde_json::to_value(request)?;
    let value = self
      .post(
        &format!("/v3/payscore/serviceorder/{out_order_no}/complete"),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/payscore/serviceorder/{out_order_no}/pay` — ask WeChat to
  /// collect payment for a completed order.
  pub async fn score_order_pay(&self, out_order_no: &str, service_id: &str) -> Result<ScoreOrderResponse> {
    if out_order_no.trim().is_empty() || service_id.trim().is_empty() {
      return Err(Error::invalid_param(
        "out_order_no and service_id must not be empty",
      ));
    }
    let value = self
      .post(
        &format!("/v3/payscore/serviceorder/{out_order_no}/pay"),
        json!({ "service_id": service_id }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/payscore/serviceorder/{out_order_no}/sync` — sync service order
  /// info.
  pub async fn score_order_sync(
    &self,
    out_order_no: &str,
    request: &ScoreOrderSyncRequest,
  ) -> Result<ScoreOrderResponse> {
    if out_order_no.trim().is_empty() {
      return Err(Error::invalid_param("out_order_no must not be empty"));
    }
    if request.service_id.trim().is_empty() {
      return Err(Error::invalid_param("service_id must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let value = self
      .post(&format!("/v3/payscore/serviceorder/{out_order_no}/sync"), body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }
}

fn validate_create(request: &ScoreOrderCreateRequest) -> Result<()> {
  if request.service_id.trim().is_empty() {
    return Err(Error::invalid_param("service_id must not be empty"));
  }
  if request.out_order_no.trim().is_empty() {
    return Err(Error::invalid_param("out_order_no must not be empty"));
  }
  if request.service_introduction.trim().is_empty() {
    return Err(Error::invalid_param("service_introduction must not be empty"));
  }
  if request.post_payments.is_empty() && request.total_amount.is_none() {
    return Err(Error::invalid_param(
      "post_payments must not be empty when total_amount is not provided",
    ));
  }
  Ok(())
}
