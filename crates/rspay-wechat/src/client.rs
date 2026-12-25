//! WeChat Pay API v3 client.

use async_trait::async_trait;
use chrono::Utc;
use rand::RngExt;
use rspay_core::{
  Amount, BillChannel, BillRequest, BillResponse, BillType, ChannelError, ClosePaymentRequest,
  CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient, HttpRequest, HttpResponse, NotifyAck,
  NotifyEvent, NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse, PaymentScene,
  QueryPaymentRequest, QueryRefundRequest, QuerySettleRequest, QueryTransferRequest, RefundQueryResponse,
  RefundRequest, RefundResponse, RefundState, Result, SettleQueryResponse, SettleRequest, SettleResponse,
  SettleState, SettlementChannel, TradeState, TransferPayee, TransferQueryResponse, TransferRequest,
  TransferResponse, TransferState,
};
use serde_json::{Value, json};

use crate::cert::{PlatformCertificate, decrypt_certificates_response, select_newest};
use crate::config::WechatConfig;
use crate::models::{
  BillDownloadResponse, BillQuery, ProfitSharingAddReceiverRequest, ProfitSharingOrderRequest,
  ProfitSharingOrderResponse, ProfitSharingReceiver, ProfitSharingReceiverResponse,
  ProfitSharingReturnRequest, ProfitSharingReturnResponse, ProfitSharingUnfreezeRequest,
  ProfitSharingUnfreezeResponse, TransferBatchQueryResponse, TransferBatchRequest, TransferBatchResponse,
  TransferBillCancelResponse, TransferBillQueryResponse, TransferBillRequest, TransferBillResponse,
  TransferDetailInfo, TransferDetailReceiptRequest, TransferReceiptRequest, TransferReceiptResponse,
};
use crate::notify::{
  DecryptBusifavorResult, DecryptCombineResult, DecryptComplaintResult, DecryptCouponResult,
  DecryptInvoiceResult, DecryptInvoiceTitleResult, DecryptParkingInResult, DecryptParkingPayResult,
  DecryptPartnerPayResult, DecryptPartnerRefundResult, DecryptPayResult, DecryptProfitShareResult,
  DecryptRefundResult, DecryptScorePermissionResult, DecryptScoreResult, DecryptTransferBatchResult,
  DecryptTransferBillsResult, DecryptViolationResult, WechatNotify,
};
use crate::sign::{
  AppPayParams, JsapiPayParams, NotifyResource, SignatureHeaders, app_pay_params, authorization_header,
  decrypt_notify_resource, jsapi_pay_params, verify_signature_bytes,
};

/// WeChat Pay API v3 client.
#[derive(Clone)]
pub struct WechatClient {
  pub(crate) config: WechatConfig,
  pub(crate) http: HttpClient,
}

impl std::fmt::Debug for WechatClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("WechatClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl WechatClient {
  /// Create a client from configuration.
  pub fn new(config: WechatConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self { config, http })
  }

  /// Replace the underlying HTTP client.
  #[must_use]
  pub fn with_http_client(mut self, http: HttpClient) -> Self {
    self.http = http;
    self
  }

  /// Access the client configuration.
  pub fn config(&self) -> &WechatConfig {
    &self.config
  }

  // ------------------------------------------------------------------
  // Request plumbing
  // ------------------------------------------------------------------

  /// Send a signed API v3 request and return the raw JSON body.
  ///
  /// `path_with_query` must start with `/v3/...` and include any query string;
  /// `body` is the exact JSON text that will be sent (empty for GET).
  async fn request(
    &self,
    method: reqwest::Method,
    path_with_query: &str,
    body: Option<Value>,
  ) -> Result<(Value, SignatureHeaders, String)> {
    // Lazily download platform certificates on first use so callers that only
    // configured `mch_id` / keys work out of the box.
    if self.config.verify_response
      && !self.config.has_platform_keys()
      && let Err(err) = self.refresh_platform_certificates().await
    {
      tracing::warn!("failed to download wechat platform certificates: {err}");
    }
    self
      .request_inner(method, path_with_query, body, self.config.verify_response)
      .await
  }

  async fn request_inner(
    &self,
    method: reqwest::Method,
    path_with_query: &str,
    body: Option<Value>,
    verify: bool,
  ) -> Result<(Value, SignatureHeaders, String)> {
    let body_text = match &body {
      Some(value) => serde_json::to_string(value)?,
      None => String::new(),
    };
    let timestamp = Utc::now().timestamp();
    let nonce = random_nonce();
    let authorization = authorization_header(
      &self.config.signer,
      &self.config.mch_id,
      &self.config.serial_no,
      method.as_str(),
      path_with_query,
      &body_text,
      timestamp,
      &nonce,
    )?;
    let url = format!("{}{}", self.config.base_url, path_with_query);
    let mut req = HttpRequest {
      method,
      url,
      headers: vec![
        ("Authorization".to_string(), authorization),
        ("Accept".to_string(), "application/json".to_string()),
        (
          "User-Agent".to_string(),
          format!("rspay/{}", env!("CARGO_PKG_VERSION")),
        ),
        (
          "Request-ID".to_string(),
          format!("{}-{}", random_nonce(), timestamp),
        ),
      ],
      body: if body_text.is_empty() {
        None
      } else {
        Some(body_text.clone().into_bytes())
      },
    };
    if !body_text.is_empty() {
      req
        .headers
        .push(("Content-Type".to_string(), "application/json".to_string()));
    }

    let response = self.http.send(req).await?;
    let headers = SignatureHeaders::from_lookup(|name| {
      response
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
    });
    let text = response.text();
    let parsed: Value = if text.trim().is_empty() {
      json!({})
    } else {
      serde_json::from_str(&text).map_err(|e| {
        Error::UnexpectedResponse(format!(
          "invalid wechat response JSON (HTTP {}): {e}: {}",
          response.status,
          truncate(&text, 512)
        ))
      })?
    };

    if !response.is_success() {
      let code = parsed.get("code").and_then(Value::as_str).unwrap_or("unknown");
      let message = parsed.get("message").and_then(Value::as_str).unwrap_or("");
      return Err(Error::Channel(ChannelError::new(code, message)));
    }

    if verify {
      self.verify_signed_message(&headers, &text)?;
    }
    Ok((parsed, headers, text))
  }

  /// Send a signed request expecting a raw (possibly binary) response body.
  pub(crate) async fn request_bytes(
    &self,
    method: reqwest::Method,
    path_with_query: &str,
    verify: bool,
  ) -> Result<(u16, SignatureHeaders, Vec<u8>)> {
    let timestamp = Utc::now().timestamp();
    let nonce = random_nonce();
    let authorization = authorization_header(
      &self.config.signer,
      &self.config.mch_id,
      &self.config.serial_no,
      method.as_str(),
      path_with_query,
      "",
      timestamp,
      &nonce,
    )?;
    let url = format!("{}{}", self.config.base_url, path_with_query);
    let req = HttpRequest {
      method,
      url,
      headers: vec![
        ("Authorization".to_string(), authorization),
        ("Accept".to_string(), "*/*".to_string()),
        (
          "User-Agent".to_string(),
          format!("rspay/{}", env!("CARGO_PKG_VERSION")),
        ),
      ],
      body: None,
    };
    let response = self.http.send(req).await?;
    let headers = SignatureHeaders::from_lookup(|name| {
      response
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
    });
    if !response.is_success() {
      let text = response.text();
      return Err(Error::UnexpectedResponse(format!(
        "wechat request returned HTTP {}: {}",
        response.status,
        truncate(&text, 512)
      )));
    }
    if verify {
      self.verify_signed_bytes(&headers, &response.body)?;
    }
    Ok((response.status, headers, response.body))
  }

  fn verify_signed_message(&self, headers: &SignatureHeaders, body: &str) -> Result<()> {
    self.verify_signed_bytes(headers, body.as_bytes())
  }

  fn verify_signed_bytes(&self, headers: &SignatureHeaders, body: &[u8]) -> Result<()> {
    if !headers.is_complete() {
      return Err(Error::signature(
        "wechat response is missing Wechatpay signature headers",
      ));
    }
    let verifier = self.config.platform_verifier(&headers.serial).ok_or_else(|| {
      Error::signature(format!(
        "no platform key registered for Wechatpay-Serial {}; \
         call refresh_platform_certificates() or register_platform_key()",
        headers.serial
      ))
    })?;
    verify_signature_bytes(&verifier, headers, body)
  }

  // ------------------------------------------------------------------
  // Pay sign helpers (PaySignOfJSAPI / PaySignOfApp / PaySignOfApplet)
  // ------------------------------------------------------------------

  /// Build the signed parameters for `wx.requestPayment` (JSAPI / mini
  /// program), matching gopay's `PaySignOfJSAPI`.
  pub fn pay_sign_of_jsapi(&self, app_id: &str, prepay_id: &str) -> Result<JsapiPayParams> {
    if app_id.trim().is_empty() {
      return Err(Error::invalid_param("app_id must not be empty"));
    }
    if prepay_id.trim().is_empty() {
      return Err(Error::invalid_param("prepay_id must not be empty"));
    }
    let timestamp = Utc::now().timestamp();
    let nonce = random_nonce();
    jsapi_pay_params(&self.config.signer, app_id, prepay_id, timestamp, &nonce)
  }

  /// Build the signed parameters for the WeChat App SDK, matching gopay's
  /// `PaySignOfApp`.
  pub fn pay_sign_of_app(&self, app_id: &str, prepay_id: &str) -> Result<AppPayParams> {
    if app_id.trim().is_empty() {
      return Err(Error::invalid_param("app_id must not be empty"));
    }
    if prepay_id.trim().is_empty() {
      return Err(Error::invalid_param("prepay_id must not be empty"));
    }
    let timestamp = Utc::now().timestamp();
    let nonce = random_nonce();
    app_pay_params(
      &self.config.signer,
      app_id,
      &self.config.mch_id,
      prepay_id,
      timestamp,
      &nonce,
    )
  }

  /// Build the signed parameters for a mini-program payment, matching gopay's
  /// `PaySignOfApplet` (identical to JSAPI parameters).
  pub fn pay_sign_of_applet(&self, app_id: &str, prepay_id: &str) -> Result<JsapiPayParams> {
    self.pay_sign_of_jsapi(app_id, prepay_id)
  }

  // ------------------------------------------------------------------
  // Platform certificates
  // ------------------------------------------------------------------

  /// Download, decrypt and register the current WeChat Pay platform
  /// certificates (`GET /v3/certificates`).
  ///
  /// Returns the decrypted certificates. All of them are registered for
  /// response and notification verification, and the newest one is used for
  /// sensitive-field encryption.
  pub async fn refresh_platform_certificates(&self) -> Result<Vec<PlatformCertificate>> {
    let (_, _, text) = self
      .request_inner(reqwest::Method::GET, "/v3/certificates", None, false)
      .await?;
    let certs = decrypt_certificates_response(self.config.api_v3_key_bytes(), &text)?;
    if certs.is_empty() {
      return Err(Error::UnexpectedResponse(
        "wechat certificates response contained no certificates".to_string(),
      ));
    }
    for cert in &certs {
      self.config.store_platform_certificate(cert.clone())?;
    }
    if self.config.auto_refresh_certs {
      self.spawn_auto_refresh();
    }
    Ok(certs)
  }

  /// Initialise platform certificates and, when
  /// [`WechatConfig::auto_refresh_platform_certs`] is enabled, start a
  /// background task that refreshes them every 12 hours.
  ///
  /// This is called automatically on the first request when no platform key
  /// has been registered yet, so explicit invocation is optional.
  pub async fn init_platform_certificates(&self) -> Result<Vec<PlatformCertificate>> {
    self.refresh_platform_certificates().await
  }

  /// Start the 12-hour background refresh loop if it has not been started.
  fn spawn_auto_refresh(&self) {
    if self
      .config
      .auto_refresh_started
      .swap(true, std::sync::atomic::Ordering::SeqCst)
    {
      return;
    }
    let client = self.clone();
    if tokio::runtime::Handle::try_current().is_err() {
      self
        .config
        .auto_refresh_started
        .store(false, std::sync::atomic::Ordering::SeqCst);
      tracing::warn!("no tokio runtime available; wechat platform certificate auto refresh not started");
      return;
    }
    tokio::spawn(async move {
      loop {
        tokio::time::sleep(std::time::Duration::from_secs(12 * 3600)).await;
        if let Err(err) = client.refresh_platform_certificates().await {
          tracing::warn!("failed to refresh wechat platform certificates: {err}");
        }
      }
    });
  }

  /// Return the newest non-expired platform certificate, if any is known.
  pub fn newest_platform_certificate(&self) -> Option<PlatformCertificate> {
    let certs = self.config.platform_certificates();
    select_newest(&certs).cloned()
  }

  /// Encrypt a sensitive string with the newest platform certificate using
  /// RSA-OAEP (SHA-1), returning `(serial_no, base64_ciphertext)`.
  ///
  /// Requires platform certificates to be downloaded first via
  /// [`Self::refresh_platform_certificates`].
  pub fn encrypt_sensitive(&self, plaintext: &str) -> Result<(String, String)> {
    let cert = self
      .newest_platform_certificate()
      .ok_or_else(|| Error::config("no wechat platform certificate available; refresh certificates first"))?;
    let ciphertext = cert.verifier()?.encrypt_oaep_sha1(plaintext.as_bytes())?;
    Ok((cert.serial_no, ciphertext))
  }

  /// Decrypt a sensitive string encrypted with the merchant's public key.
  pub fn decrypt_sensitive(&self, ciphertext_b64: &str) -> Result<String> {
    let bytes = self.config.signer.decrypt_oaep_sha1(ciphertext_b64)?;
    String::from_utf8(bytes).map_err(|_| Error::crypto("decrypted sensitive value is not valid UTF-8"))
  }

  pub(crate) async fn post(&self, path: &str, body: Value) -> Result<Value> {
    Ok(self.request(reqwest::Method::POST, path, Some(body)).await?.0)
  }

  /// Send a signed POST to a custom host.
  ///
  /// `sign_path` is the canonical path included in the request signature
  /// (e.g. `/v3/pay/transactions/h5`); `send_path` is the path actually
  /// requested (which may include a prefix and query string for the QQ
  /// mini-program H5 gateway).
  pub(crate) async fn post_custom_host(
    &self,
    sign_path: &str,
    send_path: &str,
    host: &str,
    body: Value,
  ) -> Result<Value> {
    if self.config.verify_response
      && !self.config.has_platform_keys()
      && let Err(err) = self.refresh_platform_certificates().await
    {
      tracing::warn!("failed to download wechat platform certificates: {err}");
    }
    let body_text = serde_json::to_string(&body)?;
    let timestamp = Utc::now().timestamp();
    let nonce = random_nonce();
    let authorization = authorization_header(
      &self.config.signer,
      &self.config.mch_id,
      &self.config.serial_no,
      "POST",
      sign_path,
      &body_text,
      timestamp,
      &nonce,
    )?;
    let request = HttpRequest {
      method: reqwest::Method::POST,
      url: format!("{host}{send_path}"),
      headers: vec![
        ("Authorization".to_string(), authorization),
        ("Accept".to_string(), "application/json".to_string()),
        (
          "User-Agent".to_string(),
          format!("rspay/{}", env!("CARGO_PKG_VERSION")),
        ),
        (
          "Request-ID".to_string(),
          format!("{}-{}", random_nonce(), timestamp),
        ),
        ("Content-Type".to_string(), "application/json".to_string()),
      ],
      body: Some(body_text.into_bytes()),
    };
    let response = self.http.send(request).await?;
    let headers = SignatureHeaders::from_lookup(|name| {
      response
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
    });
    let text = response.text();
    let parsed: Value = if text.trim().is_empty() {
      json!({})
    } else {
      serde_json::from_str(&text).map_err(|e| {
        Error::UnexpectedResponse(format!(
          "invalid wechat response JSON (HTTP {}): {e}: {}",
          response.status,
          truncate(&text, 512)
        ))
      })?
    };
    if !response.is_success() {
      let code = parsed.get("code").and_then(Value::as_str).unwrap_or("unknown");
      let message = parsed.get("message").and_then(Value::as_str).unwrap_or("");
      return Err(Error::Channel(ChannelError::new(code, message)));
    }
    if self.config.verify_response {
      self.verify_signed_message(&headers, &text)?;
    }
    Ok(parsed)
  }

  /// Send a signed POST with extra request headers (e.g. `Idempotency-Key`)
  /// and parse the JSON response.
  pub(crate) async fn post_with_headers(
    &self,
    path: &str,
    body: Value,
    extra_headers: &[(&str, &str)],
  ) -> Result<Value> {
    if self.config.verify_response
      && !self.config.has_platform_keys()
      && let Err(err) = self.refresh_platform_certificates().await
    {
      tracing::warn!("failed to download wechat platform certificates: {err}");
    }
    let body_text = serde_json::to_string(&body)?;
    let timestamp = Utc::now().timestamp();
    let nonce = random_nonce();
    let authorization = authorization_header(
      &self.config.signer,
      &self.config.mch_id,
      &self.config.serial_no,
      "POST",
      path,
      &body_text,
      timestamp,
      &nonce,
    )?;
    let mut headers = vec![
      ("Authorization".to_string(), authorization),
      ("Accept".to_string(), "application/json".to_string()),
      (
        "User-Agent".to_string(),
        format!("rspay/{}", env!("CARGO_PKG_VERSION")),
      ),
      (
        "Request-ID".to_string(),
        format!("{}-{}", random_nonce(), timestamp),
      ),
      ("Content-Type".to_string(), "application/json".to_string()),
    ];
    for (name, value) in extra_headers {
      headers.push(((*name).to_string(), (*value).to_string()));
    }
    let req = HttpRequest {
      method: reqwest::Method::POST,
      url: format!("{}{}", self.config.base_url, path),
      headers,
      body: Some(body_text.into_bytes()),
    };
    let response = self.http.send(req).await?;
    let headers = SignatureHeaders::from_lookup(|name| {
      response
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
    });
    let text = response.text();
    let parsed: Value = if text.trim().is_empty() {
      json!({})
    } else {
      serde_json::from_str(&text).map_err(|e| {
        Error::UnexpectedResponse(format!(
          "invalid wechat response JSON (HTTP {}): {e}: {}",
          response.status,
          truncate(&text, 512)
        ))
      })?
    };
    if !response.is_success() {
      let code = parsed.get("code").and_then(Value::as_str).unwrap_or("unknown");
      let message = parsed.get("message").and_then(Value::as_str).unwrap_or("");
      return Err(Error::Channel(ChannelError::new(code, message)));
    }
    if self.config.verify_response {
      self.verify_signed_message(&headers, &text)?;
    }
    Ok(parsed)
  }

  /// Send a signed POST that expects `204 No Content`.
  pub(crate) async fn post_no_content(&self, path: &str, body: Value) -> Result<()> {
    let response = self.send_raw(reqwest::Method::POST, path, Some(body)).await?;
    if !response.is_success() {
      let text = response.text();
      let parsed: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({}));
      let code = parsed.get("code").and_then(Value::as_str).unwrap_or("unknown");
      let message = parsed.get("message").and_then(Value::as_str).unwrap_or("");
      return Err(Error::Channel(ChannelError::new(code, message)));
    }
    Ok(())
  }

  /// Send a signed PUT request and parse the JSON response.
  pub(crate) async fn put(&self, path: &str, body: Value) -> Result<Value> {
    Ok(self.request(reqwest::Method::PUT, path, Some(body)).await?.0)
  }

  /// Send a signed POST request expecting `202 Accepted` (no response body).
  pub(crate) async fn post_accepted(&self, path: &str, body: Value) -> Result<()> {
    let response = self.send_raw(reqwest::Method::POST, path, Some(body)).await?;
    if !response.is_success() {
      let text = response.text();
      let parsed: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({}));
      let code = parsed.get("code").and_then(Value::as_str).unwrap_or("unknown");
      let message = parsed.get("message").and_then(Value::as_str).unwrap_or("");
      return Err(Error::Channel(ChannelError::new(code, message)));
    }
    Ok(())
  }

  /// Send a signed PATCH request and parse the JSON response.
  pub(crate) async fn patch(&self, path: &str, body: Value) -> Result<Value> {
    Ok(self.request(reqwest::Method::PATCH, path, Some(body)).await?.0)
  }

  /// Send a signed PATCH request expecting `204 No Content`.
  pub(crate) async fn patch_no_content(&self, path: &str, body: Value) -> Result<()> {
    let response = self.send_raw(reqwest::Method::PATCH, path, Some(body)).await?;
    if !response.is_success() {
      let text = response.text();
      let parsed: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({}));
      let code = parsed.get("code").and_then(Value::as_str).unwrap_or("unknown");
      let message = parsed.get("message").and_then(Value::as_str).unwrap_or("");
      return Err(Error::Channel(ChannelError::new(code, message)));
    }
    Ok(())
  }

  /// Send a signed DELETE request expecting `204 No Content`.
  pub(crate) async fn delete_no_content(&self, path: &str) -> Result<()> {
    let response = self.send_raw(reqwest::Method::DELETE, path, None).await?;
    if !response.is_success() {
      let text = response.text();
      let parsed: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({}));
      let code = parsed.get("code").and_then(Value::as_str).unwrap_or("unknown");
      let message = parsed.get("message").and_then(Value::as_str).unwrap_or("");
      return Err(Error::Channel(ChannelError::new(code, message)));
    }
    Ok(())
  }

  /// Send a signed GET request and return the raw response (without parsing
  /// or verifying the body), used for binary / image downloads.
  pub(crate) async fn get_raw(&self, path: &str) -> Result<HttpResponse> {
    self.send_raw(reqwest::Method::GET, path, None).await
  }

  /// Send a signed multipart/form-data POST with a `meta` JSON part and a
  /// `file` binary part (used by complaint image upload).
  pub(crate) async fn post_multipart(
    &self,
    path: &str,
    meta: &Value,
    file_name: &str,
    content_type: &str,
    file_bytes: &[u8],
  ) -> Result<Value> {
    let boundary = format!("rspay{}", random_nonce());
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(b"Content-Disposition: form-data; name=\"meta\"\r\n");
    body.extend_from_slice(b"Content-Type: application/json\r\n\r\n");
    body.extend_from_slice(serde_json::to_string(meta)?.as_bytes());
    body.extend_from_slice(b"\r\n");
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
      format!("Content-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\n").as_bytes(),
    );
    body.extend_from_slice(format!("Content-Type: {content_type}\r\n\r\n").as_bytes());
    body.extend_from_slice(file_bytes);
    body.extend_from_slice(b"\r\n");
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

    let timestamp = Utc::now().timestamp();
    let nonce = random_nonce();
    let content_type = format!("multipart/form-data; boundary={boundary}");
    let body_text = String::from_utf8_lossy(&body).into_owned();
    let authorization = authorization_header(
      &self.config.signer,
      &self.config.mch_id,
      &self.config.serial_no,
      "POST",
      path,
      &body_text,
      timestamp,
      &nonce,
    )?;
    let req = HttpRequest {
      method: reqwest::Method::POST,
      url: format!("{}{}", self.config.base_url, path),
      headers: vec![
        ("Authorization".to_string(), authorization),
        ("Accept".to_string(), "application/json".to_string()),
        ("Content-Type".to_string(), content_type),
        (
          "User-Agent".to_string(),
          format!("rspay/{}", env!("CARGO_PKG_VERSION")),
        ),
      ],
      body: Some(body),
    };
    let response = self.http.send(req).await?;
    let headers = SignatureHeaders::from_lookup(|name| {
      response
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
    });
    let text = response.text();
    if !response.is_success() {
      let parsed: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({}));
      let code = parsed.get("code").and_then(Value::as_str).unwrap_or("unknown");
      let message = parsed.get("message").and_then(Value::as_str).unwrap_or("");
      return Err(Error::Channel(ChannelError::new(code, message)));
    }
    if self.config.verify_response {
      self.verify_signed_message(&headers, &text)?;
    }
    if text.trim().is_empty() {
      Ok(json!({}))
    } else {
      Ok(serde_json::from_str(&text)?)
    }
  }

  /// Send a signed request and return the raw response (without verifying or
  /// parsing the body).
  async fn send_raw(
    &self,
    method: reqwest::Method,
    path_with_query: &str,
    body: Option<Value>,
  ) -> Result<HttpResponse> {
    let body_text = match &body {
      Some(value) => serde_json::to_string(value)?,
      None => String::new(),
    };
    let timestamp = Utc::now().timestamp();
    let nonce = random_nonce();
    let authorization = authorization_header(
      &self.config.signer,
      &self.config.mch_id,
      &self.config.serial_no,
      method.as_str(),
      path_with_query,
      &body_text,
      timestamp,
      &nonce,
    )?;
    let url = format!("{}{}", self.config.base_url, path_with_query);
    let mut headers = vec![
      ("Authorization".to_string(), authorization),
      ("Accept".to_string(), "application/json".to_string()),
      (
        "User-Agent".to_string(),
        format!("rspay/{}", env!("CARGO_PKG_VERSION")),
      ),
      (
        "Request-ID".to_string(),
        format!("{}-{}", random_nonce(), timestamp),
      ),
    ];
    let body = if body_text.is_empty() {
      None
    } else {
      headers.push(("Content-Type".to_string(), "application/json".to_string()));
      Some(body_text.into_bytes())
    };
    let req = HttpRequest {
      method,
      url,
      headers,
      body,
    };
    self.http.send(req).await
  }

  pub(crate) async fn get(&self, path: &str) -> Result<Value> {
    Ok(self.request(reqwest::Method::GET, path, None).await?.0)
  }

  // ------------------------------------------------------------------
  // Profit sharing
  // ------------------------------------------------------------------

  /// `POST /v3/profitsharing/orders` — request profit sharing for a paid
  /// transaction.
  pub async fn profit_sharing_order(
    &self,
    request: &ProfitSharingOrderRequest,
  ) -> Result<ProfitSharingOrderResponse> {
    if request.transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    if request.out_order_no.trim().is_empty() {
      return Err(Error::invalid_param("out_order_no must not be empty"));
    }
    if request.receivers.is_empty() {
      return Err(Error::invalid_param("receivers must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let resp = self.post("/v3/profitsharing/orders", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/profitsharing/orders/{out_order_no}` — query a profit-sharing
  /// order.
  pub async fn profit_sharing_query(
    &self,
    out_order_no: &str,
    transaction_id: &str,
  ) -> Result<ProfitSharingOrderResponse> {
    if out_order_no.trim().is_empty() {
      return Err(Error::invalid_param("out_order_no must not be empty"));
    }
    if transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    let path = format!(
      "/v3/profitsharing/orders/{out_order_no}?transaction_id={}",
      urlencoding_encode(transaction_id)
    );
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v3/profitsharing/return-orders` — return part of a previous
  /// profit-sharing amount.
  pub async fn profit_sharing_return(
    &self,
    request: &ProfitSharingReturnRequest,
  ) -> Result<ProfitSharingReturnResponse> {
    if request.order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    if request.out_return_no.trim().is_empty() {
      return Err(Error::invalid_param("out_return_no must not be empty"));
    }
    if request.amount <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let body = serde_json::to_value(request)?;
    let resp = self.post("/v3/profitsharing/return-orders", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/profitsharing/return-orders/{out_return_no}` — query a
  /// profit-sharing return order.
  pub async fn profit_sharing_return_query(
    &self,
    out_return_no: &str,
    out_order_no: &str,
  ) -> Result<ProfitSharingReturnResponse> {
    if out_return_no.trim().is_empty() {
      return Err(Error::invalid_param("out_return_no must not be empty"));
    }
    let path = format!(
      "/v3/profitsharing/return-orders/{out_return_no}?out_order_no={}",
      urlencoding_encode(out_order_no)
    );
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v3/profitsharing/orders/unfreeze` — unfreeze remaining funds.
  pub async fn profit_sharing_unfreeze(
    &self,
    request: &ProfitSharingUnfreezeRequest,
  ) -> Result<ProfitSharingUnfreezeResponse> {
    if request.transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    if request.out_order_no.trim().is_empty() {
      return Err(Error::invalid_param("out_order_no must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let resp = self.post("/v3/profitsharing/orders/unfreeze", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v3/profitsharing/receivers/add` — register a profit-sharing
  /// receiver.
  pub async fn profit_sharing_add_receiver(
    &self,
    request: &ProfitSharingAddReceiverRequest,
  ) -> Result<ProfitSharingReceiverResponse> {
    if request.account.trim().is_empty() {
      return Err(Error::invalid_param("account must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let resp = self.post("/v3/profitsharing/receivers/add", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v3/profitsharing/receivers/delete` — remove a profit-sharing
  /// receiver.
  pub async fn profit_sharing_delete_receiver(
    &self,
    request: &ProfitSharingAddReceiverRequest,
  ) -> Result<ProfitSharingReceiverResponse> {
    if request.account.trim().is_empty() {
      return Err(Error::invalid_param("account must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let resp = self.post("/v3/profitsharing/receivers/delete", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  // ------------------------------------------------------------------
  // Merchant transfer
  // ------------------------------------------------------------------

  /// `POST /v3/transfer/batches` — initiate a merchant transfer batch.
  ///
  /// The batch totals must match the sum of the detail list; mismatches are
  /// rejected locally before hitting the API.
  pub async fn transfer_batch(&self, request: &TransferBatchRequest) -> Result<TransferBatchResponse> {
    if request.out_batch_no.trim().is_empty() {
      return Err(Error::invalid_param("out_batch_no must not be empty"));
    }
    if request.transfer_detail_list.is_empty() {
      return Err(Error::invalid_param("transfer_detail_list must not be empty"));
    }
    let sum: i64 = request
      .transfer_detail_list
      .iter()
      .map(|detail| detail.transfer_amount)
      .sum();
    if sum != request.total_amount {
      return Err(Error::invalid_param(format!(
        "total_amount {} does not match detail sum {sum}",
        request.total_amount
      )));
    }
    if usize::try_from(request.total_num).ok() != Some(request.transfer_detail_list.len()) {
      return Err(Error::invalid_param(format!(
        "total_num {} does not match detail count {}",
        request.total_num,
        request.transfer_detail_list.len()
      )));
    }
    let body = serde_json::to_value(request)?;
    let resp = self.post("/v3/transfer/batches", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/transfer/batches/batch-id/{batch_id}` — query a batch by the
  /// WeChat batch id.
  pub async fn transfer_batch_query(&self, batch_id: &str) -> Result<TransferBatchQueryResponse> {
    if batch_id.trim().is_empty() {
      return Err(Error::invalid_param("batch_id must not be empty"));
    }
    let path = format!("/v3/transfer/batches/batch-id/{batch_id}?need_query_detail=false");
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/transfer/batches/out-batch-no/{out_batch_no}` — query a batch by
  /// the merchant batch number.
  pub async fn transfer_batch_query_by_out_no(
    &self,
    out_batch_no: &str,
  ) -> Result<TransferBatchQueryResponse> {
    if out_batch_no.trim().is_empty() {
      return Err(Error::invalid_param("out_batch_no must not be empty"));
    }
    let path = format!("/v3/transfer/batches/out-batch-no/{out_batch_no}?need_query_detail=false");
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/transfer/batches/batch-id/{batch_id}/details/detail-id/{detail_id}`
  /// — query a single transfer detail by WeChat ids.
  pub async fn transfer_detail_query(&self, batch_id: &str, detail_id: &str) -> Result<TransferDetailInfo> {
    if batch_id.trim().is_empty() || detail_id.trim().is_empty() {
      return Err(Error::invalid_param("batch_id and detail_id must not be empty"));
    }
    let path = format!("/v3/transfer/batches/batch-id/{batch_id}/details/detail-id/{detail_id}");
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/transfer/batches/out-batch-no/{out_batch_no}/details/out-detail-no/{out_detail_no}`
  /// — query a single transfer detail by merchant numbers.
  pub async fn transfer_detail_query_by_out_no(
    &self,
    out_batch_no: &str,
    out_detail_no: &str,
  ) -> Result<TransferDetailInfo> {
    if out_batch_no.trim().is_empty() || out_detail_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "out_batch_no and out_detail_no must not be empty",
      ));
    }
    let path =
      format!("/v3/transfer/batches/out-batch-no/{out_batch_no}/details/out-detail-no/{out_detail_no}");
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  // ------------------------------------------------------------------
  // Bills (对账单)
  // ------------------------------------------------------------------

  /// `GET /v3/bill/tradebill` — apply for a trade bill.
  pub async fn trade_bill(&self, query: &BillQuery) -> Result<BillDownloadResponse> {
    let path = format!("/v3/bill/tradebill{}", query_string(query));
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/bill/fundflowbill` — apply for a fund flow bill.
  pub async fn fund_flow_bill(&self, query: &BillQuery) -> Result<BillDownloadResponse> {
    let path = format!("/v3/bill/fundflowbill{}", query_string(query));
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/profitsharing/bills` — apply for a profit-sharing bill.
  pub async fn profit_sharing_bill(&self, query: &BillQuery) -> Result<BillDownloadResponse> {
    let path = format!("/v3/profitsharing/bills{}", query_string(query));
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// Download a bill / receipt file from a WeChat signed download URL.
  ///
  /// WeChat requires the download request itself to be signed with the
  /// merchant key; only the path and query of `download_url` are signed.
  pub async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    if download_url.trim().is_empty() {
      return Err(Error::invalid_param("download_url must not be empty"));
    }
    let parsed = reqwest::Url::parse(download_url)
      .map_err(|e| Error::invalid_param(format!("invalid download url: {e}")))?;
    let mut path_and_query = parsed.path().to_string();
    if let Some(query) = parsed.query() {
      path_and_query.push('?');
      path_and_query.push_str(query);
    }
    let (_, _, body) = self
      .request_bytes(reqwest::Method::GET, &path_and_query, true)
      .await?;
    Ok(body)
  }

  // ------------------------------------------------------------------
  // Merchant transfer bills (新版商家转账)
  // ------------------------------------------------------------------

  /// `POST /v3/fund-app/mch-transfer/transfer-bills` — initiate a single
  /// merchant transfer.
  pub async fn transfer_bill(&self, request: &TransferBillRequest) -> Result<TransferBillResponse> {
    if request.out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    if request.openid.trim().is_empty() {
      return Err(Error::invalid_param("openid must not be empty"));
    }
    if request.transfer_amount <= 0 {
      return Err(Error::invalid_param("transfer_amount must be positive"));
    }
    let body = serde_json::to_value(request)?;
    let resp = self
      .post("/v3/fund-app/mch-transfer/transfer-bills", body)
      .await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v3/fund-app/mch-transfer/transfer-bills/out-bill-no/{out_bill_no}/cancel`
  /// — cancel a transfer bill.
  pub async fn transfer_bill_cancel(&self, out_bill_no: &str) -> Result<TransferBillCancelResponse> {
    if out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    let path = format!("/v3/fund-app/mch-transfer/transfer-bills/out-bill-no/{out_bill_no}/cancel");
    let resp = self.post(&path, json!({})).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/fund-app/mch-transfer/transfer-bills/out-bill-no/{out_bill_no}`
  /// — query a transfer bill by merchant bill number.
  pub async fn transfer_bill_query(&self, out_bill_no: &str) -> Result<TransferBillQueryResponse> {
    if out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    let path = format!("/v3/fund-app/mch-transfer/transfer-bills/out-bill-no/{out_bill_no}");
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/fund-app/mch-transfer/transfer-bills/transfer-bill-no/{transfer_bill_no}`
  /// — query a transfer bill by WeChat bill number.
  pub async fn transfer_bill_query_by_no(&self, transfer_bill_no: &str) -> Result<TransferBillQueryResponse> {
    if transfer_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("transfer_bill_no must not be empty"));
    }
    let path = format!("/v3/fund-app/mch-transfer/transfer-bills/transfer-bill-no/{transfer_bill_no}");
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  // ------------------------------------------------------------------
  // Transfer electronic receipts (转账电子回单)
  // ------------------------------------------------------------------

  /// `POST /v3/transfer/bill-receipt` — apply for a batch transfer receipt.
  pub async fn transfer_receipt(&self, out_batch_no: &str) -> Result<TransferReceiptResponse> {
    if out_batch_no.trim().is_empty() {
      return Err(Error::invalid_param("out_batch_no must not be empty"));
    }
    let body = serde_json::to_value(TransferReceiptRequest {
      out_batch_no: out_batch_no.to_string(),
    })?;
    let resp = self.post("/v3/transfer/bill-receipt", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/transfer/bill-receipt/{out_batch_no}` — query a batch receipt.
  pub async fn transfer_receipt_query(&self, out_batch_no: &str) -> Result<TransferReceiptResponse> {
    if out_batch_no.trim().is_empty() {
      return Err(Error::invalid_param("out_batch_no must not be empty"));
    }
    let path = format!("/v3/transfer/bill-receipt/{out_batch_no}");
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v3/transfer-detail/electronic-receipts` — apply for a detail
  /// transfer receipt.
  pub async fn transfer_detail_receipt(
    &self,
    request: &TransferDetailReceiptRequest,
  ) -> Result<TransferReceiptResponse> {
    if request.out_batch_no.trim().is_empty() {
      return Err(Error::invalid_param("out_batch_no must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let resp = self.post("/v3/transfer-detail/electronic-receipts", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v3/transfer-detail/electronic-receipts` — query a detail receipt
  /// application result.
  pub async fn transfer_detail_receipt_query(
    &self,
    request: &TransferDetailReceiptRequest,
  ) -> Result<TransferReceiptResponse> {
    let mut parts = vec![format!(
      "accept_type={}",
      urlencoding_encode(&request.accept_type)
    )];
    parts.push(format!(
      "out_batch_no={}",
      urlencoding_encode(&request.out_batch_no)
    ));
    if let Some(out_detail_no) = &request.out_detail_no {
      parts.push(format!("out_detail_no={}", urlencoding_encode(out_detail_no)));
    }
    let path = format!("/v3/transfer-detail/electronic-receipts?{}", parts.join("&"));
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  // ------------------------------------------------------------------
  // Business APIs
  // ------------------------------------------------------------------

  /// Build the JSAPI prepay request body.
  fn jsapi_body(&self, request: &CreatePaymentRequest, openid: &str, notify_url: &str) -> Value {
    let mut body = json!({
      "appid": self.config.app_id,
      "mchid": self.config.mch_id,
      "description": request.subject,
      "out_trade_no": request.out_trade_no,
      "notify_url": notify_url,
      "amount": { "total": request.amount.cents(), "currency": "CNY" },
      "payer": { "openid": openid },
    });
    if let Some(attach) = &request.attach {
      body["attach"] = json!(attach);
    }
    if let Some(timeout) = &request.timeout_express {
      body["time_expire"] = json!(timeout);
    }
    merge_extra(&mut body, request.extra.as_ref());
    body
  }

  /// Build the Native prepay request body.
  fn native_body(&self, request: &CreatePaymentRequest, notify_url: &str) -> Value {
    let mut body = json!({
      "appid": self.config.app_id,
      "mchid": self.config.mch_id,
      "description": request.subject,
      "out_trade_no": request.out_trade_no,
      "notify_url": notify_url,
      "amount": { "total": request.amount.cents(), "currency": "CNY" },
    });
    if let Some(attach) = &request.attach {
      body["attach"] = json!(attach);
    }
    if let Some(timeout) = &request.timeout_express {
      body["time_expire"] = json!(timeout);
    }
    merge_extra(&mut body, request.extra.as_ref());
    body
  }

  /// Build the H5 prepay request body.
  fn h5_body(&self, request: &CreatePaymentRequest, notify_url: &str) -> Value {
    let mut body = json!({
      "appid": self.config.app_id,
      "mchid": self.config.mch_id,
      "description": request.subject,
      "out_trade_no": request.out_trade_no,
      "notify_url": notify_url,
      "amount": { "total": request.amount.cents(), "currency": "CNY" },
      "scene_info": { "payer_client_ip": "127.0.0.1" },
    });
    if let Some(attach) = &request.attach {
      body["attach"] = json!(attach);
    }
    if let Some(timeout) = &request.timeout_express {
      body["time_expire"] = json!(timeout);
    }
    merge_extra(&mut body, request.extra.as_ref());
    body
  }

  /// Build the App prepay request body.
  fn app_body(&self, request: &CreatePaymentRequest, notify_url: &str) -> Value {
    let mut body = json!({
      "appid": self.config.app_id,
      "mchid": self.config.mch_id,
      "description": request.subject,
      "out_trade_no": request.out_trade_no,
      "notify_url": notify_url,
      "amount": { "total": request.amount.cents(), "currency": "CNY" },
    });
    if let Some(attach) = &request.attach {
      body["attach"] = json!(attach);
    }
    if let Some(timeout) = &request.timeout_express {
      body["time_expire"] = json!(timeout);
    }
    merge_extra(&mut body, request.extra.as_ref());
    body
  }

  // ------------------------------------------------------------------
  // Notify handling
  // ------------------------------------------------------------------

  /// Verify the notification signature headers against the raw body.
  pub fn verify_notify_signature(&self, request: &NotifyRequest) -> Result<()> {
    if !self.config.verify_response {
      return Ok(());
    }
    let headers = SignatureHeaders {
      timestamp: request
        .header("Wechatpay-Timestamp")
        .unwrap_or_default()
        .to_string(),
      nonce: request.header("Wechatpay-Nonce").unwrap_or_default().to_string(),
      signature: request
        .header("Wechatpay-Signature")
        .unwrap_or_default()
        .to_string(),
      serial: request.header("Wechatpay-Serial").unwrap_or_default().to_string(),
      signature_type: request
        .header("Wechatpay-Signature-Type")
        .unwrap_or_default()
        .to_string(),
    };
    let body = std::str::from_utf8(&request.body)
      .map_err(|_| Error::signature("wechat notification body is not valid UTF-8"))?;
    self.verify_signed_message(&headers, body)
  }

  /// Verify the notification signature and parse the outer envelope.
  ///
  /// The encrypted `resource` is left untouched; decrypt it with one of the
  /// `decrypt_notify_*` helpers or [`WechatNotify::decrypt_to`].
  pub fn parse_notify(&self, request: &NotifyRequest) -> Result<WechatNotify> {
    self.verify_notify_signature(request)?;
    let notify: WechatNotify = serde_json::from_slice(&request.body)?;
    Ok(notify)
  }

  /// Decrypt a payment notification (`TRANSACTION.SUCCESS`).
  pub fn decrypt_notify_pay(&self, notify: &WechatNotify) -> Result<DecryptPayResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a service-provider payment notification.
  pub fn decrypt_notify_partner_pay(&self, notify: &WechatNotify) -> Result<DecryptPartnerPayResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a refund notification (`REFUND.*`).
  pub fn decrypt_notify_refund(&self, notify: &WechatNotify) -> Result<DecryptRefundResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a service-provider refund notification.
  pub fn decrypt_notify_partner_refund(&self, notify: &WechatNotify) -> Result<DecryptPartnerRefundResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a combine-transaction notification.
  pub fn decrypt_notify_combine(&self, notify: &WechatNotify) -> Result<DecryptCombineResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a pay-score order confirmation notification.
  pub fn decrypt_notify_score(&self, notify: &WechatNotify) -> Result<DecryptScoreResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a pay-score permission notification.
  pub fn decrypt_notify_score_permission(
    &self,
    notify: &WechatNotify,
  ) -> Result<DecryptScorePermissionResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a profit-sharing / return notification.
  pub fn decrypt_notify_profit_share(&self, notify: &WechatNotify) -> Result<DecryptProfitShareResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a busi-favor coupon event notification.
  pub fn decrypt_notify_busifavor(&self, notify: &WechatNotify) -> Result<DecryptBusifavorResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a parking entry state notification.
  pub fn decrypt_notify_parking_in(&self, notify: &WechatNotify) -> Result<DecryptParkingInResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a parking payment result notification.
  pub fn decrypt_notify_parking_pay(&self, notify: &WechatNotify) -> Result<DecryptParkingPayResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a coupon-use notification.
  pub fn decrypt_notify_coupon_use(&self, notify: &WechatNotify) -> Result<DecryptCouponResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt an invoice title filled notification.
  pub fn decrypt_notify_invoice_title(&self, notify: &WechatNotify) -> Result<DecryptInvoiceTitleResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt an invoice notification (void / issued / reversed / inserted).
  pub fn decrypt_notify_invoice(&self, notify: &WechatNotify) -> Result<DecryptInvoiceResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a sub-merchant violation record notification.
  pub fn decrypt_notify_violation(&self, notify: &WechatNotify) -> Result<DecryptViolationResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a transfer batch notification.
  pub fn decrypt_notify_transfer_batch(&self, notify: &WechatNotify) -> Result<DecryptTransferBatchResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a new-version merchant transfer bill notification.
  pub fn decrypt_notify_transfer_bills(&self, notify: &WechatNotify) -> Result<DecryptTransferBillsResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Decrypt a consumer complaint notification.
  pub fn decrypt_notify_complaint(&self, notify: &WechatNotify) -> Result<DecryptComplaintResult> {
    notify.decrypt_to(self.config.api_v3_key_bytes())
  }

  /// Verify and decrypt a WeChat Pay v3 notification into a unified event.
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    self.verify_notify_signature(request)?;
    let body: Value = serde_json::from_slice(&request.body)?;
    let event_type = body
      .get("event_type")
      .and_then(Value::as_str)
      .unwrap_or_default()
      .to_string();
    let resource: NotifyResource = serde_json::from_value(
      body
        .get("resource")
        .cloned()
        .ok_or_else(|| Error::UnexpectedResponse("wechat notification missing resource".to_string()))?,
    )?;
    let plaintext = decrypt_notify_resource(self.config.api_v3_key_bytes(), &resource)?;
    let decrypted: Value = serde_json::from_slice(&plaintext)?;

    let trade_state = decrypted
      .get("trade_state")
      .and_then(Value::as_str)
      .map(str::to_string);
    let refund_status = decrypted
      .get("refund_status")
      .and_then(Value::as_str)
      .map(str::to_string);
    let state = match (trade_state.as_deref(), refund_status.as_deref()) {
      (Some("SUCCESS"), _) => TradeState::Paid,
      (Some("NOTPAY" | "USERPAYING"), _) => TradeState::Pending,
      (Some("CLOSED" | "REVOKED" | "PAYERROR"), _) => TradeState::Closed,
      (Some("REFUND"), _) | (None, Some("SUCCESS")) => TradeState::Refunded,
      (Some(other), _) => TradeState::Unknown(other.to_string()),
      (None, Some(_)) => TradeState::Pending,
      (None, None) => TradeState::Unknown(event_type.clone()),
    };
    let out_trade_no = decrypted
      .get("out_trade_no")
      .and_then(Value::as_str)
      .unwrap_or_default()
      .to_string();
    let trade_no = decrypted
      .get("transaction_id")
      .or_else(|| decrypted.get("refund_id"))
      .and_then(Value::as_str)
      .map(str::to_string);
    let total_amount = decrypted
      .get("amount")
      .and_then(|amount| amount.get("total"))
      .and_then(Value::as_i64)
      .map(Amount::from_cents);

    Ok(NotifyEvent {
      channel: "wechat".to_string(),
      event_type,
      out_trade_no,
      trade_no,
      state,
      total_amount,
      notify_id: body.get("id").and_then(Value::as_str).map(str::to_string),
      raw: decrypted,
    })
  }
}

fn merge_extra(body: &mut Value, extra: Option<&Value>) {
  if let (Some(Value::Object(extra_map)), Value::Object(body_map)) = (extra, body) {
    for (key, value) in extra_map {
      body_map.insert(key.clone(), value.clone());
    }
  }
}

fn random_nonce() -> String {
  const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
  let mut rng = rand::rng();
  (0..32)
    .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
    .collect()
}

fn truncate(s: &str, max: usize) -> String {
  if s.chars().count() <= max {
    s.to_string()
  } else {
    let prefix: String = s.chars().take(max).collect();
    format!("{prefix}...")
  }
}

fn map_trade_state(state: &str) -> TradeState {
  match state {
    "SUCCESS" => TradeState::Paid,
    "NOTPAY" | "USERPAYING" => TradeState::Pending,
    "CLOSED" | "REVOKED" | "PAYERROR" => TradeState::Closed,
    "REFUND" => TradeState::Refunded,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_state(state: &str) -> RefundState {
  match state {
    "SUCCESS" => RefundState::Success,
    "PROCESSING" => RefundState::Processing,
    "CLOSED" | "ABNORMAL" => RefundState::Failed,
    other => RefundState::Unknown(other.to_string()),
  }
}

#[async_trait]
impl PaymentChannel for WechatClient {
  fn name(&self) -> &'static str {
    "wechat"
  }

  async fn create_payment(&self, request: &CreatePaymentRequest) -> Result<CreatePaymentResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.subject.trim().is_empty() {
      return Err(Error::invalid_param("subject must not be empty"));
    }
    if request.amount.cents() <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let notify_url = request
      .notify_url
      .clone()
      .or_else(|| self.config.notify_url.clone())
      .ok_or_else(|| Error::invalid_param("notify_url is required for wechat payments"))?;

    match &request.scene {
      PaymentScene::Native => {
        let body = self.native_body(request, &notify_url);
        let resp = self.post("/v3/pay/transactions/native", body).await?;
        let code_url = resp
          .get("code_url")
          .and_then(Value::as_str)
          .filter(|s| !s.is_empty())
          .ok_or_else(|| Error::UnexpectedResponse("wechat native response missing code_url".to_string()))?
          .to_string();
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::QrCode { code_url },
          raw: Some(resp),
        })
      }
      PaymentScene::Jsapi { openid } => {
        let body = self.jsapi_body(request, openid, &notify_url);
        let resp = self.post("/v3/pay/transactions/jsapi", body).await?;
        let prepay_id = resp
          .get("prepay_id")
          .and_then(Value::as_str)
          .filter(|s| !s.is_empty())
          .ok_or_else(|| Error::UnexpectedResponse("wechat jsapi response missing prepay_id".to_string()))?
          .to_string();
        let timestamp = Utc::now().timestamp();
        let nonce = random_nonce();
        let params = jsapi_pay_params(
          &self.config.signer,
          &self.config.app_id,
          &prepay_id,
          timestamp,
          &nonce,
        )?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams {
            params: serde_json::to_value(params)?,
          },
          raw: Some(resp),
        })
      }
      PaymentScene::App => {
        let body = self.app_body(request, &notify_url);
        let resp = self.post("/v3/pay/transactions/app", body).await?;
        let prepay_id = resp
          .get("prepay_id")
          .and_then(Value::as_str)
          .filter(|s| !s.is_empty())
          .ok_or_else(|| Error::UnexpectedResponse("wechat app response missing prepay_id".to_string()))?
          .to_string();
        let timestamp = Utc::now().timestamp();
        let nonce = random_nonce();
        let params = app_pay_params(
          &self.config.signer,
          &self.config.app_id,
          &self.config.mch_id,
          &prepay_id,
          timestamp,
          &nonce,
        )?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams {
            params: serde_json::to_value(params)?,
          },
          raw: Some(resp),
        })
      }
      PaymentScene::H5 => {
        let body = self.h5_body(request, &notify_url);
        let resp = self.post("/v3/pay/transactions/h5", body).await?;
        let h5_url = resp
          .get("h5_url")
          .and_then(Value::as_str)
          .filter(|s| !s.is_empty())
          .ok_or_else(|| Error::UnexpectedResponse("wechat h5 response missing h5_url".to_string()))?
          .to_string();
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::RedirectUrl { url: h5_url },
          raw: Some(resp),
        })
      }
      PaymentScene::Page => Err(Error::invalid_param(
        "wechat pay v3 does not support desktop page payment; use Native or H5",
      )),
    }
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    let path = if let Some(trade_no) = &request.trade_no {
      format!(
        "/v3/pay/transactions/id/{trade_no}?mchid={}",
        urlencoding_encode(&self.config.mch_id)
      )
    } else if let Some(out_trade_no) = &request.out_trade_no {
      format!(
        "/v3/pay/transactions/out-trade-no/{out_trade_no}?mchid={}",
        urlencoding_encode(&self.config.mch_id)
      )
    } else {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    };
    let resp = self.get(&path).await?;
    let trade_state = resp
      .get("trade_state")
      .and_then(Value::as_str)
      .unwrap_or_default();
    let total_amount = resp
      .get("amount")
      .and_then(|a| a.get("total"))
      .and_then(Value::as_i64)
      .map(Amount::from_cents);
    let payer = resp
      .get("payer")
      .and_then(|p| p.get("openid"))
      .and_then(Value::as_str)
      .map(str::to_string);
    let raw = resp.clone();
    Ok(PaymentQueryResponse {
      out_trade_no: resp
        .get("out_trade_no")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string(),
      trade_no: resp
        .get("transaction_id")
        .and_then(Value::as_str)
        .map(str::to_string),
      state: map_trade_state(trade_state),
      total_amount,
      payer,
      paid_at: resp
        .get("success_time")
        .and_then(Value::as_str)
        .map(str::to_string),
      raw: Some(raw),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let path = format!("/v3/pay/transactions/out-trade-no/{}/close", request.out_trade_no);
    let body = json!({ "mchid": self.config.mch_id });
    self.post(&path, body).await?;
    Ok(())
  }

  async fn refund(&self, request: &RefundRequest) -> Result<RefundResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    if request.refund_amount.cents() <= 0 {
      return Err(Error::invalid_param("refund_amount must be positive"));
    }
    let total = request
      .total_amount
      .ok_or_else(|| Error::invalid_param("total_amount is required for wechat refunds"))?;
    let mut body = json!({
      "out_trade_no": request.out_trade_no,
      "out_refund_no": request.out_refund_no,
      "amount": {
        "refund": request.refund_amount.cents(),
        "total": total.cents(),
        "currency": "CNY",
      },
    });
    if let Some(reason) = &request.reason {
      body["reason"] = json!(reason);
    }
    if let Some(notify_url) = request
      .notify_url
      .clone()
      .or_else(|| self.config.notify_url.clone())
    {
      body["notify_url"] = json!(notify_url);
    }
    merge_extra(&mut body, request.extra.as_ref());
    let resp = self.post("/v3/refund/domestic/refunds", body).await?;
    let status = resp.get("status").and_then(Value::as_str).unwrap_or("PROCESSING");
    let refund_amount = resp
      .get("amount")
      .and_then(|a| a.get("refund"))
      .and_then(Value::as_i64)
      .map_or(request.refund_amount, Amount::from_cents);
    Ok(RefundResponse {
      out_trade_no: resp
        .get("out_trade_no")
        .and_then(Value::as_str)
        .unwrap_or(&request.out_trade_no)
        .to_string(),
      out_refund_no: resp
        .get("out_refund_no")
        .and_then(Value::as_str)
        .unwrap_or(&request.out_refund_no)
        .to_string(),
      refund_id: resp.get("refund_id").and_then(Value::as_str).map(str::to_string),
      state: map_refund_state(status),
      refund_amount,
      raw: Some(resp),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let path = format!("/v3/refund/domestic/refunds/{}", request.out_refund_no);
    let resp = self.get(&path).await?;
    let status = resp.get("status").and_then(Value::as_str).unwrap_or("PROCESSING");
    let refund_amount = resp
      .get("amount")
      .and_then(|a| a.get("refund"))
      .and_then(Value::as_i64)
      .map(Amount::from_cents);
    Ok(RefundQueryResponse {
      out_trade_no: resp
        .get("out_trade_no")
        .and_then(Value::as_str)
        .unwrap_or(&request.out_trade_no)
        .to_string(),
      out_refund_no: resp
        .get("out_refund_no")
        .and_then(Value::as_str)
        .unwrap_or(&request.out_refund_no)
        .to_string(),
      refund_id: resp.get("refund_id").and_then(Value::as_str).map(str::to_string),
      state: map_refund_state(status),
      refund_amount,
      raw: Some(resp),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    WechatClient::verify_notify(self, request)
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::wechat_v3(true, "成功")
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    let mut ack = NotifyAck::wechat_v3(false, reason);
    ack.status = 500;
    ack
  }
}

/// Minimal percent-encoding for query parameter values.
fn urlencoding_encode(value: &str) -> String {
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

/// Encode the optional query fields of [`BillQuery`] into `?a=b&c=d` (empty
/// string when all fields are absent).
fn query_string(query: &BillQuery) -> String {
  let mut parts: Vec<String> = Vec::new();
  if let Some(bill_date) = &query.bill_date {
    parts.push(format!("bill_date={}", urlencoding_encode(bill_date)));
  }
  if let Some(bill_type) = &query.bill_type {
    parts.push(format!("bill_type={}", urlencoding_encode(bill_type)));
  }
  if let Some(tar_type) = &query.tar_type {
    parts.push(format!("tar_type={}", urlencoding_encode(tar_type)));
  }
  if let Some(account_type) = &query.account_type {
    parts.push(format!("account_type={}", urlencoding_encode(account_type)));
  }
  if parts.is_empty() {
    String::new()
  } else {
    format!("?{}", parts.join("&"))
  }
}

/// Map a WeChat transfer state string to the unified [`TransferState`].
fn map_transfer_state(state: &str) -> TransferState {
  match state {
    "ACCEPTED" => TransferState::Accepted,
    "TRANSFERING" | "PROCESSING" => TransferState::Processing,
    "SUCCESS" => TransferState::Success,
    "FAIL" | "CANCELLED" | "CANCELING" => TransferState::Failed,
    other => TransferState::Unknown(other.to_string()),
  }
}

/// Map a WeChat profit-sharing state to the unified [`SettleState`].
fn map_settle_state(state: &str) -> SettleState {
  match state {
    "FINISHED" => SettleState::Finished,
    "PROCESSING" => SettleState::Processing,
    "CLOSED" | "FAIL" => SettleState::Failed,
    other => SettleState::Unknown(other.to_string()),
  }
}

#[async_trait]
impl SettlementChannel for WechatClient {
  fn name(&self) -> &'static str {
    "wechat"
  }

  async fn settle(&self, request: &SettleRequest) -> Result<SettleResponse> {
    if request.trade_no.trim().is_empty() {
      return Err(Error::invalid_param("trade_no must not be empty"));
    }
    if request.out_settle_no.trim().is_empty() {
      return Err(Error::invalid_param("out_settle_no must not be empty"));
    }
    if request.receivers.is_empty() {
      return Err(Error::invalid_param("receivers must not be empty"));
    }
    let receivers = request
      .receivers
      .iter()
      .map(|receiver| ProfitSharingReceiver {
        receiver_type: receiver.account_type.clone(),
        account: receiver.account.clone(),
        amount: receiver.amount.cents(),
        description: receiver.description.clone().unwrap_or_default(),
      })
      .collect();
    let order = ProfitSharingOrderRequest {
      appid: self.config.app_id.clone(),
      transaction_id: request.trade_no.clone(),
      out_order_no: request.out_settle_no.clone(),
      receivers,
      unfreeze_unsplit: request.unfreeze_unsplit,
    };
    let resp = self.profit_sharing_order(&order).await?;
    Ok(SettleResponse {
      out_settle_no: resp.out_order_no.clone(),
      settle_id: Some(resp.order_id.clone()),
      state: map_settle_state(&resp.state),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_settle(&self, request: &QuerySettleRequest) -> Result<SettleQueryResponse> {
    let trade_no = request
      .trade_no
      .clone()
      .ok_or_else(|| Error::invalid_param("trade_no is required for wechat profit-sharing queries"))?;
    let resp = self
      .profit_sharing_query(&request.out_settle_no, &trade_no)
      .await?;
    Ok(SettleQueryResponse {
      out_settle_no: resp.out_order_no.clone(),
      settle_id: Some(resp.order_id.clone()),
      state: map_settle_state(&resp.state),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn transfer(&self, request: &TransferRequest) -> Result<TransferResponse> {
    if request.out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    if request.amount.cents() <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let notify_url = request
      .notify_url
      .clone()
      .or_else(|| self.config.notify_url.clone())
      .ok_or_else(|| Error::invalid_param("notify_url is required for wechat transfers"))?;
    let (openid, user_name) = match &request.payee {
      TransferPayee::OpenId { openid, name } => (openid.clone(), name.clone()),
      _ => {
        return Err(Error::invalid_param(
          "wechat transfers require a TransferPayee::OpenId payee",
        ));
      }
    };
    let bill = TransferBillRequest {
      appid: self.config.app_id.clone(),
      out_bill_no: request.out_bill_no.clone(),
      transfer_scene_id: "1000".to_string(),
      openid,
      transfer_amount: request.amount.cents(),
      transfer_remark: request.description.clone(),
      notify_url,
      user_name,
      transfer_scene_report_infos: None,
    };
    let resp = self.transfer_bill(&bill).await?;
    Ok(TransferResponse {
      out_bill_no: resp.out_bill_no.clone(),
      bill_id: Some(resp.transfer_bill_no.clone()),
      state: map_transfer_state(&resp.state),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_transfer(&self, request: &QueryTransferRequest) -> Result<TransferQueryResponse> {
    if request.out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    let resp = self.transfer_bill_query(&request.out_bill_no).await?;
    Ok(TransferQueryResponse {
      out_bill_no: resp.out_bill_no.clone(),
      bill_id: Some(resp.transfer_bill_no.clone()),
      state: map_transfer_state(&resp.state),
      amount: Some(Amount::from_cents(resp.transfer_amount)),
      raw: serde_json::to_value(&resp).ok(),
    })
  }
}

#[async_trait]
impl BillChannel for WechatClient {
  fn name(&self) -> &'static str {
    "wechat"
  }

  async fn apply_bill(&self, request: &BillRequest) -> Result<BillResponse> {
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let query = BillQuery {
      bill_date: Some(request.bill_date.clone()),
      bill_type: None,
      tar_type: Some("GZIP".to_string()),
      account_type: request.account_type.clone(),
    };
    let resp = match &request.bill_type {
      BillType::Trade => self.trade_bill(&query).await?,
      BillType::FundFlow => self.fund_flow_bill(&query).await?,
      BillType::ProfitShare => self.profit_sharing_bill(&query).await?,
      BillType::Other(other) => {
        return Err(Error::invalid_param(format!(
          "unsupported wechat bill type: {other} (use trade, fund_flow or profit_share)"
        )));
      }
    };
    if resp.download_url.is_empty() {
      return Err(Error::UnexpectedResponse(
        "wechat bill response missing download_url".to_string(),
      ));
    }
    Ok(BillResponse {
      download_url: resp.download_url.clone(),
      hash_type: (!resp.hash_type.is_empty()).then(|| resp.hash_type.clone()),
      hash_value: (!resp.hash_value.is_empty()).then(|| resp.hash_value.clone()),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    WechatClient::download_bill(self, download_url).await
  }
}
