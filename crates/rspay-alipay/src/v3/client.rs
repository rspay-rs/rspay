//! Alipay OpenAPI v3 client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::Utc;
use rand::Rng;
use rspay_core::{
  Amount, BillChannel, BillRequest, BillResponse, BillType, ClosePaymentRequest, CreatePaymentRequest,
  CreatePaymentResponse, Error, HttpClient, HttpRequest, NotifyAck, NotifyEvent, NotifyRequest,
  PaymentChannel, PaymentPayload, PaymentQueryResponse, PaymentScene, QueryPaymentRequest,
  QueryRefundRequest, QuerySettleRequest, QueryTransferRequest, RefundQueryResponse, RefundRequest,
  RefundResponse, RefundState, Result, SettleQueryResponse, SettleRequest, SettleResponse, SettleState,
  SettlementChannel, TradeState, TransferPayee, TransferQueryResponse, TransferRequest, TransferResponse,
  TransferState,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::client::{
  alipay_settle_state, build_redirect_url_with, build_v2_params, download_bill_file, merge_extra,
  notify_override, page_biz, truncate, verify_notify_params_with, verify_notify_with,
};
use crate::config::AlipayConfig;
use crate::models::TradePageBiz;
use crate::v3::models::{
  BillDownloadUrlQueryRequest, BillDownloadUrlQueryResponse, ErrorResponse, FundTransCommonQueryRequest,
  FundTransCommonQueryResponse, FundTransUniTransferRequest, FundTransUniTransferResponse, PayeeInfo,
  RoyaltyParameter, TradeCancelRequest, TradeCancelResponse, TradeCloseRequest, TradeCloseResponse,
  TradeCreateRequest, TradeCreateResponse, TradeFastPayRefundQueryRequest, TradeFastPayRefundQueryResponse,
  TradeOrderSettleQueryRequest, TradeOrderSettleQueryResponse, TradeOrderSettleRequest,
  TradeOrderSettleResponse, TradePayRequest, TradePayResponse, TradePrecreateRequest, TradePrecreateResponse,
  TradeQueryRequest, TradeQueryResponse, TradeRefundRequest, TradeRefundResponse,
};
use crate::v3::sign::{
  Authorization, HEADER_APP_AUTH_TOKEN, HEADER_AUTHORIZATION, HEADER_NONCE, HEADER_REQUEST_ID,
  HEADER_SDK_VERSION, HEADER_SIGNATURE, HEADER_TIMESTAMP, authorization_header, verify_response,
};

// ----------------------------------------------------------------------------
// Endpoint paths
// ----------------------------------------------------------------------------

/// `POST /v3/alipay/trade/pay`
pub const PATH_TRADE_PAY: &str = "/v3/alipay/trade/pay";
/// `POST /v3/alipay/trade/precreate`
pub const PATH_TRADE_PRECREATE: &str = "/v3/alipay/trade/precreate";
/// `POST /v3/alipay/trade/create`
pub const PATH_TRADE_CREATE: &str = "/v3/alipay/trade/create";
/// `POST /v3/alipay/trade/query`
pub const PATH_TRADE_QUERY: &str = "/v3/alipay/trade/query";
/// `POST /v3/alipay/trade/close`
pub const PATH_TRADE_CLOSE: &str = "/v3/alipay/trade/close";
/// `POST /v3/alipay/trade/cancel`
pub const PATH_TRADE_CANCEL: &str = "/v3/alipay/trade/cancel";
/// `POST /v3/alipay/trade/refund`
pub const PATH_TRADE_REFUND: &str = "/v3/alipay/trade/refund";
/// `POST /v3/alipay/trade/fastpay/refund/query`
pub const PATH_TRADE_FASTPAY_REFUND_QUERY: &str = "/v3/alipay/trade/fastpay/refund/query";
/// `POST /v3/alipay/trade/order/settle`
pub const PATH_TRADE_ORDER_SETTLE: &str = "/v3/alipay/trade/order/settle";
/// `GET /v3/alipay/trade/order/settle/query`
pub const PATH_TRADE_ORDER_SETTLE_QUERY: &str = "/v3/alipay/trade/order/settle/query";
/// `POST /v3/alipay/fund/trans/uni/transfer`
pub const PATH_FUND_TRANS_UNI_TRANSFER: &str = "/v3/alipay/fund/trans/uni/transfer";
/// `GET /v3/alipay/fund/trans/common/query`
pub const PATH_FUND_TRANS_COMMON_QUERY: &str = "/v3/alipay/fund/trans/common/query";
/// `GET /v3/alipay/data/dataservice/bill/downloadurl/query`
pub const PATH_BILL_DOWNLOAD_URL_QUERY: &str = "/v3/alipay/data/dataservice/bill/downloadurl/query";

/// Alipay OpenAPI v3 client.
///
/// Uses the same [`AlipayConfig`] as the openapi v2 client, so both clients
/// can share keys, certificate serial numbers and the default `notify_url`.
/// Cloning is cheap: the inner HTTP client and parsed keys are shared.
#[derive(Clone)]
pub struct AlipayV3Client {
  config: AlipayConfig,
  http: HttpClient,
}

impl std::fmt::Debug for AlipayV3Client {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("AlipayV3Client")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl AlipayV3Client {
  /// Create a client from configuration.
  pub fn new(config: AlipayConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self { config, http })
  }

  /// Replace the underlying HTTP client (useful for custom proxies / tests).
  #[must_use]
  pub fn with_http_client(mut self, http: HttpClient) -> Self {
    self.http = http;
    self
  }

  /// Access the client configuration.
  pub fn config(&self) -> &AlipayConfig {
    &self.config
  }

  // ------------------------------------------------------------------
  // Generic request plumbing
  // ------------------------------------------------------------------

  /// Execute an arbitrary v3 API call and return the parsed JSON body.
  ///
  /// - `method`: HTTP method (`GET`, `POST`, `PUT`, `PATCH`, `DELETE`).
  /// - `path`: path beginning with `/v3/`.
  /// - `query`: query parameters (encoded in sorted order).
  /// - `body`: JSON body for POST / PUT / PATCH / DELETE requests.
  ///
  /// An `alipay-app-auth-token` key inside a JSON object body is moved to the
  /// request header (matching gopay's `HeaderAppAuthToken` behaviour).
  pub async fn execute(
    &self,
    method: &str,
    path: &str,
    query: &BTreeMap<String, String>,
    body: Option<&Value>,
  ) -> Result<Value> {
    let method = parse_method(method)?;
    self.send(method, path, query, body.cloned()).await
  }

  /// Execute a typed v3 API call.
  pub async fn call<T: DeserializeOwned>(
    &self,
    method: &str,
    path: &str,
    query: &BTreeMap<String, String>,
    body: Option<&Value>,
  ) -> Result<T> {
    let value = self.execute(method, path, query, body).await?;
    Ok(serde_json::from_value(value)?)
  }

  async fn post_json<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T> {
    let query = BTreeMap::new();
    self.call("POST", path, &query, Some(body)).await
  }

  async fn get_query<T: DeserializeOwned>(&self, path: &str, query: &BTreeMap<String, String>) -> Result<T> {
    self.call("GET", path, query, None).await
  }

  async fn send(
    &self,
    method: reqwest::Method,
    path: &str,
    query: &BTreeMap<String, String>,
    body: Option<Value>,
  ) -> Result<Value> {
    let uri = if query.is_empty() {
      path.to_string()
    } else {
      format!("{path}?{}", encode_query(query))
    };
    let mut app_auth_token = self.config.app_auth_token.clone();
    let body_text = match body {
      Some(Value::Object(mut map)) => {
        if let Some(token) = map
          .remove(HEADER_APP_AUTH_TOKEN)
          .and_then(|value| value.as_str().map(str::to_string))
        {
          app_auth_token = Some(token);
        }
        serde_json::to_string(&Value::Object(map))?
      }
      Some(value) => serde_json::to_string(&value)?,
      None => String::new(),
    };

    let timestamp = Utc::now().timestamp_millis().to_string();
    let nonce = random_string(32);
    let authorization = Authorization::new(
      &self.config.app_id,
      method.as_str(),
      &uri,
      &body_text,
      &timestamp,
      &nonce,
    )
    .app_cert_sn(self.config.app_cert_sn.as_deref())
    .app_auth_token(app_auth_token.as_deref());
    let header = authorization_header(&self.config.signer, &authorization)?;

    let mut headers = vec![
      (HEADER_AUTHORIZATION.to_string(), header),
      (
        HEADER_REQUEST_ID.to_string(),
        format!("{}-{}", random_string(21), Utc::now().timestamp()),
      ),
      (
        HEADER_SDK_VERSION.to_string(),
        format!("rspay/{}", env!("CARGO_PKG_VERSION")),
      ),
      ("Accept".to_string(), "application/json".to_string()),
    ];
    if let Some(token) = app_auth_token.as_deref().filter(|token| !token.is_empty()) {
      headers.push((HEADER_APP_AUTH_TOKEN.to_string(), token.to_string()));
    }
    let request_body = if body_text.is_empty() {
      None
    } else {
      headers.push(("Content-Type".to_string(), "application/json".to_string()));
      Some(body_text.clone().into_bytes())
    };

    let url = format!("{}{}", self.config.v3_base_url, uri);
    let request = HttpRequest {
      method: method.clone(),
      url,
      headers,
      body: request_body,
    };
    let response = self.http.send(request).await?;
    let timestamp = response.header(HEADER_TIMESTAMP).unwrap_or_default().to_string();
    let nonce = response.header(HEADER_NONCE).unwrap_or_default().to_string();
    let signature = response.header(HEADER_SIGNATURE).unwrap_or_default().to_string();
    let text = response.text();

    if response.is_success() {
      let empty_no_content = response.status == 204 && text.trim().is_empty();
      if self.config.verify_sync_response && !empty_no_content {
        verify_response(&self.config.verifier, &timestamp, &nonce, &text, &signature)?;
      }
      if text.trim().is_empty() {
        return Ok(Value::Null);
      }
      let value: Value = serde_json::from_str(&text)?;
      return Ok(value);
    }

    // Non-2xx: verify the signature when Alipay provided one, then map the
    // error payload to `Error::Channel`.
    if self.config.verify_sync_response && !signature.is_empty() {
      verify_response(&self.config.verifier, &timestamp, &nonce, &text, &signature)?;
    }
    let error: ErrorResponse = serde_json::from_str(&text).unwrap_or_else(|_| ErrorResponse {
      code: format!("HTTP_{}", response.status),
      message: truncate(&text, 512),
      ..ErrorResponse::default()
    });
    Err(Error::Channel(error.into_channel_error()))
  }

  // ------------------------------------------------------------------
  // Business APIs — trade
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/trade/pay` — pay with the buyer's payment barcode.
  pub async fn trade_pay(&self, request: &TradePayRequest) -> Result<TradePayResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.auth_code.trim().is_empty() {
      return Err(Error::invalid_param("auth_code must not be empty"));
    }
    if request.scene.trim().is_empty() {
      return Err(Error::invalid_param("scene must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_PAY, &body).await
  }

  /// `POST /v3/alipay/trade/precreate` — generate a QR code for in-person payment.
  pub async fn trade_precreate(&self, request: &TradePrecreateRequest) -> Result<TradePrecreateResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.total_amount.trim().is_empty() {
      return Err(Error::invalid_param("total_amount must not be empty"));
    }
    if request.subject.trim().is_empty() {
      return Err(Error::invalid_param("subject must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_PRECREATE, &body).await
  }

  /// `POST /v3/alipay/trade/create` — create a trade and return its `trade_no`.
  pub async fn trade_create(&self, request: &TradeCreateRequest) -> Result<TradeCreateResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.total_amount.trim().is_empty() {
      return Err(Error::invalid_param("total_amount must not be empty"));
    }
    if request.subject.trim().is_empty() {
      return Err(Error::invalid_param("subject must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_CREATE, &body).await
  }

  /// `POST /v3/alipay/trade/query` — query the trade state.
  pub async fn trade_query(&self, request: &TradeQueryRequest) -> Result<TradeQueryResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_QUERY, &body).await
  }

  /// `POST /v3/alipay/trade/close` — close an unpaid trade.
  pub async fn trade_close(&self, request: &TradeCloseRequest) -> Result<TradeCloseResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_CLOSE, &body).await
  }

  /// `POST /v3/alipay/trade/cancel` — cancel an unpaid trade or reverse a paid one.
  pub async fn trade_cancel(&self, request: &TradeCancelRequest) -> Result<TradeCancelResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_CANCEL, &body).await
  }

  /// `POST /v3/alipay/trade/refund` — refund a paid trade.
  pub async fn trade_refund(&self, request: &TradeRefundRequest) -> Result<TradeRefundResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    if request.refund_amount.trim().is_empty() {
      return Err(Error::invalid_param("refund_amount must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_REFUND, &body).await
  }

  /// `POST /v3/alipay/trade/fastpay/refund/query` — query a refund.
  pub async fn trade_refund_query(
    &self,
    request: &TradeFastPayRefundQueryRequest,
  ) -> Result<TradeFastPayRefundQueryResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    if request.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_FASTPAY_REFUND_QUERY, &body).await
  }

  /// Build the signed order string for `alipay.trade.app.pay` (v2 gateway format).
  ///
  /// Per the Alipay v3 documentation, App / H5 / Page payments still use the
  /// v2 `gateway.do` signed URL protocol with the same keys and certificate
  /// serial numbers.
  pub fn trade_app_pay(&self, biz: &TradePageBiz) -> Result<String> {
    let mut biz = biz.clone();
    biz.product_code = "QUICK_MSECURITY_PAY".to_string();
    let value = serde_json::to_value(&biz)?;
    let overrides = notify_override(&self.config);
    let params = build_v2_params(&self.config, "alipay.trade.app.pay", Some(&value), &overrides)?;
    Ok(crate::sign::encode_url_params(&params))
  }

  /// Build the redirect URL for `alipay.trade.wap.pay` (mobile H5, v2 gateway format).
  pub fn trade_wap_pay(&self, biz: &TradePageBiz) -> Result<String> {
    let mut biz = biz.clone();
    biz.product_code = "QUICK_WAP_WAY".to_string();
    let value = serde_json::to_value(&biz)?;
    build_redirect_url_with(
      &self.config,
      "alipay.trade.wap.pay",
      &value,
      &notify_override(&self.config),
    )
  }

  /// Build the redirect URL for `alipay.trade.page.pay` (desktop page, v2 gateway format).
  pub fn trade_page_pay(&self, biz: &TradePageBiz) -> Result<String> {
    let mut biz = biz.clone();
    biz.product_code = "FAST_INSTANT_TRADE_PAY".to_string();
    let value = serde_json::to_value(&biz)?;
    build_redirect_url_with(
      &self.config,
      "alipay.trade.page.pay",
      &value,
      &notify_override(&self.config),
    )
  }

  // ------------------------------------------------------------------
  // Business APIs — settlement (分账)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/trade/order/settle` — settle (split) a paid trade.
  pub async fn trade_order_settle(
    &self,
    request: &TradeOrderSettleRequest,
  ) -> Result<TradeOrderSettleResponse> {
    if request.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    if request.trade_no.trim().is_empty() {
      return Err(Error::invalid_param("trade_no must not be empty"));
    }
    if request.royalty_parameters.is_empty() {
      return Err(Error::invalid_param("royalty_parameters must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_ORDER_SETTLE, &body).await
  }

  /// `GET /v3/alipay/trade/order/settle/query` — query a settlement request.
  pub async fn trade_order_settle_query(
    &self,
    request: &TradeOrderSettleQueryRequest,
  ) -> Result<TradeOrderSettleQueryResponse> {
    if request.settle_no.is_none() && (request.out_request_no.is_none() || request.trade_no.is_none()) {
      return Err(Error::invalid_param(
        "settle_no or both out_request_no and trade_no must be provided",
      ));
    }
    let mut query = BTreeMap::new();
    if let Some(settle_no) = request.settle_no.as_deref().filter(|s| !s.is_empty()) {
      query.insert("settle_no".to_string(), settle_no.to_string());
    }
    if let Some(out_request_no) = request.out_request_no.as_deref().filter(|s| !s.is_empty()) {
      query.insert("out_request_no".to_string(), out_request_no.to_string());
    }
    if let Some(trade_no) = request.trade_no.as_deref().filter(|s| !s.is_empty()) {
      query.insert("trade_no".to_string(), trade_no.to_string());
    }
    self.get_query(PATH_TRADE_ORDER_SETTLE_QUERY, &query).await
  }

  // ------------------------------------------------------------------
  // Business APIs — transfers (转账)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/fund/trans/uni/transfer` — single transfer.
  pub async fn fund_trans_uni_transfer(
    &self,
    request: &FundTransUniTransferRequest,
  ) -> Result<FundTransUniTransferResponse> {
    if request.out_biz_no.trim().is_empty() {
      return Err(Error::invalid_param("out_biz_no must not be empty"));
    }
    if request.trans_amount.trim().is_empty() {
      return Err(Error::invalid_param("trans_amount must not be empty"));
    }
    if request.product_code.trim().is_empty() {
      return Err(Error::invalid_param("product_code must not be empty"));
    }
    if request.payee_info.identity.trim().is_empty() {
      return Err(Error::invalid_param("payee_info.identity must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_FUND_TRANS_UNI_TRANSFER, &body).await
  }

  /// `GET /v3/alipay/fund/trans/common/query` — query a transfer order.
  pub async fn fund_trans_common_query(
    &self,
    request: &FundTransCommonQueryRequest,
  ) -> Result<FundTransCommonQueryResponse> {
    if request.out_biz_no.is_none() && request.order_id.is_none() && request.pay_fund_order_id.is_none() {
      return Err(Error::invalid_param(
        "one of out_biz_no, order_id or pay_fund_order_id must be provided",
      ));
    }
    let mut query = BTreeMap::new();
    if let Some(product_code) = request.product_code.as_deref().filter(|s| !s.is_empty()) {
      query.insert("product_code".to_string(), product_code.to_string());
    }
    if let Some(biz_scene) = request.biz_scene.as_deref().filter(|s| !s.is_empty()) {
      query.insert("biz_scene".to_string(), biz_scene.to_string());
    }
    if let Some(out_biz_no) = request.out_biz_no.as_deref().filter(|s| !s.is_empty()) {
      query.insert("out_biz_no".to_string(), out_biz_no.to_string());
    }
    if let Some(order_id) = request.order_id.as_deref().filter(|s| !s.is_empty()) {
      query.insert("order_id".to_string(), order_id.to_string());
    }
    if let Some(pay_fund_order_id) = request.pay_fund_order_id.as_deref().filter(|s| !s.is_empty()) {
      query.insert("pay_fund_order_id".to_string(), pay_fund_order_id.to_string());
    }
    self.get_query(PATH_FUND_TRANS_COMMON_QUERY, &query).await
  }

  // ------------------------------------------------------------------
  // Business APIs — bills (对账单)
  // ------------------------------------------------------------------

  /// `GET /v3/alipay/data/dataservice/bill/downloadurl/query` — apply for a
  /// daily / monthly bill and return its temporary download URL.
  pub async fn bill_download_url_query(
    &self,
    request: &BillDownloadUrlQueryRequest,
  ) -> Result<BillDownloadUrlQueryResponse> {
    if request.bill_type.trim().is_empty() {
      return Err(Error::invalid_param("bill_type must not be empty"));
    }
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let mut query = BTreeMap::new();
    query.insert("bill_type".to_string(), request.bill_type.clone());
    query.insert("bill_date".to_string(), request.bill_date.clone());
    if let Some(smid) = request.smid.as_deref().filter(|s| !s.is_empty()) {
      query.insert("smid".to_string(), smid.to_string());
    }
    self.get_query(PATH_BILL_DOWNLOAD_URL_QUERY, &query).await
  }

  /// Download a bill file from the URL returned by [`Self::bill_download_url_query`].
  ///
  /// Alipay bill URLs are pre-signed and must be fetched without request signing.
  pub async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    download_bill_file(&self.http, download_url).await
  }

  // ------------------------------------------------------------------
  // Notify handling (same form-urlencoded format as v2)
  // ------------------------------------------------------------------

  /// Verify an asynchronous notification body (form-urlencoded) and return
  /// the decoded parameters.
  pub fn verify_notify_params(&self, body: &[u8]) -> Result<BTreeMap<String, String>> {
    verify_notify_params_with(&self.config, body)
  }

  /// Verify a notification and translate it into a unified [`NotifyEvent`].
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    verify_notify_with(&self.config, request)
  }
}

fn parse_method(method: &str) -> Result<reqwest::Method> {
  let upper = method.trim().to_ascii_uppercase();
  match upper.as_str() {
    "GET" => Ok(reqwest::Method::GET),
    "POST" => Ok(reqwest::Method::POST),
    "PUT" => Ok(reqwest::Method::PUT),
    "PATCH" => Ok(reqwest::Method::PATCH),
    "DELETE" => Ok(reqwest::Method::DELETE),
    other => Err(Error::invalid_param(format!("unsupported HTTP method: {other}"))),
  }
}

/// Encode query parameters sorted by key with spaces as `%20` (Alipay v3
/// expects `%20` rather than `+` in signed URIs).
fn encode_query(query: &BTreeMap<String, String>) -> String {
  let encoded = crate::sign::encode_url_params(query);
  encoded.replace('+', "%20")
}

fn random_string(len: usize) -> String {
  const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
  let mut rng = rand::thread_rng();
  (0..len)
    .map(|_| CHARSET[rng.gen_range(0..CHARSET.len())] as char)
    .collect()
}

fn trade_state_from_status(status: Option<&str>) -> TradeState {
  match status.unwrap_or_default() {
    "TRADE_SUCCESS" | "TRADE_FINISHED" => TradeState::Paid,
    "WAIT_BUYER_PAY" => TradeState::Pending,
    "TRADE_CLOSED" => TradeState::Closed,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn transfer_state_from_status(status: Option<&str>) -> TransferState {
  match status {
    Some("SUCCESS") => TransferState::Success,
    Some("FAIL") => TransferState::Failed,
    Some("DEALING" | "PROCESSING") => TransferState::Processing,
    Some(other) => TransferState::Unknown(other.to_string()),
    None => TransferState::Accepted,
  }
}

#[async_trait]
impl PaymentChannel for AlipayV3Client {
  fn name(&self) -> &'static str {
    "alipay"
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
      .or_else(|| self.config.notify_url.clone());

    match &request.scene {
      PaymentScene::Native => {
        let mut biz = json!({
          "out_trade_no": request.out_trade_no,
          "total_amount": request.amount.to_yuan_string(),
          "subject": request.subject,
        });
        if let Some(body) = &request.body {
          biz["body"] = json!(body);
        }
        if let Some(timeout) = &request.timeout_express {
          biz["timeout_express"] = json!(timeout);
        }
        if let Some(url) = &notify_url {
          biz["notify_url"] = json!(url);
        }
        merge_extra(&mut biz, request.extra.as_ref());
        let resp: TradePrecreateResponse = self.post_json(PATH_TRADE_PRECREATE, &biz).await?;
        let raw = serde_json::to_value(&resp)?;
        let qr_code = resp.qr_code.clone().filter(|s| !s.is_empty()).ok_or_else(|| {
          Error::UnexpectedResponse("alipay v3 precreate response missing qr_code".to_string())
        })?;
        Ok(CreatePaymentResponse {
          out_trade_no: resp.out_trade_no.unwrap_or_else(|| request.out_trade_no.clone()),
          payload: PaymentPayload::QrCode { code_url: qr_code },
          raw: Some(raw),
        })
      }
      PaymentScene::Jsapi { openid } => {
        let mut biz = json!({
          "out_trade_no": request.out_trade_no,
          "total_amount": request.amount.to_yuan_string(),
          "subject": request.subject,
          "buyer_open_id": openid,
        });
        if let Some(body) = &request.body {
          biz["body"] = json!(body);
        }
        if let Some(timeout) = &request.timeout_express {
          biz["timeout_express"] = json!(timeout);
        }
        if let Some(url) = &notify_url {
          biz["notify_url"] = json!(url);
        }
        merge_extra(&mut biz, request.extra.as_ref());
        let resp: TradeCreateResponse = self.post_json(PATH_TRADE_CREATE, &biz).await?;
        let raw = serde_json::to_value(&resp)?;
        let trade_no = resp.trade_no.clone().filter(|s| !s.is_empty()).ok_or_else(|| {
          Error::UnexpectedResponse("alipay v3 trade.create response missing trade_no".to_string())
        })?;
        Ok(CreatePaymentResponse {
          out_trade_no: resp.out_trade_no.unwrap_or_else(|| request.out_trade_no.clone()),
          payload: PaymentPayload::SdkParams {
            params: json!({ "trade_no": trade_no }),
          },
          raw: Some(raw),
        })
      }
      PaymentScene::App => {
        let mut overrides = notify_override(&self.config);
        if let Some(url) = &request.notify_url {
          overrides.insert("notify_url".to_string(), url.clone());
        }
        if let Some(url) = &request.return_url {
          overrides.insert("return_url".to_string(), url.clone());
        }
        let biz = page_biz(request, "QUICK_MSECURITY_PAY");
        let params = build_v2_params(&self.config, "alipay.trade.app.pay", Some(&biz), &overrides)?;
        let order_str = crate::sign::encode_url_params(&params);
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams {
            params: json!({ "order_str": order_str }),
          },
          raw: None,
        })
      }
      PaymentScene::H5 => {
        let mut overrides = notify_override(&self.config);
        if let Some(url) = &request.notify_url {
          overrides.insert("notify_url".to_string(), url.clone());
        }
        if let Some(url) = &request.return_url {
          overrides.insert("return_url".to_string(), url.clone());
        }
        let biz = page_biz(request, "QUICK_WAP_WAY");
        let url = build_redirect_url_with(&self.config, "alipay.trade.wap.pay", &biz, &overrides)?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::RedirectUrl { url },
          raw: None,
        })
      }
      PaymentScene::Page => {
        let mut overrides = notify_override(&self.config);
        if let Some(url) = &request.notify_url {
          overrides.insert("notify_url".to_string(), url.clone());
        }
        if let Some(url) = &request.return_url {
          overrides.insert("return_url".to_string(), url.clone());
        }
        let biz = page_biz(request, "FAST_INSTANT_TRADE_PAY");
        let url = build_redirect_url_with(&self.config, "alipay.trade.page.pay", &biz, &overrides)?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::RedirectUrl { url },
          raw: None,
        })
      }
    }
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let resp = self
      .trade_query(&TradeQueryRequest {
        out_trade_no: request.out_trade_no.clone(),
        trade_no: request.trade_no.clone(),
        ..TradeQueryRequest::default()
      })
      .await?;
    let state = trade_state_from_status(resp.trade_status.as_deref());
    let total_amount = resp
      .total_amount
      .as_deref()
      .filter(|s| !s.is_empty())
      .map(Amount::from_yuan_str)
      .transpose()?;
    let raw = serde_json::to_value(&resp)?;
    Ok(PaymentQueryResponse {
      out_trade_no: resp.out_trade_no.unwrap_or_default(),
      trade_no: resp.trade_no,
      state,
      total_amount,
      payer: resp.buyer_user_id.or(resp.buyer_logon_id),
      paid_at: resp.send_pay_date,
      raw: Some(raw),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    self
      .trade_close(&TradeCloseRequest {
        out_trade_no: Some(request.out_trade_no.clone()),
        ..TradeCloseRequest::default()
      })
      .await?;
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
    let mut biz = json!({
      "out_trade_no": request.out_trade_no,
      "out_request_no": request.out_refund_no,
      "refund_amount": request.refund_amount.to_yuan_string(),
    });
    if let Some(total) = request.total_amount {
      biz["total_amount"] = json!(total.to_yuan_string());
    }
    if let Some(reason) = &request.reason {
      biz["refund_reason"] = json!(reason);
    }
    merge_extra(&mut biz, request.extra.as_ref());
    let resp: TradeRefundResponse = self.post_json(PATH_TRADE_REFUND, &biz).await?;
    let raw = serde_json::to_value(&resp)?;
    let refund_amount = resp
      .refund_fee
      .as_deref()
      .filter(|s| !s.is_empty())
      .map(Amount::from_yuan_str)
      .transpose()?
      .unwrap_or(request.refund_amount);
    Ok(RefundResponse {
      out_trade_no: resp.out_trade_no.unwrap_or_else(|| request.out_trade_no.clone()),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: resp.trade_no.clone(),
      state: RefundState::Success,
      refund_amount,
      raw: Some(raw),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let resp = self
      .trade_refund_query(&TradeFastPayRefundQueryRequest {
        out_trade_no: Some(request.out_trade_no.clone()),
        out_request_no: request.out_refund_no.clone(),
        ..TradeFastPayRefundQueryRequest::default()
      })
      .await?;
    let state = match resp.refund_status.as_deref() {
      Some("REFUND_SUCCESS") => RefundState::Success,
      Some(other) => RefundState::Unknown(other.to_string()),
      None => RefundState::Processing,
    };
    let refund_amount = resp
      .refund_amount
      .as_deref()
      .filter(|s| !s.is_empty())
      .map(Amount::from_yuan_str)
      .transpose()?;
    let raw = serde_json::to_value(&resp)?;
    Ok(RefundQueryResponse {
      out_trade_no: resp.out_trade_no.unwrap_or_else(|| request.out_trade_no.clone()),
      out_refund_no: resp
        .out_request_no
        .unwrap_or_else(|| request.out_refund_no.clone()),
      refund_id: resp.trade_no,
      state,
      refund_amount,
      raw: Some(raw),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    AlipayV3Client::verify_notify(self, request)
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::alipay_success()
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    let _ = reason;
    NotifyAck::alipay_failure()
  }
}

#[async_trait]
impl SettlementChannel for AlipayV3Client {
  fn name(&self) -> &'static str {
    "alipay"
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
    let payer = request
      .payer_account
      .clone()
      .ok_or_else(|| Error::invalid_param("payer_account is required for alipay settlements"))?;
    let royalty_parameters = request
      .receivers
      .iter()
      .map(|receiver| RoyaltyParameter {
        royalty_type: Some("transfer".to_string()),
        trans_out: Some(payer.clone()),
        trans_out_type: Some("userId".to_string()),
        trans_in_type: Some(receiver.account_type.clone()),
        trans_in: receiver.account.clone(),
        trans_in_name: receiver.name.clone(),
        amount: Some(receiver.amount.to_yuan_string()),
        desc: receiver.description.clone(),
        ..RoyaltyParameter::default()
      })
      .collect();
    let settle = TradeOrderSettleRequest {
      out_request_no: request.out_settle_no.clone(),
      trade_no: request.trade_no.clone(),
      royalty_parameters,
      ..TradeOrderSettleRequest::default()
    };
    let mut body = serde_json::to_value(&settle)?;
    if let Some(extra) = &request.extra {
      if let Some(operator_id) = extra.get("operator_id").and_then(Value::as_str) {
        body["operator_id"] = json!(operator_id);
      }
      if let Some(royalty_mode) = extra.get("royalty_mode").and_then(Value::as_str) {
        body["royalty_mode"] = json!(royalty_mode);
      }
      if let Some(extend_params) = extra.get("extend_params") {
        body["extend_params"] = extend_params.clone();
      }
    }
    let resp: TradeOrderSettleResponse = self.post_json(PATH_TRADE_ORDER_SETTLE, &body).await?;
    Ok(SettleResponse {
      out_settle_no: request.out_settle_no.clone(),
      settle_id: resp.settle_no.clone().or_else(|| resp.trade_no.clone()),
      state: SettleState::Processing,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_settle(&self, request: &QuerySettleRequest) -> Result<SettleQueryResponse> {
    if request.out_settle_no.trim().is_empty() {
      return Err(Error::invalid_param("out_settle_no must not be empty"));
    }
    let resp = self
      .trade_order_settle_query(&TradeOrderSettleQueryRequest {
        out_request_no: Some(request.out_settle_no.clone()),
        trade_no: request.trade_no.clone(),
        ..TradeOrderSettleQueryRequest::default()
      })
      .await?;
    let states: Vec<Option<String>> = resp
      .royalty_detail_list
      .iter()
      .map(|detail| detail.state.clone())
      .collect();
    Ok(SettleQueryResponse {
      out_settle_no: resp
        .out_request_no
        .clone()
        .unwrap_or_else(|| request.out_settle_no.clone()),
      settle_id: None,
      state: alipay_settle_state(&states),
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
    let payee_info = match &request.payee {
      TransferPayee::AlipayAccount {
        identity,
        identity_type,
        name,
      } => PayeeInfo {
        identity: identity.clone(),
        identity_type: identity_type.clone(),
        name: name.clone(),
        ..PayeeInfo::default()
      },
      TransferPayee::OpenId { openid, name } => PayeeInfo {
        identity: openid.clone(),
        identity_type: "ALIPAY_OPEN_ID".to_string(),
        name: name.clone(),
        ..PayeeInfo::default()
      },
      TransferPayee::BankCard { .. } => {
        return Err(Error::invalid_param(
          "alipay v3 fund.trans.uni.transfer requires an Alipay account; use BankCard transfer APIs instead",
        ));
      }
    };
    let transfer = FundTransUniTransferRequest {
      out_biz_no: request.out_bill_no.clone(),
      trans_amount: request.amount.to_yuan_string(),
      product_code: "TRANS_ACCOUNT_NO_PWD".to_string(),
      biz_scene: Some("DIRECT_TRANSFER".to_string()),
      payee_info,
      order_title: Some(request.description.clone()),
      ..FundTransUniTransferRequest::default()
    };
    let mut body = serde_json::to_value(&transfer)?;
    if let Some(extra) = &request.extra {
      merge_extra(&mut body, Some(extra));
    }
    let resp: FundTransUniTransferResponse = self.post_json(PATH_FUND_TRANS_UNI_TRANSFER, &body).await?;
    Ok(TransferResponse {
      out_bill_no: resp
        .out_biz_no
        .clone()
        .unwrap_or_else(|| request.out_bill_no.clone()),
      bill_id: resp.order_id.clone(),
      state: transfer_state_from_status(resp.status.as_deref()),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_transfer(&self, request: &QueryTransferRequest) -> Result<TransferQueryResponse> {
    if request.out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    let resp = self
      .fund_trans_common_query(&FundTransCommonQueryRequest {
        product_code: Some("TRANS_ACCOUNT_NO_PWD".to_string()),
        biz_scene: Some("DIRECT_TRANSFER".to_string()),
        out_biz_no: Some(request.out_bill_no.clone()),
        ..FundTransCommonQueryRequest::default()
      })
      .await?;
    let amount = resp
      .trans_amount
      .as_deref()
      .filter(|s| !s.is_empty())
      .map(Amount::from_yuan_str)
      .transpose()?;
    Ok(TransferQueryResponse {
      out_bill_no: resp
        .out_biz_no
        .clone()
        .unwrap_or_else(|| request.out_bill_no.clone()),
      bill_id: resp.order_id.clone(),
      state: transfer_state_from_status(resp.status.as_deref()),
      amount,
      raw: serde_json::to_value(&resp).ok(),
    })
  }
}

#[async_trait]
impl BillChannel for AlipayV3Client {
  fn name(&self) -> &'static str {
    "alipay"
  }

  async fn apply_bill(&self, request: &BillRequest) -> Result<BillResponse> {
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let bill_type = match &request.bill_type {
      BillType::Trade => "trade",
      BillType::FundFlow => "signcustomer",
      BillType::ProfitShare => "trade_alt",
      BillType::Other(other) => other.as_str(),
    };
    let smid = request
      .extra
      .as_ref()
      .and_then(|extra| extra.get("smid"))
      .and_then(Value::as_str)
      .map(str::to_string);
    let resp = self
      .bill_download_url_query(&BillDownloadUrlQueryRequest {
        bill_type: bill_type.to_string(),
        bill_date: request.bill_date.clone(),
        smid,
      })
      .await?;
    let download_url = resp
      .bill_download_url
      .clone()
      .filter(|s| !s.is_empty())
      .ok_or_else(|| {
        Error::UnexpectedResponse("alipay v3 bill response missing bill_download_url".to_string())
      })?;
    Ok(BillResponse {
      download_url,
      hash_type: None,
      hash_value: None,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    AlipayV3Client::download_bill(self, download_url).await
  }
}
