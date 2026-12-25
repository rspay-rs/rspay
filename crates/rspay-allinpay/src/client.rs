//! Allinpay (通联支付) client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::Utc;
use rspay_core::crypto::HashAlgorithm;
use rspay_core::{
  Amount, ChannelError, ClosePaymentRequest, CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient,
  HttpRequest, NotifyAck, NotifyEvent, NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse,
  PaymentScene, QueryPaymentRequest, QueryRefundRequest, RefundQueryResponse, RefundRequest, RefundResponse,
  RefundState, Result, TradeState,
};
use serde_json::Value;

use crate::config::AllinpayConfig;
use crate::models::{
  AllinpayNotify, CloseRsp, ErrorCode, NativeCloseRsp, NativePayRsp, PayRsp, QueryConfirmRsp, RefundRsp,
  ScanPayRsp,
};

/// Allinpay client.
#[derive(Clone)]
pub struct AllinpayClient {
  config: AllinpayConfig,
  http: HttpClient,
}

impl std::fmt::Debug for AllinpayClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("AllinpayClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl AllinpayClient {
  /// Create a client from configuration.
  pub fn new(config: AllinpayConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self { config, http })
  }

  /// Access the client configuration.
  pub fn config(&self) -> &AllinpayConfig {
    &self.config
  }

  fn random_str() -> String {
    use rand::RngExt;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::rng();
    (0..20)
      .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
      .collect()
  }

  /// Build the signed form parameters for an API call.
  pub fn build_params(&self, fields: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>> {
    let mut params = fields.clone();
    params.insert("cusid".to_string(), self.config.cus_id.clone());
    params.insert("appid".to_string(), self.config.app_id.clone());
    params
      .entry("signtype".to_string())
      .or_insert_with(|| "RSA".to_string());
    if let Some(org_id) = &self.config.org_id {
      params.insert("orgid".to_string(), org_id.clone());
    }
    params
      .entry("version".to_string())
      .or_insert_with(|| "11".to_string());
    params
      .entry("randomstr".to_string())
      .or_insert_with(Self::random_str);
    let sign = sign_params(&self.config.signer, &params)?;
    params.insert("sign".to_string(), sign);
    Ok(params)
  }

  /// Verify a response JSON object signature (allinpay signs the sorted
  /// `k=v&...` canonical string excluding `sign`).
  pub fn verify_sign(&self, value: &Value) -> Result<()> {
    let object = value
      .as_object()
      .ok_or_else(|| Error::UnexpectedResponse("Allinpay response is not a JSON object".to_string()))?;
    let sign_value = object.get("sign").and_then(Value::as_str).unwrap_or_default();
    if sign_value.is_empty() {
      return Err(Error::signature("Allinpay response missing sign field"));
    }
    let mut params = BTreeMap::new();
    for (key, value) in object {
      if key == "sign" {
        continue;
      }
      if let Some(text) = value.as_str() {
        params.insert(key.clone(), text.to_string());
      } else if value.is_number() || value.is_boolean() {
        params.insert(key.clone(), value.to_string());
      }
    }
    let canonical = canonicalize(&params);
    self
      .config
      .verifier
      .verify(HashAlgorithm::Sha1, canonical.as_bytes(), sign_value)
  }

  async fn post(
    &self,
    path: &str,
    fields: BTreeMap<String, String>,
  ) -> Result<(Value, BTreeMap<String, String>)> {
    let params = self.build_params(&fields)?;
    let body = encode_params(&params);
    let request = HttpRequest::post(format!("{}{}", self.config.base_url, path))
      .header("content-type", "application/x-www-form-urlencoded;charset=utf-8")
      .header("accept", "application/json")
      .body(body.into_bytes());
    let response = self.http.send(request).await?;
    let text = response.text();
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "Allinpay gateway returned HTTP {}: {}",
        response.status,
        truncate(&text, 512)
      )));
    }
    let value: Value = serde_json::from_str(&text)?;
    if self.config.verify_response {
      self.verify_sign(&value)?;
    }
    let base = parse_error(&value);
    if base.retcode != "SUCCESS" {
      return Err(Error::Channel(ChannelError::new(
        if base.retcode.is_empty() {
          "unknown".to_string()
        } else {
          base.retcode.clone()
        },
        base.retmsg.clone(),
      )));
    }
    Ok((value, params))
  }

  // ------------------------------------------------------------------
  // Business APIs
  // ------------------------------------------------------------------

  /// `unitorder/pay` — unified pay.
  pub async fn pay(&self, fields: BTreeMap<String, String>) -> Result<PayRsp> {
    let (value, _) = self.post("/unitorder/pay", fields).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `unitorder/scanqrpay` — scan (auth code) pay.
  pub async fn scan_pay(&self, fields: BTreeMap<String, String>) -> Result<ScanPayRsp> {
    let (value, _) = self.post("/unitorder/scanqrpay", fields).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `unitorder/nativepay` — native (merchant-scan) pay.
  pub async fn native_pay(&self, fields: BTreeMap<String, String>) -> Result<NativePayRsp> {
    let (value, _) = self.post("/unitorder/nativepay", fields).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `unitorder/closenative` — close a native order.
  pub async fn native_close(&self, fields: BTreeMap<String, String>) -> Result<NativeCloseRsp> {
    let (value, _) = self.post("/unitorder/closenative", fields).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `tranx/query` — transaction query.
  pub async fn query(&self, fields: BTreeMap<String, String>) -> Result<ScanPayRsp> {
    let (value, _) = self.post("/tranx/query", fields).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `tranx/queryconfirm` — transaction confirmation query.
  pub async fn query_confirm(&self, fields: BTreeMap<String, String>) -> Result<QueryConfirmRsp> {
    let (value, _) = self.post("/tranx/queryconfirm", fields).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `tranx/refund` — refund.
  pub async fn refund_order(&self, fields: BTreeMap<String, String>) -> Result<RefundRsp> {
    let (value, _) = self.post("/tranx/refund", fields).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `tranx/cancel` — cancel a transaction.
  pub async fn cancel(&self, fields: BTreeMap<String, String>) -> Result<RefundRsp> {
    let (value, _) = self.post("/tranx/cancel", fields).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `unitorder/close` — close an order.
  pub async fn close(&self, fields: BTreeMap<String, String>) -> Result<CloseRsp> {
    let (value, _) = self.post("/unitorder/close", fields).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// Parse and verify an Allinpay asynchronous notification (form-urlencoded).
  pub fn parse_notify(&self, body: &[u8]) -> Result<BTreeMap<String, String>> {
    let mut params = BTreeMap::new();
    for (key, value) in form_urlencoded::parse(body) {
      params.insert(key.into_owned(), value.into_owned());
    }
    let sign_value = params
      .get("sign")
      .cloned()
      .filter(|s| !s.is_empty())
      .ok_or_else(|| Error::signature("Allinpay notify missing sign"))?;
    let canonical = canonicalize(&params);
    self
      .config
      .verifier
      .verify(HashAlgorithm::Sha1, canonical.as_bytes(), &sign_value)?;
    Ok(params)
  }

  /// Parse and verify a notification into the typed [`AllinpayNotify`].
  ///
  /// All url-decoded fields are kept in `fields`.
  pub fn parse_notify_data(&self, body: &[u8]) -> Result<AllinpayNotify> {
    let params = self.parse_notify(body)?;
    let mut notify: AllinpayNotify = serde_json::from_value(serde_json::to_value(&params)?)?;
    notify.fields = params;
    Ok(notify)
  }

  /// Verify a notification and translate it into a unified [`NotifyEvent`].
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    let params = self.parse_notify(&request.body)?;
    let trxstatus = params.get("trxstatus").cloned().unwrap_or_default();
    let state = map_trx_state(&trxstatus);
    let total_amount = params
      .get("trxamt")
      .and_then(|value| value.parse::<i64>().ok())
      .map(Amount::from_cents);
    Ok(NotifyEvent {
      channel: "allinpay".to_string(),
      event_type: trxstatus,
      out_trade_no: params.get("reqsn").cloned().unwrap_or_default(),
      trade_no: params.get("trxid").cloned(),
      state,
      total_amount,
      notify_id: None,
      raw: serde_json::to_value(&params)?,
    })
  }
}

/// Canonical Allinpay sign string: sorted `k=v` joined by `&`, excluding empty
/// values and `sign`.
pub fn canonicalize(params: &BTreeMap<String, String>) -> String {
  let mut out = String::new();
  for (key, value) in params {
    if key == "sign" || value.is_empty() {
      continue;
    }
    if !out.is_empty() {
      out.push('&');
    }
    out.push_str(key);
    out.push('=');
    out.push_str(value);
  }
  out
}

fn sign_params(signer: &rspay_core::crypto::RsaSigner, params: &BTreeMap<String, String>) -> Result<String> {
  let canonical = canonicalize(params);
  signer.sign(HashAlgorithm::Sha1, canonical.as_bytes())
}

fn encode_params(params: &BTreeMap<String, String>) -> String {
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (key, value) in params {
    serializer.append_pair(key, value);
  }
  serializer.finish()
}

fn parse_error(value: &Value) -> ErrorCode {
  ErrorCode {
    retcode: value
      .get("retcode")
      .and_then(Value::as_str)
      .unwrap_or_default()
      .to_string(),
    retmsg: value
      .get("retmsg")
      .and_then(Value::as_str)
      .unwrap_or_default()
      .to_string(),
    sign: value
      .get("sign")
      .and_then(Value::as_str)
      .unwrap_or_default()
      .to_string(),
    cusid: value
      .get("cusid")
      .and_then(Value::as_str)
      .unwrap_or_default()
      .to_string(),
    appid: value
      .get("appid")
      .and_then(Value::as_str)
      .unwrap_or_default()
      .to_string(),
  }
}

fn truncate(s: &str, max: usize) -> String {
  if s.chars().count() <= max {
    s.to_string()
  } else {
    let prefix: String = s.chars().take(max).collect();
    format!("{prefix}...")
  }
}

fn map_trx_state(status: &str) -> TradeState {
  match status {
    "0000" => TradeState::Paid,
    "3045" | "3077" | "3088" => TradeState::Closed,
    "2008" | "3081" => TradeState::Pending,
    "3" => TradeState::Refunded,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_state(status: &str) -> RefundState {
  match status {
    "0000" => RefundState::Success,
    "2008" => RefundState::Processing,
    other => RefundState::Unknown(other.to_string()),
  }
}

#[async_trait]
impl PaymentChannel for AllinpayClient {
  fn name(&self) -> &'static str {
    "allinpay"
  }

  async fn create_payment(&self, request: &CreatePaymentRequest) -> Result<CreatePaymentResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.amount.cents() <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let mut fields = BTreeMap::new();
    fields.insert("reqsn".to_string(), request.out_trade_no.clone());
    fields.insert("trxamt".to_string(), request.amount.cents().to_string());
    fields.insert("body".to_string(), request.subject.clone());
    let notify_url = request
      .notify_url
      .clone()
      .or_else(|| self.config.notify_url.clone());
    if let Some(url) = notify_url {
      fields.insert("notify_url".to_string(), url);
    }
    if let Some(extra) = request.extra.as_ref().and_then(Value::as_object) {
      for (key, value) in extra {
        let text = value.as_str().map_or_else(|| value.to_string(), str::to_string);
        fields.insert(key.clone(), text);
      }
    }
    let pay_type = fields
      .get("paytype")
      .cloned()
      .unwrap_or_else(|| match &request.scene {
        PaymentScene::Native => "W11".to_string(),
        PaymentScene::Jsapi { .. } => "W02".to_string(),
        PaymentScene::App => "W03".to_string(),
        PaymentScene::H5 | PaymentScene::Page => "W01".to_string(),
      });
    fields.insert("paytype".to_string(), pay_type.clone());
    if let PaymentScene::Jsapi { openid } = &request.scene {
      fields.insert("openid".to_string(), openid.clone());
    }
    let resp = self.pay(fields).await?;
    let payload = if !resp.payinfo.is_empty() {
      PaymentPayload::QrCode {
        code_url: resp.payinfo.clone(),
      }
    } else if !resp.trxid.is_empty() {
      PaymentPayload::PrepayId {
        prepay_id: resp.trxid.clone(),
      }
    } else {
      PaymentPayload::SdkParams {
        params: serde_json::json!({ "reqsn": resp.reqsn, "trxid": resp.trxid }),
      }
    };
    Ok(CreatePaymentResponse {
      out_trade_no: request.out_trade_no.clone(),
      payload,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    let mut fields = BTreeMap::new();
    if let Some(out_trade_no) = &request.out_trade_no {
      fields.insert("reqsn".to_string(), out_trade_no.clone());
    } else if let Some(trade_no) = &request.trade_no {
      fields.insert("trxid".to_string(), trade_no.clone());
    } else {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let resp = self.query(fields).await?;
    Ok(PaymentQueryResponse {
      out_trade_no: resp.reqsn.clone(),
      trade_no: Some(resp.trxid.clone()).filter(|s| !s.is_empty()),
      state: map_trx_state(&resp.trxstatus),
      total_amount: resp.trxamt.parse::<i64>().ok().map(Amount::from_cents),
      payer: Some(resp.acct.clone()).filter(|s| !s.is_empty()),
      paid_at: Some(resp.fintime.clone()).filter(|s| !s.is_empty()),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let mut fields = BTreeMap::new();
    fields.insert("oldreqsn".to_string(), request.out_trade_no.clone());
    self.close(fields).await?;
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
    let mut fields = BTreeMap::new();
    fields.insert("reqsn".to_string(), request.out_refund_no.clone());
    fields.insert("oldreqsn".to_string(), request.out_trade_no.clone());
    fields.insert("trxamt".to_string(), request.refund_amount.cents().to_string());
    if let Some(reason) = &request.reason {
      fields.insert("remark".to_string(), reason.clone());
    }
    let resp = self.refund_order(fields).await?;
    Ok(RefundResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(resp.trxid.clone()).filter(|s| !s.is_empty()),
      state: map_refund_state(&resp.trxstatus),
      refund_amount: request.refund_amount,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    let mut fields = BTreeMap::new();
    fields.insert("reqsn".to_string(), request.out_refund_no.clone());
    let resp = self.query(fields).await?;
    Ok(RefundQueryResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(resp.trxid.clone()).filter(|s| !s.is_empty()),
      state: map_refund_state(&resp.trxstatus),
      refund_amount: resp.trxamt.parse::<i64>().ok().map(Amount::from_cents),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    AllinpayClient::verify_notify(self, request)
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::text(200, "success")
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    let _ = reason;
    NotifyAck::text(200, "fail")
  }
}

#[allow(dead_code)]
fn _types_in_use(_: ErrorCode) {}

/// Convenience: current unix timestamp as string.
#[allow(dead_code)]
fn now_ts() -> String {
  Utc::now().timestamp().to_string()
}
