//! WeChat Pay API v3 consumer complaint (消费者投诉) APIs.
//!
//! - Notification callback URL: create / query / update / delete
//!   (`/v3/merchant-service/complaint-notifications`)
//! - Complaint list / detail / negotiation history
//! - Reply, complete, update refund progress, immediate-service reply
//! - Feedback image upload / download

use rspay_core::{Error, Result};
use serde_json::{Value, json};

use crate::client::WechatClient;
use crate::models::{
  ComplaintCompleteRequest, ComplaintDetailResponse, ComplaintImmediateServiceRequest,
  ComplaintImmediateServiceResponse, ComplaintListResponse, ComplaintMediaUploadResponse,
  ComplaintNegotiationHistoryResponse, ComplaintNotifyUrlResponse, ComplaintResponseRequest,
  ComplaintUpdateRefundProgressRequest,
};

impl WechatClient {
  // ------------------------------------------------------------------
  // Notification callback URL
  // ------------------------------------------------------------------

  /// `POST /v3/merchant-service/complaint-notifications` — create the
  /// complaint notification callback URL.
  pub async fn complaint_notify_url_create(&self, url: &str) -> Result<ComplaintNotifyUrlResponse> {
    if url.trim().is_empty() {
      return Err(Error::invalid_param("url must not be empty"));
    }
    let value = self
      .post(
        "/v3/merchant-service/complaint-notifications",
        json!({ "url": url }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchant-service/complaint-notifications` — query the complaint
  /// notification callback URL.
  pub async fn complaint_notify_url_query(&self) -> Result<ComplaintNotifyUrlResponse> {
    let value = self.get("/v3/merchant-service/complaint-notifications").await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PUT /v3/merchant-service/complaint-notifications` — update the complaint
  /// notification callback URL.
  pub async fn complaint_notify_url_update(&self, url: &str) -> Result<ComplaintNotifyUrlResponse> {
    if url.trim().is_empty() {
      return Err(Error::invalid_param("url must not be empty"));
    }
    let value = self
      .put(
        "/v3/merchant-service/complaint-notifications",
        json!({ "url": url }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `DELETE /v3/merchant-service/complaint-notifications` — delete the
  /// complaint notification callback URL.
  pub async fn complaint_notify_url_delete(&self) -> Result<()> {
    self
      .delete_no_content("/v3/merchant-service/complaint-notifications")
      .await
  }

  // ------------------------------------------------------------------
  // Complaint images
  // ------------------------------------------------------------------

  /// `POST /v3/merchant-service/images/upload` — upload a feedback image
  /// (max 2 MB).
  ///
  /// `sha256` is the lowercase hex SHA-256 of the image bytes.
  pub async fn complaint_upload_image(
    &self,
    file_name: &str,
    sha256: &str,
    content_type: &str,
    image_bytes: &[u8],
  ) -> Result<ComplaintMediaUploadResponse> {
    if file_name.trim().is_empty() {
      return Err(Error::invalid_param("file_name must not be empty"));
    }
    if sha256.trim().is_empty() {
      return Err(Error::invalid_param("sha256 must not be empty"));
    }
    if image_bytes.is_empty() {
      return Err(Error::invalid_param("image_bytes must not be empty"));
    }
    let meta = json!({ "filename": file_name, "sha256": sha256 });
    let value = self
      .post_multipart(
        "/v3/merchant-service/images/upload",
        &meta,
        file_name,
        content_type,
        image_bytes,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchant-service/images/{media_id}` — download a feedback image.
  ///
  /// Returns the raw image bytes.
  pub async fn complaint_image(&self, media_id: &str) -> Result<Vec<u8>> {
    if media_id.trim().is_empty() {
      return Err(Error::invalid_param("media_id must not be empty"));
    }
    let response = self
      .get_raw(&format!("/v3/merchant-service/images/{media_id}"))
      .await?;
    let text = response.text();
    if !response.is_success() {
      let parsed: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({}));
      let code = parsed.get("code").and_then(Value::as_str).unwrap_or("unknown");
      let message = parsed.get("message").and_then(Value::as_str).unwrap_or("");
      return Err(Error::Channel(rspay_core::ChannelError::new(code, message)));
    }
    let content_type = response.header("content-type").unwrap_or_default().to_string();
    if content_type.starts_with("image/") {
      return Ok(response.body);
    }
    Err(Error::UnexpectedResponse(format!(
      "wechat complaint image response is not an image (content-type: {content_type})"
    )))
  }

  // ------------------------------------------------------------------
  // Complaints
  // ------------------------------------------------------------------

  /// `GET /v3/merchant-service/complaints-v2` — list complaints.
  ///
  /// Supported query parameters: `limit` (1-50), `offset`, `begin_date`,
  /// `end_date`, `complainted_mchid`.
  pub async fn complaint_list(&self, query: &[(&str, &str)]) -> Result<ComplaintListResponse> {
    let path = with_query("/v3/merchant-service/complaints-v2", query);
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchant-service/complaints-v2/{complaint_id}` — show complaint
  /// details.
  pub async fn complaint_detail(&self, complaint_id: &str) -> Result<ComplaintDetailResponse> {
    if complaint_id.trim().is_empty() {
      return Err(Error::invalid_param("complaint_id must not be empty"));
    }
    let value = self
      .get(&format!("/v3/merchant-service/complaints-v2/{complaint_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchant-service/complaints-v2/{complaint_id}/negotiation-historys`
  /// — query the negotiation history of a complaint.
  pub async fn complaint_negotiation_history(
    &self,
    complaint_id: &str,
    query: &[(&str, &str)],
  ) -> Result<ComplaintNegotiationHistoryResponse> {
    if complaint_id.trim().is_empty() {
      return Err(Error::invalid_param("complaint_id must not be empty"));
    }
    let path = with_query(
      &format!("/v3/merchant-service/complaints-v2/{complaint_id}/negotiation-historys"),
      query,
    );
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/merchant-service/complaints-v2/{complaint_id}/response` — reply
  /// to a complaint.
  pub async fn complaint_response(
    &self,
    complaint_id: &str,
    request: &ComplaintResponseRequest,
  ) -> Result<()> {
    if complaint_id.trim().is_empty() {
      return Err(Error::invalid_param("complaint_id must not be empty"));
    }
    if request.complained_mchid.trim().is_empty() {
      return Err(Error::invalid_param("complained_mchid must not be empty"));
    }
    if request.response_content.trim().is_empty() {
      return Err(Error::invalid_param("response_content must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self
      .post_no_content(
        &format!("/v3/merchant-service/complaints-v2/{complaint_id}/response"),
        body,
      )
      .await
  }

  /// `POST /v3/merchant-service/complaints-v2/{complaint_id}/complete` — mark
  /// a complaint as processed.
  pub async fn complaint_complete(
    &self,
    complaint_id: &str,
    request: &ComplaintCompleteRequest,
  ) -> Result<()> {
    if complaint_id.trim().is_empty() {
      return Err(Error::invalid_param("complaint_id must not be empty"));
    }
    if request.complained_mchid.trim().is_empty() {
      return Err(Error::invalid_param("complained_mchid must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self
      .post_no_content(
        &format!("/v3/merchant-service/complaints-v2/{complaint_id}/complete"),
        body,
      )
      .await
  }

  /// `POST /v3/merchant-service/complaints-v2/{complaint_id}/update-refund-progress`
  /// — update the refund approval result of a complaint.
  pub async fn complaint_update_refund_progress(
    &self,
    complaint_id: &str,
    request: &ComplaintUpdateRefundProgressRequest,
  ) -> Result<()> {
    if complaint_id.trim().is_empty() {
      return Err(Error::invalid_param("complaint_id must not be empty"));
    }
    match request.action.as_str() {
      "APPROVE" => {
        if request.refund_amount.is_none_or(|amount| amount <= 0) {
          return Err(Error::invalid_param(
            "refund_amount must be positive when action is APPROVE",
          ));
        }
      }
      "REJECT" => {
        if request
          .reject_reason
          .as_deref()
          .is_none_or(|s| s.trim().is_empty())
        {
          return Err(Error::invalid_param(
            "reject_reason must not be empty when action is REJECT",
          ));
        }
      }
      other => {
        return Err(Error::invalid_param(format!(
          "action must be APPROVE or REJECT, got {other}"
        )));
      }
    }
    let body = serde_json::to_value(request)?;
    self
      .post_no_content(
        &format!("/v3/merchant-service/complaints-v2/{complaint_id}/update-refund-progress"),
        body,
      )
      .await
  }

  /// `POST /v3/merchant-service/complaints-v2/{complaint_id}/response-immediate-service`
  /// — reply to a complaint that requires immediate service.
  pub async fn complaint_response_immediate_service(
    &self,
    complaint_id: &str,
    request: &ComplaintImmediateServiceRequest,
  ) -> Result<ComplaintImmediateServiceResponse> {
    if complaint_id.trim().is_empty() {
      return Err(Error::invalid_param("complaint_id must not be empty"));
    }
    if request.complained_mchid.trim().is_empty() {
      return Err(Error::invalid_param("complained_mchid must not be empty"));
    }
    if request.idempotent_id.trim().is_empty() {
      return Err(Error::invalid_param("idempotent_id must not be empty"));
    }
    if request.message_sender_identity.trim().is_empty() {
      return Err(Error::invalid_param("message_sender_identity must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let value = self
      .post(
        &format!("/v3/merchant-service/complaints-v2/{complaint_id}/response-immediate-service"),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }
}

/// Append URL-encoded query parameters to `path`.
fn with_query(path: &str, query: &[(&str, &str)]) -> String {
  if query.is_empty() {
    return path.to_string();
  }
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (key, value) in query {
    serializer.append_pair(key, value);
  }
  format!("{path}?{}", serializer.finish())
}
