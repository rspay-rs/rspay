//! Douyin Pay client.

use async_trait::async_trait;
use chrono::Utc;
use rand::RngExt;
use rspay_core::{
  Amount, BillChannel, BillRequest, BillResponse, BillType, ChannelError, ClosePaymentRequest,
  CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient, HttpRequest, NotifyAck, NotifyEvent,
  NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse, PaymentScene, QueryPaymentRequest,
  QueryRefundRequest, QuerySettleRequest, QueryTransferRequest, RefundQueryResponse, RefundRequest,
  RefundResponse, RefundState, Result, SettleQueryResponse, SettleRequest, SettleResponse, SettleState,
  SettlementChannel, TradeState, TransferPayee, TransferQueryResponse, TransferRequest, TransferResponse,
  TransferState,
};
use serde_json::{Value, json};

use crate::config::DouyinConfig;
use crate::models::{
  AmountInfo, BillResponse as DouyinBillResponse, DecryptPayResult, DecryptProfitDynamic,
  DecryptProfitResult, DecryptRefundResult, DecryptTransferResult, DouyinNotify, OrderQueryResponse, Payer,
  PrepayResponse, ProfitBalanceResponse, ProfitOrderRequest, ProfitOrderResponse, ProfitReceiverInfoRequest,
  ProfitReceiverInfoResponse, ProfitReceiverRequest, ProfitReturnRequest, ProfitReturnResponse,
  RefundAmountInfo, RefundResponse as DouyinRefundResponse, TransferBillRequest, TransferBillResponse,
};
use crate::sign::{
  AppPayParams, JsapiPayParams, NotifyResource, SignatureHeaders, app_pay_params, authorization_header,
  decrypt_notify_resource, decrypt_notify_resource_to, jsapi_pay_params, verify_signature,
};

/// Douyin Pay client.
#[derive(Clone)]
pub struct DouyinClient {
  config: DouyinConfig,
  http: HttpClient,
}

impl std::fmt::Debug for DouyinClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("DouyinClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl DouyinClient {
  /// Create a client from configuration.
  pub fn new(config: DouyinConfig) -> Result<Self> {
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
  pub fn config(&self) -> &DouyinConfig {
    &self.config
  }

  // ------------------------------------------------------------------
  // Request plumbing
  // ------------------------------------------------------------------

  /// Send a signed request and return `(parsed_json, headers, raw_text)`.
  async fn request(
    &self,
    method: reqwest::Method,
    path_with_query: &str,
    body: Option<Value>,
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
    let mut headers = vec![
      ("Authorization".to_string(), authorization),
      ("Accept".to_string(), "application/json".to_string()),
      (
        "User-Agent".to_string(),
        format!("rspay/{}", env!("CARGO_PKG_VERSION")),
      ),
      (
        "Request-Id".to_string(),
        format!("{}-{}", random_nonce(), timestamp),
      ),
    ];
    if let Some(serial) = self.config.newest_platform_serial() {
      headers.push(("Douyinpay-Serial".to_string(), serial));
    }
    if !body_text.is_empty() {
      headers.push(("Content-Type".to_string(), "application/json".to_string()));
    }
    let req = HttpRequest {
      method,
      url,
      headers,
      body: if body_text.is_empty() {
        None
      } else {
        Some(body_text.clone().into_bytes())
      },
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
          "invalid douyin response JSON (HTTP {}): {e}: {}",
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
    Ok((parsed, headers, text))
  }

  fn verify_signed_message(&self, headers: &SignatureHeaders, body: &str) -> Result<()> {
    if !headers.is_complete() {
      return Err(Error::signature(
        "douyin response is missing Douyinpay signature headers",
      ));
    }
    if self.config.timestamp_window > 0 {
      let timestamp: i64 = headers
        .timestamp
        .parse()
        .map_err(|_| Error::signature(format!("invalid Douyinpay-Timestamp: {}", headers.timestamp)))?;
      let diff = (Utc::now().timestamp() - timestamp).abs();
      if diff >= self.config.timestamp_window {
        return Err(Error::signature(format!(
          "douyin response timestamp expired: diff={diff}s, window={}s",
          self.config.timestamp_window
        )));
      }
    }
    let verifier = self.config.platform_verifier(&headers.serial).ok_or_else(|| {
      Error::signature(format!(
        "no platform key registered for Douyinpay-Serial {}",
        headers.serial
      ))
    })?;
    verify_signature(&verifier, headers, body)
  }

  async fn post(&self, path: &str, body: Value) -> Result<Value> {
    Ok(self.request(reqwest::Method::POST, path, Some(body)).await?.0)
  }

  async fn get(&self, path: &str) -> Result<Value> {
    Ok(self.request(reqwest::Method::GET, path, None).await?.0)
  }

  /// Send a signed GET and return raw bytes (used for bill downloads).
  async fn get_bytes(&self, path_with_query: &str) -> Result<Vec<u8>> {
    let timestamp = Utc::now().timestamp();
    let nonce = random_nonce();
    let authorization = authorization_header(
      &self.config.signer,
      &self.config.mch_id,
      &self.config.serial_no,
      "GET",
      path_with_query,
      "",
      timestamp,
      &nonce,
    )?;
    let url = format!("{}{}", self.config.base_url, path_with_query);
    let req = HttpRequest {
      method: reqwest::Method::GET,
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
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "douyin request returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    Ok(response.body)
  }

  // ------------------------------------------------------------------
  // Sensitive-field encryption
  // ------------------------------------------------------------------

  /// Encrypt a sensitive string with the newest platform certificate using
  /// RSAES-PKCS1-v1_5, returning base64 ciphertext.
  pub fn encrypt_sensitive(&self, plaintext: &str) -> Result<String> {
    let serial = self
      .config
      .newest_platform_serial()
      .ok_or_else(|| Error::config("no douyin platform certificate registered"))?;
    let verifier = self
      .config
      .platform_verifier(&serial)
      .ok_or_else(|| Error::config(format!("platform certificate {serial} not found")))?;
    verifier.encrypt_pkcs1v15(plaintext.as_bytes())
  }

  /// Decrypt a sensitive string encrypted with the merchant's public key.
  pub fn decrypt_sensitive(&self, ciphertext_b64: &str) -> Result<String> {
    let bytes = self.config.signer.decrypt_pkcs1v15(ciphertext_b64)?;
    String::from_utf8(bytes).map_err(|_| Error::crypto("decrypted sensitive value is not valid UTF-8"))
  }

  // ------------------------------------------------------------------
  // Pay APIs
  // ------------------------------------------------------------------

  /// Resolve the app id from request extras first, then the configuration.
  fn resolve_app_id(&self, extra: Option<&Value>) -> Result<String> {
    extra
      .and_then(|extra| extra.get("appid"))
      .and_then(Value::as_str)
      .map(str::to_string)
      .or_else(|| self.config.app_id.clone())
      .filter(|app_id| !app_id.trim().is_empty())
      .ok_or_else(|| {
        Error::invalid_param("appid is required (set DouyinConfig::app_id or request extra.appid)")
      })
  }

  /// Build the shared order body.
  fn order_body(&self, request: &CreatePaymentRequest, notify_url: &str) -> Result<Value> {
    let appid = self.resolve_app_id(request.extra.as_ref())?;
    let mut body = json!({
      "appid": appid,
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
    Ok(body)
  }

  /// Build the signed parameters for Douyin App SDK payment invocation
  /// (`PaySignOfApp`).
  ///
  /// `app_id` defaults to the configured app id when `None`.
  pub fn pay_sign_of_app(&self, app_id: Option<&str>, prepay_id: &str) -> Result<AppPayParams> {
    if prepay_id.trim().is_empty() {
      return Err(Error::invalid_param("prepay_id must not be empty"));
    }
    let app_id = app_id
      .map(str::to_string)
      .or_else(|| self.config.app_id.clone())
      .filter(|value| !value.trim().is_empty())
      .ok_or_else(|| Error::invalid_param("appid is required (set DouyinConfig::app_id or pass app_id)"))?;
    let timestamp = Utc::now().timestamp();
    let nonce = random_nonce();
    app_pay_params(
      &self.config.signer,
      &app_id,
      &self.config.mch_id,
      prepay_id,
      timestamp,
      &nonce,
    )
  }

  /// Build the signed parameters for Douyin JSAPI / mini-program payment
  /// invocation (`PaySignOfJSAPI`).
  pub fn pay_sign_of_jsapi(&self, app_id: Option<&str>, prepay_id: &str) -> Result<JsapiPayParams> {
    if prepay_id.trim().is_empty() {
      return Err(Error::invalid_param("prepay_id must not be empty"));
    }
    let app_id = app_id
      .map(str::to_string)
      .or_else(|| self.config.app_id.clone())
      .filter(|value| !value.trim().is_empty())
      .ok_or_else(|| Error::invalid_param("appid is required (set DouyinConfig::app_id or pass app_id)"))?;
    let timestamp = Utc::now().timestamp();
    let nonce = random_nonce();
    jsapi_pay_params(&self.config.signer, &app_id, prepay_id, timestamp, &nonce)
  }

  /// `POST /v1/trade/transactions/native` — Native payment.
  pub async fn native_order(
    &self,
    request: &CreatePaymentRequest,
    notify_url: &str,
  ) -> Result<PrepayResponse> {
    let body = self.order_body(request, notify_url)?;
    let resp = self.post("/v1/trade/transactions/native", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v1/trade/transactions/jsapi` — JSAPI payment.
  pub async fn jsapi_order(
    &self,
    request: &CreatePaymentRequest,
    openid: &str,
    notify_url: &str,
  ) -> Result<PrepayResponse> {
    let mut body = self.order_body(request, notify_url)?;
    body["payer"] = json!({ "openid": openid });
    let resp = self.post("/v1/trade/transactions/jsapi", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v1/trade/transactions/app` — App payment.
  pub async fn app_order(&self, request: &CreatePaymentRequest, notify_url: &str) -> Result<PrepayResponse> {
    let body = self.order_body(request, notify_url)?;
    let resp = self.post("/v1/trade/transactions/app", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v1/trade/transactions/h5` — H5 payment.
  pub async fn h5_order(&self, request: &CreatePaymentRequest, notify_url: &str) -> Result<PrepayResponse> {
    let mut body = self.order_body(request, notify_url)?;
    body["scene_info"] = json!({ "payer_client_ip": "127.0.0.1" });
    let resp = self.post("/v1/trade/transactions/h5", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v1/trade/transactions/id/{transaction_id}` — query by Douyin
  /// transaction id.
  pub async fn order_query_by_transaction_id(&self, transaction_id: &str) -> Result<OrderQueryResponse> {
    if transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    let path = format!(
      "/v1/trade/transactions/id/{transaction_id}?mchid={}",
      urlencoding_encode(&self.config.mch_id)
    );
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v1/trade/transactions/out-trade-no/{out_trade_no}` — query by
  /// merchant order number.
  pub async fn order_query_by_out_trade_no(&self, out_trade_no: &str) -> Result<OrderQueryResponse> {
    if out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let path = format!(
      "/v1/trade/transactions/out-trade-no/{out_trade_no}?mchid={}",
      urlencoding_encode(&self.config.mch_id)
    );
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v1/trade/transactions/out-trade-no/{out_trade_no}/close` — close
  /// an unpaid order.
  pub async fn close_order(&self, out_trade_no: &str) -> Result<()> {
    if out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let path = format!("/v1/trade/transactions/out-trade-no/{out_trade_no}/close");
    self.post(&path, json!({ "mchid": self.config.mch_id })).await?;
    Ok(())
  }

  /// `POST /v1/trade/refund/domestic/refunds` — apply for a refund.
  pub async fn refund_order(&self, request: &RefundRequest) -> Result<DouyinRefundResponse> {
    let total = request
      .total_amount
      .ok_or_else(|| Error::invalid_param("total_amount is required for douyin refunds"))?;
    let appid = self.resolve_app_id(request.extra.as_ref())?;
    let mut body = json!({
      "mchid": self.config.mch_id,
      "appid": appid,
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
    let resp = self.post("/v1/trade/refund/domestic/refunds", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v1/trade/refund/domestic/refunds/{out_refund_no}` — query a refund.
  pub async fn refund_query(&self, out_refund_no: &str) -> Result<DouyinRefundResponse> {
    if out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let path = format!(
      "/v1/trade/refund/domestic/refunds/{out_refund_no}?mchid={}",
      urlencoding_encode(&self.config.mch_id)
    );
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  // ------------------------------------------------------------------
  // Bills
  // ------------------------------------------------------------------

  async fn apply_bill(
    &self,
    path: &str,
    bill_date: &str,
    extra_query: &[(&str, &str)],
  ) -> Result<DouyinBillResponse> {
    if bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let mut query = format!(
      "?mchid={}&bill_date={}&tar_type=GZIP",
      urlencoding_encode(&self.config.mch_id),
      urlencoding_encode(bill_date)
    );
    for (key, value) in extra_query {
      query.push('&');
      query.push_str(key);
      query.push('=');
      query.push_str(&urlencoding_encode(value));
    }
    let resp = self.get(&format!("{path}{query}")).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v1/bill/billapply` — apply for a trade bill.
  pub async fn apply_trade_bill(&self, bill_date: &str) -> Result<DouyinBillResponse> {
    self
      .apply_bill("/v1/bill/billapply", bill_date, &[("bill_type", "TRADE")])
      .await
  }

  /// `GET /v1/bill/fundflowbill` — apply for a fund flow bill.
  pub async fn apply_fund_bill(
    &self,
    bill_date: &str,
    account_type: Option<&str>,
  ) -> Result<DouyinBillResponse> {
    let mut extra = Vec::new();
    if let Some(account_type) = account_type {
      extra.push(("account_type", account_type));
    }
    self.apply_bill("/v1/bill/fundflowbill", bill_date, &extra).await
  }

  /// `GET /v1/bill/splitbill` — apply for a profit-sharing bill.
  pub async fn apply_profit_bill(&self, bill_date: &str) -> Result<DouyinBillResponse> {
    self.apply_bill("/v1/bill/splitbill", bill_date, &[]).await
  }

  /// Download a bill file from the URL returned by `apply_*_bill`.
  pub async fn download_bill_file(&self, download_url: &str) -> Result<Vec<u8>> {
    if download_url.trim().is_empty() {
      return Err(Error::invalid_param("download_url must not be empty"));
    }
    let parsed = reqwest::Url::parse(download_url)
      .map_err(|e| Error::invalid_param(format!("invalid download url: {e}")))?;
    if parsed.host_str().is_none() {
      return Err(Error::invalid_param("invalid download url: empty host"));
    }
    let mut path_and_query = parsed.path().to_string();
    if let Some(query) = parsed.query() {
      path_and_query.push('?');
      path_and_query.push_str(query);
    }
    // Douyin signs the path+query with the merchant key; the download host is
    // reachable through the same configured base URL.
    self.get_bytes(&path_and_query).await
  }

  // ------------------------------------------------------------------
  // Profit sharing
  // ------------------------------------------------------------------

  /// `POST /v1/trade/profitsharing/orders` — request profit sharing.
  pub async fn profit_order(&self, request: &ProfitOrderRequest) -> Result<ProfitOrderResponse> {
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
    let resp = self.post("/v1/trade/profitsharing/orders", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v1/trade/profitsharing/orders/{out_order_no}` — query a profit-sharing
  /// order.
  pub async fn profit_query(&self, out_order_no: &str, transaction_id: &str) -> Result<ProfitOrderResponse> {
    if out_order_no.trim().is_empty() || transaction_id.trim().is_empty() {
      return Err(Error::invalid_param(
        "out_order_no and transaction_id must not be empty",
      ));
    }
    let path = format!(
      "/v1/trade/profitsharing/orders/{out_order_no}?mchid={}&transaction_id={}",
      urlencoding_encode(&self.config.mch_id),
      urlencoding_encode(transaction_id)
    );
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v1/trade/profitsharing/return-orders` — request a profit-sharing
  /// rollback.
  pub async fn profit_rollback(&self, request: &ProfitReturnRequest) -> Result<ProfitReturnResponse> {
    if request.order_id.trim().is_empty() || request.out_return_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "order_id and out_return_no must not be empty",
      ));
    }
    if request.amount <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let body = serde_json::to_value(request)?;
    let resp = self.post("/v1/trade/profitsharing/return-orders", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v1/trade/profitsharing/return-orders/{out_return_no}` — query a
  /// profit-sharing rollback.
  pub async fn profit_rollback_query(
    &self,
    out_return_no: &str,
    out_order_no: &str,
  ) -> Result<ProfitReturnResponse> {
    if out_return_no.trim().is_empty() || out_order_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "out_return_no and out_order_no must not be empty",
      ));
    }
    let path = format!(
      "/v1/trade/profitsharing/return-orders/{out_return_no}?mchid={}&out_order_no={}",
      urlencoding_encode(&self.config.mch_id),
      urlencoding_encode(out_order_no)
    );
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v1/trade/profitsharing/finish-orders` — finish (complete) a
  /// profit-sharing order.
  pub async fn profit_complete(
    &self,
    transaction_id: &str,
    out_order_no: &str,
    description: &str,
  ) -> Result<ProfitOrderResponse> {
    if transaction_id.trim().is_empty() || out_order_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "transaction_id and out_order_no must not be empty",
      ));
    }
    let mut body = json!({
      "mchid": self.config.mch_id,
      "transaction_id": transaction_id,
      "out_order_no": out_order_no,
      "description": description,
    });
    if let Some(url) = &self.config.notify_url {
      body["notify_url"] = json!(url);
    }
    let resp = self.post("/v1/trade/profitsharing/finish-orders", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v1/trade/profitsharing/order/{transaction_id}/amounts` — query the
  /// remaining unsplit amount.
  pub async fn profit_balance_query(&self, transaction_id: &str) -> Result<ProfitBalanceResponse> {
    if transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    let path = format!(
      "/v1/trade/profitsharing/order/{transaction_id}/amounts?mchid={}",
      urlencoding_encode(&self.config.mch_id)
    );
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v1/trade/profitsharing/receivers/add` — add a profit-sharing
  /// receiver.
  pub async fn profit_receiver_add(
    &self,
    request: &ProfitReceiverInfoRequest,
  ) -> Result<ProfitReceiverInfoResponse> {
    let body = serde_json::to_value(request)?;
    let resp = self.post("/v1/trade/profitsharing/receivers/add", body).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `POST /v1/trade/profitsharing/receivers/delete` — delete a profit-sharing
  /// receiver.
  pub async fn profit_receiver_delete(
    &self,
    request: &ProfitReceiverInfoRequest,
  ) -> Result<ProfitReceiverInfoResponse> {
    let body = serde_json::to_value(request)?;
    let resp = self
      .post("/v1/trade/profitsharing/receivers/delete", body)
      .await?;
    Ok(serde_json::from_value(resp)?)
  }

  // ------------------------------------------------------------------
  // Merchant transfer
  // ------------------------------------------------------------------

  /// `POST /v1/fund_trade/mch-transfer/transfer-bills` — initiate a transfer.
  pub async fn transfer_bill(&self, request: &TransferBillRequest) -> Result<TransferBillResponse> {
    if request.out_bill_no.trim().is_empty() || request.openid.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no and openid must not be empty"));
    }
    if request.transfer_amount <= 0 {
      return Err(Error::invalid_param("transfer_amount must be positive"));
    }
    let body = serde_json::to_value(request)?;
    let resp = self
      .post("/v1/fund_trade/mch-transfer/transfer-bills", body)
      .await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v1/fund_trade/mch-transfer/transfer-bills/out-bill-no/{out_bill_no}`
  /// — query a transfer by merchant bill number.
  pub async fn transfer_query_by_out_bill_no(&self, out_bill_no: &str) -> Result<TransferBillResponse> {
    if out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    let path = format!("/v1/fund_trade/mch-transfer/transfer-bills/out-bill-no/{out_bill_no}");
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
  }

  /// `GET /v1/fund_trade/mch-transfer/transfer-bills/transfer-bill-no/{transfer_bill_no}`
  /// — query a transfer by Douyin bill number.
  pub async fn transfer_query_by_transfer_bill_no(
    &self,
    transfer_bill_no: &str,
  ) -> Result<TransferBillResponse> {
    if transfer_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("transfer_bill_no must not be empty"));
    }
    let path = format!("/v1/fund_trade/mch-transfer/transfer-bills/transfer-bill-no/{transfer_bill_no}");
    let resp = self.get(&path).await?;
    Ok(serde_json::from_value(resp)?)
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
        .header("Douyinpay-Timestamp")
        .unwrap_or_default()
        .to_string(),
      nonce: request.header("Douyinpay-Nonce").unwrap_or_default().to_string(),
      signature: request
        .header("Douyinpay-Signature")
        .unwrap_or_default()
        .to_string(),
      serial: request.header("Douyinpay-Serial").unwrap_or_default().to_string(),
    };
    let body = std::str::from_utf8(&request.body)
      .map_err(|_| Error::signature("douyin notification body is not valid UTF-8"))?;
    self.verify_signed_message(&headers, body)
  }

  /// Verify the notification signature and parse the outer envelope.
  ///
  /// The encrypted `resource` is left untouched; use one of the
  /// `decrypt_notify_*` helpers to decrypt it into a typed payload.
  pub fn parse_notify(&self, request: &NotifyRequest) -> Result<DouyinNotify> {
    self.verify_notify_signature(request)?;
    let notify: DouyinNotify = serde_json::from_slice(&request.body)?;
    Ok(notify)
  }

  /// Decrypt a payment success notification (`event_type = TRANSACTION.SUCCESS`).
  pub fn decrypt_notify_pay(&self, notify: &DouyinNotify) -> Result<DecryptPayResult> {
    decrypt_notify_resource_to(self.config.api_key_bytes(), &notify.resource)
  }

  /// Decrypt a refund notification (`event_type = REFUND.*`).
  pub fn decrypt_notify_refund(&self, notify: &DouyinNotify) -> Result<DecryptRefundResult> {
    decrypt_notify_resource_to(self.config.api_key_bytes(), &notify.resource)
  }

  /// Decrypt a profit-sharing result notification (`event_type = ASYNC_SPLIT.FINISH`).
  pub fn decrypt_notify_profit_result(&self, notify: &DouyinNotify) -> Result<DecryptProfitResult> {
    decrypt_notify_resource_to(self.config.api_key_bytes(), &notify.resource)
  }

  /// Decrypt a profit-sharing dynamic notification (`event_type = SPLIT.SUCCESS`).
  pub fn decrypt_notify_profit_dynamic(&self, notify: &DouyinNotify) -> Result<DecryptProfitDynamic> {
    decrypt_notify_resource_to(self.config.api_key_bytes(), &notify.resource)
  }

  /// Decrypt a transfer result notification (`event_type = TRANSFER.SUCCESS`).
  pub fn decrypt_notify_transfer(&self, notify: &DouyinNotify) -> Result<DecryptTransferResult> {
    decrypt_notify_resource_to(self.config.api_key_bytes(), &notify.resource)
  }

  /// Verify and decrypt a Douyin Pay notification into a unified event.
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
        .ok_or_else(|| Error::UnexpectedResponse("douyin notification missing resource".to_string()))?,
    )?;
    let plaintext = decrypt_notify_resource(self.config.api_key_bytes(), &resource)?;
    let decrypted: Value = serde_json::from_slice(&plaintext)?;

    let trade_state = decrypted.get("trade_state").and_then(Value::as_str);
    let refund_status = decrypted.get("refund_status").and_then(Value::as_str);
    let transfer_state = decrypted.get("state").and_then(Value::as_str);
    let state = if let Some(trade_state) = trade_state {
      map_trade_state(trade_state)
    } else if let Some(refund_status) = refund_status {
      map_refund_state(refund_status)
    } else if event_type.starts_with("TRANSFER") {
      map_transfer_state(transfer_state.unwrap_or_default())
    } else {
      TradeState::Unknown(event_type.clone())
    };

    let out_trade_no = decrypted
      .get("out_trade_no")
      .or_else(|| decrypted.get("out_bill_no"))
      .and_then(Value::as_str)
      .unwrap_or_default()
      .to_string();
    let trade_no = decrypted
      .get("transaction_id")
      .or_else(|| decrypted.get("refund_id"))
      .or_else(|| decrypted.get("transfer_bill_no"))
      .and_then(Value::as_str)
      .map(str::to_string);
    let total_amount = decrypted
      .get("amount")
      .and_then(|amount| amount.get("total"))
      .and_then(Value::as_i64)
      .or_else(|| {
        decrypted
          .get("transfer_amount")
          .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
      })
      .map(Amount::from_cents);

    Ok(NotifyEvent {
      channel: "douyin".to_string(),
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
    "NOTPAY" => TradeState::Pending,
    "CLOSED" | "PAYERROR" => TradeState::Closed,
    "REFUND" => TradeState::Refunded,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_state(state: &str) -> TradeState {
  match state {
    "SUCCESS" => TradeState::Refunded,
    "PROCESSING" => TradeState::Pending,
    "CLOSED" | "ABNORMAL" => TradeState::Closed,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_state_enum(state: &str) -> RefundState {
  match state {
    "SUCCESS" => RefundState::Success,
    "PROCESSING" => RefundState::Processing,
    "CLOSED" | "ABNORMAL" => RefundState::Failed,
    other => RefundState::Unknown(other.to_string()),
  }
}

fn map_transfer_state(state: &str) -> TradeState {
  match state {
    "SUCCESS" => TradeState::Paid,
    "ACCEPTED" | "TRANSFERING" => TradeState::Pending,
    "FAIL" => TradeState::Closed,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_unified_transfer_state(state: &str) -> TransferState {
  match state {
    "ACCEPTED" => TransferState::Accepted,
    "TRANSFERING" | "PROCESSING" => TransferState::Processing,
    "SUCCESS" => TransferState::Success,
    "FAIL" | "CANCELLED" => TransferState::Failed,
    other => TransferState::Unknown(other.to_string()),
  }
}

fn map_settle_state(state: &str) -> SettleState {
  match state {
    "FINISHED" => SettleState::Finished,
    "PROCESSING" => SettleState::Processing,
    "FAIL" | "CLOSED" => SettleState::Failed,
    other => SettleState::Unknown(other.to_string()),
  }
}

fn transfer_amount_cents(value: Option<&Value>) -> Option<Amount> {
  value
    .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
    .map(Amount::from_cents)
}

#[async_trait]
impl PaymentChannel for DouyinClient {
  fn name(&self) -> &'static str {
    "douyin"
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
      .ok_or_else(|| Error::invalid_param("notify_url is required for douyin payments"))?;

    match &request.scene {
      PaymentScene::Native => {
        let resp = self.native_order(request, &notify_url).await?;
        let code_url =
          resp.code_url.clone().filter(|s| !s.is_empty()).ok_or_else(|| {
            Error::UnexpectedResponse("douyin native response missing code_url".to_string())
          })?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::QrCode { code_url },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::Jsapi { openid } => {
        let resp = self.jsapi_order(request, openid, &notify_url).await?;
        let prepay_id =
          resp.prepay_id.clone().filter(|s| !s.is_empty()).ok_or_else(|| {
            Error::UnexpectedResponse("douyin jsapi response missing prepay_id".to_string())
          })?;
        let timestamp = Utc::now().timestamp();
        let nonce = random_nonce();
        let app_id = self.resolve_app_id(request.extra.as_ref())?;
        let params = jsapi_pay_params(&self.config.signer, &app_id, &prepay_id, timestamp, &nonce)?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams {
            params: serde_json::to_value(params)?,
          },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::App => {
        let resp = self.app_order(request, &notify_url).await?;
        let prepay_id = resp
          .prepay_id
          .clone()
          .filter(|s| !s.is_empty())
          .ok_or_else(|| Error::UnexpectedResponse("douyin app response missing prepay_id".to_string()))?;
        let timestamp = Utc::now().timestamp();
        let nonce = random_nonce();
        let app_id = self.resolve_app_id(request.extra.as_ref())?;
        let params = app_pay_params(
          &self.config.signer,
          &app_id,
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
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::H5 => {
        let resp = self.h5_order(request, &notify_url).await?;
        let h5_url = resp
          .h5_url
          .clone()
          .filter(|s| !s.is_empty())
          .ok_or_else(|| Error::UnexpectedResponse("douyin h5 response missing h5_url".to_string()))?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::RedirectUrl { url: h5_url },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::Page => Err(Error::invalid_param(
        "douyin pay does not support desktop page payment; use Native or H5",
      )),
    }
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    let resp = if let Some(trade_no) = &request.trade_no {
      self.order_query_by_transaction_id(trade_no).await?
    } else if let Some(out_trade_no) = &request.out_trade_no {
      self.order_query_by_out_trade_no(out_trade_no).await?
    } else {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    };
    let total_amount = resp.amount.as_ref().map(|a| Amount::from_cents(a.total));
    let payer = resp.payer.as_ref().map(|p| p.openid.clone());
    Ok(PaymentQueryResponse {
      out_trade_no: resp.out_trade_no.clone(),
      trade_no: resp.transaction_id.clone(),
      state: map_trade_state(&resp.trade_state),
      total_amount,
      payer,
      paid_at: resp.success_time.clone(),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    self.close_order(&request.out_trade_no).await
  }

  async fn refund(&self, request: &RefundRequest) -> Result<RefundResponse> {
    if request.out_trade_no.trim().is_empty() || request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "out_trade_no and out_refund_no must not be empty",
      ));
    }
    if request.refund_amount.cents() <= 0 {
      return Err(Error::invalid_param("refund_amount must be positive"));
    }
    let resp = self.refund_order(request).await?;
    let refund_amount = resp
      .amount
      .as_ref()
      .map_or(request.refund_amount, |a| Amount::from_cents(a.refund));
    Ok(RefundResponse {
      out_trade_no: resp.out_trade_no.clone(),
      out_refund_no: resp.out_refund_no.clone(),
      refund_id: Some(resp.refund_id.clone()).filter(|s| !s.is_empty()),
      state: map_refund_state_enum(&resp.status),
      refund_amount,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let resp = self.refund_query(&request.out_refund_no).await?;
    let refund_amount = resp.amount.as_ref().map(|a| Amount::from_cents(a.refund));
    Ok(RefundQueryResponse {
      out_trade_no: resp.out_trade_no.clone(),
      out_refund_no: resp.out_refund_no.clone(),
      refund_id: Some(resp.refund_id.clone()).filter(|s| !s.is_empty()),
      state: map_refund_state_enum(&resp.status),
      refund_amount,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    DouyinClient::verify_notify(self, request)
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::douyin_json(true, "成功")
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    NotifyAck::douyin_json(false, reason)
  }
}

#[async_trait]
impl SettlementChannel for DouyinClient {
  fn name(&self) -> &'static str {
    "douyin"
  }

  async fn settle(&self, request: &SettleRequest) -> Result<SettleResponse> {
    if request.trade_no.trim().is_empty() || request.out_settle_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "trade_no and out_settle_no must not be empty",
      ));
    }
    if request.receivers.is_empty() {
      return Err(Error::invalid_param("receivers must not be empty"));
    }
    let appid = self.resolve_app_id(request.extra.as_ref())?;
    let receivers = request
      .receivers
      .iter()
      .map(|receiver| ProfitReceiverRequest {
        receiver_type: receiver.account_type.clone(),
        account: receiver.account.clone(),
        name: receiver.name.clone(),
        amount: receiver.amount.cents(),
        description: receiver.description.clone(),
      })
      .collect();
    let order = ProfitOrderRequest {
      mchid: self.config.mch_id.clone(),
      appid,
      transaction_id: request.trade_no.clone(),
      out_order_no: request.out_settle_no.clone(),
      receivers,
      unfreeze_unsplit: request.unfreeze_unsplit,
      notify_url: None,
    };
    let resp = self.profit_order(&order).await?;
    Ok(SettleResponse {
      out_settle_no: resp
        .out_order_no
        .clone()
        .unwrap_or_else(|| request.out_settle_no.clone()),
      settle_id: resp.order_id.clone(),
      state: map_settle_state(resp.state.as_deref().unwrap_or_default()),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_settle(&self, request: &QuerySettleRequest) -> Result<SettleQueryResponse> {
    let trade_no = request
      .trade_no
      .clone()
      .ok_or_else(|| Error::invalid_param("trade_no is required for douyin profit-sharing queries"))?;
    let resp = self.profit_query(&request.out_settle_no, &trade_no).await?;
    Ok(SettleQueryResponse {
      out_settle_no: resp
        .out_order_no
        .clone()
        .unwrap_or_else(|| request.out_settle_no.clone()),
      settle_id: resp.order_id.clone(),
      state: map_settle_state(resp.state.as_deref().unwrap_or_default()),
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
      .ok_or_else(|| Error::invalid_param("notify_url is required for douyin transfers"))?;
    let (openid, user_name) = match &request.payee {
      TransferPayee::OpenId { openid, name } => (openid.clone(), name.clone()),
      _ => {
        return Err(Error::invalid_param(
          "douyin transfers require a TransferPayee::OpenId payee",
        ));
      }
    };
    let appid = self.resolve_app_id(request.extra.as_ref())?;
    let bill = TransferBillRequest {
      appid,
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
      out_bill_no: resp
        .out_bill_no
        .clone()
        .unwrap_or_else(|| request.out_bill_no.clone()),
      bill_id: resp.transfer_bill_no.clone(),
      state: map_unified_transfer_state(resp.state.as_deref().unwrap_or_default()),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_transfer(&self, request: &QueryTransferRequest) -> Result<TransferQueryResponse> {
    if request.out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    let resp = self.transfer_query_by_out_bill_no(&request.out_bill_no).await?;
    Ok(TransferQueryResponse {
      out_bill_no: resp
        .out_bill_no
        .clone()
        .unwrap_or_else(|| request.out_bill_no.clone()),
      bill_id: resp.transfer_bill_no.clone(),
      state: map_unified_transfer_state(resp.state.as_deref().unwrap_or_default()),
      amount: transfer_amount_cents(resp.transfer_amount.as_ref()),
      raw: serde_json::to_value(&resp).ok(),
    })
  }
}

#[async_trait]
impl BillChannel for DouyinClient {
  fn name(&self) -> &'static str {
    "douyin"
  }

  async fn apply_bill(&self, request: &BillRequest) -> Result<BillResponse> {
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let resp = match &request.bill_type {
      BillType::Trade => self.apply_trade_bill(&request.bill_date).await?,
      BillType::FundFlow => {
        self
          .apply_fund_bill(&request.bill_date, request.account_type.as_deref())
          .await?
      }
      BillType::ProfitShare => self.apply_profit_bill(&request.bill_date).await?,
      BillType::Other(other) => {
        return Err(Error::invalid_param(format!(
          "unsupported douyin bill type: {other} (use trade, fund_flow or profit_share)"
        )));
      }
    };
    if resp.download_url.is_empty() {
      return Err(Error::UnexpectedResponse(
        "douyin bill response missing download_url".to_string(),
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
    self.download_bill_file(download_url).await
  }
}

/// Percent-encode a query parameter value.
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

// Silence unused-import warnings for model types used only in deserialization.
#[allow(dead_code)]
fn _model_types_in_use(_: AmountInfo, _: Payer, _: RefundAmountInfo) {}
