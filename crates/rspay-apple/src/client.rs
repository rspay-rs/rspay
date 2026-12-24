//! Apple App Store Server API client.

use std::collections::BTreeMap;

use chrono::Utc;
use rspay_core::{Error, HttpClient, HttpRequest, Result};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::config::AppleConfig;
use crate::jwt::{AppleJwtClaims, generate_token};
use crate::models::{
  AppleError, ConsumptionRequest, LookUpOrderIdResponse, NotificationHistoryResponse, NotificationV2Payload,
  RefundHistoryResponse, RenewalInfo, SubscriptionStatusesResponse, TransactionHistoryResponse,
  TransactionInfo, TransactionInfoResponse, VerifyReceiptRequest, VerifyReceiptResponse,
};

/// Apple App Store Server API client.
#[derive(Clone)]
pub struct AppleClient {
  config: AppleConfig,
  http: HttpClient,
}

impl std::fmt::Debug for AppleClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("AppleClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl AppleClient {
  /// Create a client from configuration.
  pub fn new(config: AppleConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self { config, http })
  }

  /// Access the client configuration.
  pub fn config(&self) -> &AppleConfig {
    &self.config
  }

  /// Generate a fresh ES256 bearer token (valid for 5 minutes).
  pub fn bearer_token(&self) -> Result<String> {
    let now = Utc::now().timestamp();
    let claims = AppleJwtClaims {
      iss: self.config.issuer_id.clone(),
      bid: self.config.bundle_id.clone(),
      kid: self.config.key_id.clone(),
      iat: now,
      exp: now + 300,
      aud: "appstoreconnect-v1".to_string(),
    };
    generate_token(&self.config.signing_key, &claims)
  }

  async fn request(
    &self,
    method: reqwest::Method,
    path: &str,
    body: Option<Value>,
    expect_status: &[u16],
  ) -> Result<(u16, String)> {
    let token = self.bearer_token()?;
    let base_url = self
      .config
      .base_url
      .as_deref()
      .unwrap_or_else(|| self.config.environment.server_api_base_url());
    let url = format!("{base_url}{path}");
    let mut request = HttpRequest {
      method,
      url,
      headers: vec![
        ("Authorization".to_string(), format!("Bearer {token}")),
        ("Accept".to_string(), "application/json".to_string()),
        (
          "User-Agent".to_string(),
          format!("rspay/{}", env!("CARGO_PKG_VERSION")),
        ),
      ],
      body: None,
    };
    if let Some(body) = &body {
      request
        .headers
        .push(("Content-Type".to_string(), "application/json".to_string()));
      request.body = Some(serde_json::to_vec(body)?);
    }
    let response = self.http.send(request).await?;
    let text = response.text();
    if !response.is_success() && !expect_status.contains(&response.status) {
      return Err(Error::UnexpectedResponse(format!(
        "Apple API returned HTTP {}: {}",
        response.status,
        truncate(&text, 512)
      )));
    }
    Ok((response.status, text))
  }

  async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
    let (status, text) = self
      .request(reqwest::Method::GET, path, None, &[200, 202])
      .await?;
    if status != 200 {
      return Err(Error::UnexpectedResponse(format!(
        "Apple API returned HTTP {status}: {}",
        truncate(&text, 512)
      )));
    }
    let value: Value = serde_json::from_str(&text)?;
    check_apple_error(&value)?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /inApps/v1/transactions/{transactionId}` — get transaction info.
  pub async fn get_transaction_info(&self, transaction_id: &str) -> Result<TransactionInfoResponse> {
    if transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    self
      .get_json(&format!("/inApps/v1/transactions/{transaction_id}"))
      .await
  }

  /// `GET /inApps/v1/history/{transactionId}` — get transaction history.
  pub async fn get_transaction_history(
    &self,
    transaction_id: &str,
    query: &BTreeMap<String, String>,
  ) -> Result<TransactionHistoryResponse> {
    if transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    let query = encode_query(query);
    self
      .get_json(&format!("/inApps/v1/history/{transaction_id}{query}"))
      .await
  }

  /// `GET /inApps/v2/history/{transactionId}` — get transaction history v2.
  pub async fn get_transaction_history_v2(
    &self,
    transaction_id: &str,
    query: &BTreeMap<String, String>,
  ) -> Result<TransactionHistoryResponse> {
    if transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    let query = encode_query(query);
    self
      .get_json(&format!("/inApps/v2/history/{transaction_id}{query}"))
      .await
  }

  /// `GET /inApps/v1/subscriptions/{transactionId}` — get all subscription
  /// statuses.
  pub async fn get_all_subscription_statuses(
    &self,
    transaction_id: &str,
  ) -> Result<SubscriptionStatusesResponse> {
    if transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    self
      .get_json(&format!("/inApps/v1/subscriptions/{transaction_id}"))
      .await
  }

  /// `GET /inApps/v1/lookup/{orderId}` — look up an order id.
  pub async fn look_up_order_id(&self, order_id: &str) -> Result<LookUpOrderIdResponse> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    self.get_json(&format!("/inApps/v1/lookup/{order_id}")).await
  }

  /// `GET /inApps/v2/refund/lookup/{transactionId}` — get refund history.
  pub async fn get_refund_history(
    &self,
    transaction_id: &str,
    revision: Option<&str>,
  ) -> Result<RefundHistoryResponse> {
    if transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    let path = match revision {
      Some(revision) if !revision.is_empty() => {
        format!("/inApps/v2/refund/lookup/{transaction_id}?revision={revision}")
      }
      _ => format!("/inApps/v2/refund/lookup/{transaction_id}"),
    };
    self.get_json(&path).await
  }

  /// `PUT /inApps/v2/transactions/consumption/{transactionId}` — send
  /// consumption information.
  pub async fn send_consumption_information(
    &self,
    transaction_id: &str,
    request: &ConsumptionRequest,
  ) -> Result<()> {
    if transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let (status, text) = self
      .request(
        reqwest::Method::PUT,
        &format!("/inApps/v2/transactions/consumption/{transaction_id}"),
        Some(body),
        &[202],
      )
      .await?;
    if status != 202 {
      return Err(Error::UnexpectedResponse(format!(
        "Apple consumption API returned HTTP {status}: {}",
        truncate(&text, 512)
      )));
    }
    Ok(())
  }

  /// `POST /inApps/v1/notifications/history` — get notification history.
  pub async fn get_notification_history(
    &self,
    pagination_token: Option<&str>,
    body: Option<Value>,
  ) -> Result<NotificationHistoryResponse> {
    let path = match pagination_token {
      Some(token) if !token.is_empty() => format!("/inApps/v1/notifications/history?paginationToken={token}"),
      _ => "/inApps/v1/notifications/history".to_string(),
    };
    let (status, text) = self
      .request(
        reqwest::Method::POST,
        &path,
        Some(body.unwrap_or_else(|| Value::Object(serde_json::Map::default()))),
        &[200],
      )
      .await?;
    if status != 200 {
      return Err(Error::UnexpectedResponse(format!(
        "Apple notification history API returned HTTP {status}: {}",
        truncate(&text, 512)
      )));
    }
    let value: Value = serde_json::from_str(&text)?;
    check_apple_error(&value)?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // JWS decoding
  // ------------------------------------------------------------------

  /// Decode a signed transaction JWS (from API responses or notifications).
  ///
  /// The JWS is verified against the certificate chain embedded in its
  /// `x5c` header and the bundled Apple Root CA - G3.
  pub fn decode_signed_transaction(&self, signed_transaction: &str) -> Result<TransactionInfo> {
    let payload = crate::jwt::verify_jws_with_root(signed_transaction, crate::config::APPLE_ROOT_CA_G3_DER)?;
    Ok(serde_json::from_value(payload)?)
  }

  /// Decode a signed renewal info JWS.
  pub fn decode_signed_renewal_info(&self, signed_renewal: &str) -> Result<RenewalInfo> {
    let payload = crate::jwt::verify_jws_with_root(signed_renewal, crate::config::APPLE_ROOT_CA_G3_DER)?;
    Ok(serde_json::from_value(payload)?)
  }

  /// Decode an App Store Server Notification v2 `signedPayload`.
  pub fn decode_signed_payload(&self, signed_payload: &str) -> Result<NotificationV2Payload> {
    if signed_payload.trim().is_empty() {
      return Err(Error::invalid_param("signedPayload must not be empty"));
    }
    let payload = crate::jwt::verify_jws_with_root(signed_payload, crate::config::APPLE_ROOT_CA_G3_DER)?;
    Ok(serde_json::from_value(payload)?)
  }
}

/// Decode a signed payload and its nested transaction / renewal info without a
/// client instance (the root CA is bundled).
pub fn decode_signed_payload(signed_payload: &str) -> Result<NotificationV2Payload> {
  if signed_payload.trim().is_empty() {
    return Err(Error::invalid_param("signedPayload must not be empty"));
  }
  let payload = crate::jwt::verify_jws_with_root(signed_payload, crate::config::APPLE_ROOT_CA_G3_DER)?;
  Ok(serde_json::from_value(payload)?)
}

/// Decode a signed transaction JWS without a client instance.
pub fn decode_signed_transaction(signed_transaction: &str) -> Result<TransactionInfo> {
  let payload = crate::jwt::verify_jws_with_root(signed_transaction, crate::config::APPLE_ROOT_CA_G3_DER)?;
  Ok(serde_json::from_value(payload)?)
}

/// Decode a signed renewal info JWS without a client instance.
pub fn decode_signed_renewal_info(signed_renewal: &str) -> Result<RenewalInfo> {
  let payload = crate::jwt::verify_jws_with_root(signed_renewal, crate::config::APPLE_ROOT_CA_G3_DER)?;
  Ok(serde_json::from_value(payload)?)
}

/// Verify a legacy App Store receipt against the production or sandbox
/// `verifyReceipt` endpoint.
///
/// Apple recommends sending production receipts to the production URL first
/// and retrying against the sandbox URL when `status == 21007`.
pub async fn verify_receipt(
  environment: crate::models::AppleEnvironment,
  password: Option<&str>,
  receipt: &str,
) -> Result<VerifyReceiptResponse> {
  if receipt.trim().is_empty() {
    return Err(Error::invalid_param("receipt must not be empty"));
  }
  let http = HttpClient::default();
  let body = VerifyReceiptRequest {
    receipt_data: receipt.to_string(),
    password: password.map(str::to_string),
    exclude_old_transactions: None,
  };
  let request = HttpRequest::post(environment.verify_receipt_url())
    .header("content-type", "application/json")
    .header("accept", "application/json")
    .body(serde_json::to_vec(&body)?);
  let response = http.send(request).await?;
  if !response.is_success() {
    return Err(Error::UnexpectedResponse(format!(
      "Apple verifyReceipt returned HTTP {}",
      response.status
    )));
  }
  let value: Value = serde_json::from_str(&response.text())?;
  Ok(serde_json::from_value(value)?)
}

/// Check an Apple API JSON error object (`errorCode` non-zero).
fn check_apple_error(value: &Value) -> Result<()> {
  if let Some(code) = value.get("errorCode").and_then(Value::as_i64)
    && code != 0
  {
    let message = value
      .get("errorMessage")
      .and_then(Value::as_str)
      .unwrap_or_default();
    return Err(Error::Channel(rspay_core::ChannelError::new(
      code.to_string(),
      message,
    )));
  }
  Ok(())
}

fn encode_query(query: &BTreeMap<String, String>) -> String {
  if query.is_empty() {
    return String::new();
  }
  let parts = query
    .iter()
    .map(|(k, v)| format!("{k}={}", urlencode(v)))
    .collect::<Vec<_>>()
    .join("&");
  format!("?{parts}")
}

fn urlencode(value: &str) -> String {
  use std::fmt::Write as _;
  let mut out = String::with_capacity(value.len());
  for byte in value.bytes() {
    if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
      out.push(byte as char);
    } else {
      let _ = write!(out, "%{byte:02X}");
    }
  }
  out
}

fn truncate(s: &str, max: usize) -> String {
  if s.chars().count() <= max {
    s.to_string()
  } else {
    let prefix: String = s.chars().take(max).collect();
    format!("{prefix}...")
  }
}

#[allow(dead_code)]
fn _error_type_in_use(_: AppleError) {}
