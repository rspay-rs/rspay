//! QQ Pay client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use rspay_core::{
  Amount, BillChannel, BillRequest, BillResponse, BillType, ChannelError, ClosePaymentRequest,
  CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient, HttpRequest, NotifyAck, NotifyEvent,
  NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse, PaymentScene, QueryPaymentRequest,
  QueryRefundRequest, RefundQueryResponse, RefundRequest, RefundResponse, RefundState, Result, TradeState,
};
use serde::de::DeserializeOwned;

use crate::config::QqConfig;
use crate::models::{
  CloseOrderResponse, MicroPayResponse, NotifyRequest as QqNotifyRequest, OrderQueryResponse,
  QueryRedInfoResponse, RefundQueryResponse as QqRefundQueryResponse, RefundResponse as QqRefundResponse,
  ReverseResponse, SendCashRedResponse, UnifiedOrderResponse,
};
use crate::sign::{SignType, sign_params, verify_params_with_default};
use crate::xml::{parse_xml, to_xml};

/// QQ Pay endpoints (paths relative to the configured base URL).
mod endpoints {
  pub(super) const UNIFIED_ORDER: &str = "/cgi-bin/pay/qpay_unified_order.cgi";
  pub(super) const MICRO_PAY: &str = "/cgi-bin/pay/qpay_micro_pay.cgi";
  pub(super) const ORDER_QUERY: &str = "/cgi-bin/pay/qpay_order_query.cgi";
  pub(super) const CLOSE_ORDER: &str = "/cgi-bin/pay/qpay_close_order.cgi";
  pub(super) const REFUND_QUERY: &str = "/cgi-bin/pay/qpay_refund_query.cgi";
  pub(super) const REFUND: &str = "/cgi-bin/pay/qpay_refund.cgi";
  pub(super) const REVERSE: &str = "/cgi-bin/pay/qpay_reverse.cgi";
  pub(super) const STATEMENT_DOWN: &str = "/cgi-bin/sp_download/qpay_mch_statement_down.cgi";
  pub(super) const ACC_ROLL: &str = "/cgi-bin/sp_download/qpay_mch_acc_roll.cgi";
  pub(super) const CREATE_CASH_RED: &str = "/cgi-bin/hongbao/qpay_hb_mch_send.cgi";
  pub(super) const RED_FILE_DOWN: &str = "/cgi-bin/hongbao/qpay_hb_mch_down_list_file.cgi";
  pub(super) const QUERY_RED_INFO: &str = "/cgi-bin/mch_query/qpay_hb_mch_list_query.cgi";
}

/// QQ Pay client.
#[derive(Clone)]
pub struct QqClient {
  config: QqConfig,
  http: HttpClient,
  tls_http: HttpClient,
}

impl std::fmt::Debug for QqClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("QqClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl QqClient {
  /// Create a client from configuration.
  pub fn new(config: QqConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    let tls_http = match (&config.client_cert_pem, &config.client_key_pem) {
      (Some(cert), Some(key)) => {
        let mut pem = cert.clone();
        if !pem.ends_with(b"\n") {
          pem.push(b'\n');
        }
        pem.extend_from_slice(key);
        let identity = reqwest::Identity::from_pem(&pem)
          .map_err(|e| Error::config(format!("invalid QQ client certificate: {e}")))?;
        let client = HttpClient::builder(config.timeout)
          .identity(identity)
          .build()
          .map_err(Error::Http)?;
        HttpClient::from_client(client)
      }
      _ => http.clone(),
    };
    Ok(Self {
      config,
      http,
      tls_http,
    })
  }

  /// Access the client configuration.
  pub fn config(&self) -> &QqConfig {
    &self.config
  }

  /// Build a signed XML request body from the given fields.
  pub fn signed_xml(&self, fields: &BTreeMap<String, String>) -> Result<String> {
    let mut params = fields.clone();
    params
      .entry("mch_id".to_string())
      .or_insert_with(|| self.config.mch_id.clone());
    params
      .entry("fee_type".to_string())
      .or_insert_with(|| "CNY".to_string());
    params.entry("nonce_str".to_string()).or_insert_with(random_nonce);
    params
      .entry("sign_type".to_string())
      .or_insert_with(|| self.config.sign_type.as_str().to_string());
    let sign = sign_params(&params, self.config.sign_type, &self.config.api_key)?;
    params.insert("sign".to_string(), sign);
    Ok(to_xml(&params))
  }

  /// Send a signed XML request and return the parsed XML map.
  async fn post_xml(
    &self,
    path: &str,
    fields: BTreeMap<String, String>,
    tls: bool,
  ) -> Result<BTreeMap<String, String>> {
    let body = self.signed_xml(&fields)?;
    let base = if tls {
      &self.config.tls_base_url
    } else {
      &self.config.base_url
    };
    let request = HttpRequest::post(format!("{base}{path}"))
      .header("content-type", "text/xml;charset=utf-8")
      .header("accept", "text/xml")
      .body(body.into_bytes());
    let client = if tls { &self.tls_http } else { &self.http };
    let response = client.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "QQ gateway returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    let text = response.text();
    if text.contains("<html") || text.contains("<HTML") {
      return Err(Error::UnexpectedResponse(format!(
        "QQ gateway returned HTML: {}",
        truncate(&text, 256)
      )));
    }
    let map = parse_xml(&text)?;
    if self.config.verify_response && map.contains_key("sign") {
      verify_params_with_default(&map, &self.config.api_key, self.config.sign_type)?;
    }
    Ok(map)
  }

  /// Send a signed request and deserialize the XML map into `T`.
  async fn call<T: DeserializeOwned>(
    &self,
    path: &str,
    fields: BTreeMap<String, String>,
    tls: bool,
  ) -> Result<(T, BTreeMap<String, String>)> {
    let map = self.post_xml(path, fields, tls).await?;
    let json = serde_json::to_value(&map)?;
    let typed: T = serde_json::from_value(json)?;
    Ok((typed, map))
  }

  /// Turn a QQ XML error map into a [`ChannelError`].
  fn check_business(map: &BTreeMap<String, String>) -> Result<()> {
    let return_code = map.get("return_code").map(String::as_str).unwrap_or_default();
    if !return_code.is_empty() && !return_code.eq_ignore_ascii_case("SUCCESS") {
      let msg = map.get("return_msg").cloned().unwrap_or_default();
      return Err(Error::Channel(ChannelError::new(return_code, msg)));
    }
    let result_code = map.get("result_code").or_else(|| map.get("retcode"));
    if let Some(code) = result_code
      && !code.is_empty()
      && !code.eq_ignore_ascii_case("SUCCESS")
    {
      let msg = map
        .get("err_code_des")
        .or_else(|| map.get("retmsg"))
        .cloned()
        .unwrap_or_default();
      let err_code = map
        .get("err_code")
        .or_else(|| map.get("retcode"))
        .cloned()
        .unwrap_or_else(|| code.clone());
      return Err(Error::Channel(ChannelError::new(err_code, msg)));
    }
    Ok(())
  }

  // ------------------------------------------------------------------
  // Payment APIs
  // ------------------------------------------------------------------

  /// `UnifiedOrder` — create a unified order (APP / JSAPI / NATIVE / MINIAPP).
  pub async fn unified_order(&self, fields: BTreeMap<String, String>) -> Result<UnifiedOrderResponse> {
    let (resp, map) = self
      .call::<UnifiedOrderResponse>(endpoints::UNIFIED_ORDER, fields, false)
      .await?;
    Self::check_business(&map)?;
    Ok(resp)
  }

  /// `MicroPay` — submit an auth code (付款码) payment.
  pub async fn micro_pay(&self, fields: BTreeMap<String, String>) -> Result<MicroPayResponse> {
    let (resp, map) = self
      .call::<MicroPayResponse>(endpoints::MICRO_PAY, fields, false)
      .await?;
    Self::check_business(&map)?;
    Ok(resp)
  }

  /// `OrderQuery` — query an order.
  pub async fn order_query(&self, fields: BTreeMap<String, String>) -> Result<OrderQueryResponse> {
    let (resp, map) = self
      .call::<OrderQueryResponse>(endpoints::ORDER_QUERY, fields, false)
      .await?;
    Self::check_business(&map)?;
    Ok(resp)
  }

  /// `CloseOrder` — close an unpaid order.
  pub async fn close_order(&self, fields: BTreeMap<String, String>) -> Result<CloseOrderResponse> {
    let (resp, map) = self
      .call::<CloseOrderResponse>(endpoints::CLOSE_ORDER, fields, false)
      .await?;
    Self::check_business(&map)?;
    Ok(resp)
  }

  /// `Reverse` — reverse (撤销) a payment (requires client certificate).
  pub async fn reverse(&self, fields: BTreeMap<String, String>) -> Result<ReverseResponse> {
    let (resp, map) = self
      .call::<ReverseResponse>(endpoints::REVERSE, fields, true)
      .await?;
    Self::check_business(&map)?;
    Ok(resp)
  }

  /// `Refund` — apply for a refund (requires client certificate).
  pub async fn refund_order(&self, fields: BTreeMap<String, String>) -> Result<QqRefundResponse> {
    let (resp, map) = self
      .call::<QqRefundResponse>(endpoints::REFUND, fields, true)
      .await?;
    Self::check_business(&map)?;
    Ok(resp)
  }

  /// `RefundQuery` — query a refund.
  pub async fn refund_query(&self, fields: BTreeMap<String, String>) -> Result<QqRefundQueryResponse> {
    let (resp, map) = self
      .call::<QqRefundQueryResponse>(endpoints::REFUND_QUERY, fields, false)
      .await?;
    Self::check_business(&map)?;
    Ok(resp)
  }

  /// `StatementDown` — request a trade bill file (returns raw CSV bytes).
  ///
  /// `bill_date` is required and `bill_type` must be one of `ALL`, `SUCCESS`,
  /// `REFUND` or `RECHAR` (matching gopay's validation).
  pub async fn statement_down(&self, fields: BTreeMap<String, String>) -> Result<Vec<u8>> {
    let bill_date = fields.get("bill_date").map(String::as_str).unwrap_or_default();
    if bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let bill_type = fields.get("bill_type").map(String::as_str).unwrap_or_default();
    if !matches!(bill_type, "ALL" | "SUCCESS" | "REFUND" | "RECHAR") {
      return Err(Error::invalid_param(
        "bill_type must be one of ALL, SUCCESS, REFUND or RECHAR",
      ));
    }
    let map = self.post_xml(endpoints::STATEMENT_DOWN, fields, false).await?;
    Self::check_business(&map)?;
    Ok(map_to_bytes(&map))
  }

  /// `AccRoll` — request a fund bill file (returns raw CSV bytes).
  ///
  /// `bill_date` is required and `acc_type` must be `CASH` or `MARKETING`
  /// (matching gopay's validation).
  pub async fn acc_roll(&self, fields: BTreeMap<String, String>) -> Result<Vec<u8>> {
    let bill_date = fields.get("bill_date").map(String::as_str).unwrap_or_default();
    if bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let acc_type = fields.get("acc_type").map(String::as_str).unwrap_or_default();
    if !matches!(acc_type, "CASH" | "MARKETING") {
      return Err(Error::invalid_param("acc_type must be CASH or MARKETING"));
    }
    let map = self.post_xml(endpoints::ACC_ROLL, fields, false).await?;
    Self::check_business(&map)?;
    Ok(map_to_bytes(&map))
  }

  /// `SendCashRed` — create a cash red packet (requires client certificate).
  pub async fn send_cash_red(&self, fields: BTreeMap<String, String>) -> Result<SendCashRedResponse> {
    let mut fields = fields;
    fields.insert("sign_type".to_string(), SignType::Md5.as_str().to_string());
    let body = {
      let mut params = fields.clone();
      params
        .entry("mch_id".to_string())
        .or_insert_with(|| self.config.mch_id.clone());
      params.entry("nonce_str".to_string()).or_insert_with(random_nonce);
      let sign = sign_params(&params, SignType::Md5, &self.config.api_key)?;
      params.insert("sign".to_string(), sign);
      to_xml(&params)
    };
    let request = HttpRequest::post(format!(
      "{}{}",
      self.config.tls_base_url,
      endpoints::CREATE_CASH_RED
    ))
    .header("content-type", "text/xml;charset=utf-8")
    .header("accept", "text/xml")
    .body(body.into_bytes());
    let response = self.tls_http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "QQ red packet API returned HTTP {}",
        response.status
      )));
    }
    let map = parse_xml(&response.text())?;
    let json = serde_json::to_value(&map)?;
    Ok(serde_json::from_value(json)?)
  }

  /// `QueryRedInfo` — query red packet details.
  pub async fn query_red_info(&self, fields: BTreeMap<String, String>) -> Result<QueryRedInfoResponse> {
    let mut params = fields;
    params
      .entry("mch_id".to_string())
      .or_insert_with(|| self.config.mch_id.clone());
    params.entry("nonce_str".to_string()).or_insert_with(random_nonce);
    let sign = sign_params(&params, SignType::Md5, &self.config.api_key)?;
    params.insert("sign".to_string(), sign);
    let body = to_xml(&params);
    let request = HttpRequest::post(format!("{}{}", self.config.base_url, endpoints::QUERY_RED_INFO))
      .header("content-type", "text/xml;charset=utf-8")
      .header("accept", "text/xml")
      .body(body.into_bytes());
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "QQ red packet query returned HTTP {}",
        response.status
      )));
    }
    let map = parse_xml(&response.text())?;
    let json = serde_json::to_value(&map)?;
    Ok(serde_json::from_value(json)?)
  }

  /// `DownloadRedListFile` — download the red packet bill (signed GET).
  pub async fn download_red_list_file(&self, date: &str) -> Result<Vec<u8>> {
    if date.trim().is_empty() {
      return Err(Error::invalid_param("date must not be empty"));
    }
    let mut params = BTreeMap::new();
    params.insert("mch_id".to_string(), self.config.mch_id.clone());
    params.insert("date".to_string(), date.to_string());
    params.insert("nonce_str".to_string(), random_nonce());
    let sign = sign_params(&params, SignType::Md5, &self.config.api_key)?;
    params.insert("sign".to_string(), sign);
    let query = params
      .iter()
      .map(|(k, v)| format!("{k}={}", urlencode(v)))
      .collect::<Vec<_>>()
      .join("&");
    let request = HttpRequest::get(format!(
      "{}{}?{}",
      self.config.base_url,
      endpoints::RED_FILE_DOWN,
      query
    ));
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "QQ red bill download returned HTTP {}",
        response.status
      )));
    }
    Ok(response.body)
  }

  // ------------------------------------------------------------------
  // Notify handling
  // ------------------------------------------------------------------

  /// Parse and verify a QQ Pay asynchronous notification (XML body).
  pub fn parse_notify(&self, body: &[u8]) -> Result<QqNotifyRequest> {
    let text = std::str::from_utf8(body).map_err(|_| Error::invalid_param("QQ notify body is not UTF-8"))?;
    let map = parse_xml(text)?;
    if self.config.verify_response {
      verify_params_with_default(&map, &self.config.api_key, self.config.sign_type)?;
    }
    let json = serde_json::to_value(&map)?;
    Ok(serde_json::from_value(json)?)
  }

  /// Parse, verify and translate a notification into a unified [`NotifyEvent`].
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    let notify = self.parse_notify(&request.body)?;
    let state = match notify.trade_state.as_str() {
      "SUCCESS" => TradeState::Paid,
      "USERPAYING" | "NOTPAY" => TradeState::Pending,
      "CLOSED" | "REVOKE" | "PAYERROR" => TradeState::Closed,
      other => TradeState::Unknown(other.to_string()),
    };
    let total_amount = notify.total_fee.parse::<i64>().ok().map(Amount::from_cents);
    Ok(NotifyEvent {
      channel: "qq".to_string(),
      event_type: notify.trade_state.clone(),
      out_trade_no: notify.out_trade_no.clone(),
      trade_no: Some(notify.transaction_id.clone()).filter(|s| !s.is_empty()),
      state,
      total_amount,
      notify_id: None,
      raw: serde_json::to_value(&notify)?,
    })
  }
}

fn map_to_bytes(map: &BTreeMap<String, String>) -> Vec<u8> {
  // Statement APIs return a single `data` field (CSV) or `return_code`.
  map
    .get("data")
    .or_else(|| map.get("bill_data"))
    .cloned()
    .unwrap_or_default()
    .into_bytes()
}

fn random_nonce() -> String {
  use rand::RngExt;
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

fn map_trade_state(state: &str) -> TradeState {
  match state {
    "SUCCESS" => TradeState::Paid,
    "USERPAYING" | "NOTPAY" => TradeState::Pending,
    "CLOSED" | "REVOKE" | "PAYERROR" => TradeState::Closed,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_state(state: &str) -> RefundState {
  match state {
    "SUCCESS" => RefundState::Success,
    "PROCESSING" => RefundState::Processing,
    "FAIL" | "CHANGE" => RefundState::Failed,
    other => RefundState::Unknown(other.to_string()),
  }
}

fn parse_cents(value: &str) -> Option<Amount> {
  value.parse::<i64>().ok().map(Amount::from_cents)
}

#[async_trait]
impl PaymentChannel for QqClient {
  fn name(&self) -> &'static str {
    "qq"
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
      .ok_or_else(|| Error::invalid_param("notify_url is required for QQ payments"))?;

    let trade_type = match &request.scene {
      PaymentScene::Native => "NATIVE",
      PaymentScene::Jsapi { .. } => "JSAPI",
      PaymentScene::App => "APP",
      PaymentScene::H5 => "H5",
      PaymentScene::Page => {
        return Err(Error::invalid_param(
          "QQ pay does not support desktop page payment; use Native or H5",
        ));
      }
    };
    let mut fields = BTreeMap::new();
    fields.insert("out_trade_no".to_string(), request.out_trade_no.clone());
    fields.insert("body".to_string(), request.subject.clone());
    fields.insert("total_fee".to_string(), request.amount.cents().to_string());
    fields.insert("spbill_create_ip".to_string(), "127.0.0.1".to_string());
    fields.insert("trade_type".to_string(), trade_type.to_string());
    fields.insert("notify_url".to_string(), notify_url);
    if let Some(appid) = request
      .extra
      .as_ref()
      .and_then(|extra| extra.get("appid"))
      .and_then(|v| v.as_str())
    {
      fields.insert("appid".to_string(), appid.to_string());
    }
    if let PaymentScene::Jsapi { openid } = &request.scene {
      fields.insert("openid".to_string(), openid.clone());
    }
    if let Some(extra) = &request.extra
      && let Some(map) = extra.as_object()
    {
      for (key, value) in map {
        if key == "appid" {
          continue;
        }
        if let Some(value) = value.as_str() {
          fields.insert(key.clone(), value.to_string());
        } else {
          fields.insert(key.clone(), value.to_string());
        }
      }
    }
    let resp = self.unified_order(fields).await?;
    match &request.scene {
      PaymentScene::Native => {
        if resp.code_url.is_empty() {
          return Err(Error::UnexpectedResponse(
            "QQ unified_order response missing code_url".to_string(),
          ));
        }
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::QrCode {
            code_url: resp.code_url.clone(),
          },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::App => {
        if resp.prepay_id.is_empty() {
          return Err(Error::UnexpectedResponse(
            "QQ unified_order response missing prepay_id".to_string(),
          ));
        }
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams {
            params: serde_json::json!({
              "prepay_id": resp.prepay_id,
              "trade_type": resp.trade_type,
            }),
          },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::Jsapi { .. } => {
        if resp.prepay_id.is_empty() {
          return Err(Error::UnexpectedResponse(
            "QQ unified_order response missing prepay_id".to_string(),
          ));
        }
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::PrepayId {
            prepay_id: resp.prepay_id.clone(),
          },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::H5 => {
        if resp.prepay_id.is_empty() && resp.code_url.is_empty() {
          return Err(Error::UnexpectedResponse(
            "QQ unified_order response missing h5 payment url".to_string(),
          ));
        }
        let url = if resp.code_url.is_empty() {
          resp.prepay_id.clone()
        } else {
          resp.code_url.clone()
        };
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::RedirectUrl { url },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::Page => unreachable!("guarded above"),
    }
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let mut fields = BTreeMap::new();
    if let Some(out_trade_no) = &request.out_trade_no {
      fields.insert("out_trade_no".to_string(), out_trade_no.clone());
    }
    if let Some(trade_no) = &request.trade_no {
      fields.insert("transaction_id".to_string(), trade_no.clone());
    }
    let resp = self.order_query(fields).await?;
    Ok(PaymentQueryResponse {
      out_trade_no: resp.out_trade_no.clone(),
      trade_no: Some(resp.transaction_id.clone()).filter(|s| !s.is_empty()),
      state: map_trade_state(&resp.trade_state),
      total_amount: parse_cents(&resp.total_fee),
      payer: Some(resp.openid.clone()).filter(|s| !s.is_empty()),
      paid_at: Some(resp.time_end.clone()).filter(|s| !s.is_empty()),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let mut fields = BTreeMap::new();
    fields.insert("out_trade_no".to_string(), request.out_trade_no.clone());
    self.close_order(fields).await?;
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
      .ok_or_else(|| Error::invalid_param("total_amount is required for QQ refunds"))?;
    let mut fields = BTreeMap::new();
    fields.insert("out_trade_no".to_string(), request.out_trade_no.clone());
    fields.insert("out_refund_no".to_string(), request.out_refund_no.clone());
    fields.insert(
      "refund_fee".to_string(),
      request.refund_amount.cents().to_string(),
    );
    fields.insert("total_fee".to_string(), total.cents().to_string());
    fields.insert("op_user_id".to_string(), self.config.mch_id.clone());
    fields.insert("op_user_passwd".to_string(), String::new());
    if let Some(extra) = &request.extra
      && let Some(map) = extra.as_object()
    {
      for (key, value) in map {
        fields.insert(
          key.clone(),
          value.as_str().map_or_else(|| value.to_string(), str::to_string),
        );
      }
    }
    let resp = self.refund_order(fields).await?;
    let refund_amount = parse_cents(&resp.refund_fee).unwrap_or(request.refund_amount);
    Ok(RefundResponse {
      out_trade_no: resp.out_trade_no.clone(),
      out_refund_no: resp.out_refund_no.clone(),
      refund_id: Some(resp.refund_id.clone()).filter(|s| !s.is_empty()),
      state: RefundState::Success,
      refund_amount,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let mut fields = BTreeMap::new();
    fields.insert("out_trade_no".to_string(), request.out_trade_no.clone());
    fields.insert("out_refund_no".to_string(), request.out_refund_no.clone());
    let resp = self.refund_query(fields).await?;
    let state = map_refund_state(&resp.refund_status_0);
    Ok(RefundQueryResponse {
      out_trade_no: resp.out_trade_no.clone(),
      out_refund_no: if resp.out_refund_no_0.is_empty() {
        request.out_refund_no.clone()
      } else {
        resp.out_refund_no_0.clone()
      },
      refund_id: Some(resp.refund_id_0.clone()).filter(|s| !s.is_empty()),
      state,
      refund_amount: parse_cents(&resp.refund_fee_0),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    QqClient::verify_notify(self, request)
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::qq_xml(true, "")
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    NotifyAck::qq_xml(false, reason)
  }
}

#[async_trait]
impl BillChannel for QqClient {
  fn name(&self) -> &'static str {
    "qq"
  }

  async fn apply_bill(&self, request: &BillRequest) -> Result<BillResponse> {
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    // QQ bill APIs return the CSV content directly; we encode it into a data
    // URL so callers can use the same flow as other channels.
    let bill_type = match &request.bill_type {
      BillType::FundFlow => "CASH",
      BillType::Trade | BillType::ProfitShare => "ALL",
      BillType::Other(other) => other.as_str(),
    };
    let bytes = if request.bill_type == BillType::FundFlow {
      let mut fields = BTreeMap::new();
      fields.insert("bill_date".to_string(), request.bill_date.clone());
      fields.insert("acc_type".to_string(), bill_type.to_string());
      self.acc_roll(fields).await?
    } else {
      let mut fields = BTreeMap::new();
      fields.insert("bill_date".to_string(), request.bill_date.clone());
      fields.insert("bill_type".to_string(), bill_type.to_string());
      self.statement_down(fields).await?
    };
    let download_url = format!("data:text/csv;base64,{}", base64_encode(&bytes));
    Ok(BillResponse {
      download_url,
      hash_type: None,
      hash_value: None,
      raw: None,
    })
  }

  async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    if let Some(encoded) = download_url.strip_prefix("data:text/csv;base64,") {
      return base64_decode(encoded);
    }
    Err(Error::invalid_param(
      "QQ bill content is embedded in the data URL; pass the URL returned by apply_bill",
    ))
  }
}

fn base64_encode(data: &[u8]) -> String {
  use base64::Engine;
  base64::engine::general_purpose::STANDARD.encode(data)
}

fn base64_decode(data: &str) -> Result<Vec<u8>> {
  use base64::Engine;
  base64::engine::general_purpose::STANDARD
    .decode(data)
    .map_err(|e| Error::invalid_param(format!("invalid data URL: {e}")))
}
