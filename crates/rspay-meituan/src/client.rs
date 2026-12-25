//! Meituan Pay (美团支付) client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use rspay_core::{
  Amount, ChannelError, ClosePaymentRequest, CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient,
  HttpRequest, NotifyAck, NotifyEvent, NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse,
  PaymentScene, QueryPaymentRequest, QueryRefundRequest, RefundQueryResponse, RefundRequest, RefundResponse,
  RefundState, Result, TradeState,
};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::config::{CASHIER_BASE_URL, MeituanConfig};
use crate::models::{
  MeituanResponse, MicropayResponse, NotifyPayload, OrderActionResponse, PrecreateResponse,
  QueryRefundResponse, QueryResponse, RefundResponse as MeituanRefundResponse,
};
use crate::sign;

/// Meituan Pay API paths.
mod endpoints {
  pub(super) const PRECREATE: &str = "/api/precreate";
  pub(super) const MICROPAY: &str = "/api/pay/micropay";
  pub(super) const QUERY: &str = "/api/pay/query";
  pub(super) const REFUND: &str = "/api/refund";
  pub(super) const REFUND_QUERY: &str = "/api/refund/query";
  pub(super) const CANCEL: &str = "/api/cancel";
  pub(super) const CLOSE: &str = "/api/close";
}

/// Meituan Pay client.
#[derive(Clone)]
pub struct MeituanClient {
  config: MeituanConfig,
  http: HttpClient,
}

impl std::fmt::Debug for MeituanClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("MeituanClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl MeituanClient {
  /// Create a client from configuration.
  pub fn new(config: MeituanConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self { config, http })
  }

  /// Access the client configuration.
  pub fn config(&self) -> &MeituanConfig {
    &self.config
  }

  fn random_nonce() -> String {
    use rand::RngExt;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::rng();
    (0..32)
      .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
      .collect()
  }

  /// Build the signed request map from a set of business fields.
  pub fn build_params(&self, fields: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut params = fields.clone();
    params
      .entry("appId".to_string())
      .or_insert_with(|| self.config.app_id.clone());
    params
      .entry("merchantId".to_string())
      .or_insert_with(|| self.config.merchant_id.clone());
    params
      .entry("random".to_string())
      .or_insert_with(Self::random_nonce);
    params.remove("sign");
    let signature = sign::sign(&params, &self.config.app_secret);
    params.insert("sign".to_string(), signature);
    params
  }

  /// Send a signed JSON request and deserialize the response.
  async fn call<T: DeserializeOwned>(
    &self,
    path: &str,
    fields: BTreeMap<String, String>,
  ) -> Result<(T, Value)> {
    let params = self.build_params(&fields);
    let body = serde_json::to_vec(&params)?;
    let request = HttpRequest::post(format!("{}{path}", self.config.base_url))
      .header("content-type", "application/json;charset=utf-8")
      .header("accept", "application/json")
      .body(body);
    let response = self.http.send(request).await?;
    let text = response.text();
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "Meituan gateway returned HTTP {}: {}",
        response.status,
        truncate(&text, 512)
      )));
    }
    let value: Value = serde_json::from_str(&text)?;
    if self.config.verify_response {
      let map = value_to_map(&value);
      if let Some(sign_value) = map.get("sign").filter(|s| !s.is_empty()) {
        sign::verify(&map, &self.config.app_secret, sign_value)?;
      }
    }
    Self::check_business(&value)?;
    let typed: T = serde_json::from_value(value.clone())?;
    Ok((typed, value))
  }

  fn check_business(value: &Value) -> Result<()> {
    let status = value.get("status").and_then(Value::as_str).unwrap_or_default();
    if status.eq_ignore_ascii_case("SUCCESS") {
      return Ok(());
    }
    let err_code = value
      .get("errCode")
      .or_else(|| value.get("err_code"))
      .and_then(Value::as_str)
      .unwrap_or(status)
      .to_string();
    let err_msg = value
      .get("errMsg")
      .or_else(|| value.get("err_msg"))
      .or_else(|| value.get("subMsg"))
      .and_then(Value::as_str)
      .unwrap_or_default()
      .to_string();
    Err(Error::Channel(ChannelError::new(err_code, err_msg)))
  }

  /// `POST /api/precreate` — precreate an order.
  pub async fn precreate(&self, fields: BTreeMap<String, String>) -> Result<PrecreateResponse> {
    let (resp, _) = self
      .call::<PrecreateResponse>(endpoints::PRECREATE, fields)
      .await?;
    Ok(resp)
  }

  /// `POST /api/pay/micropay` — barcode (付款码) payment.
  ///
  /// `wxSubAppId` is excluded from signing (reference behavior).
  pub async fn micropay(&self, mut fields: BTreeMap<String, String>) -> Result<MicropayResponse> {
    fields.remove("sign");
    let sub_app_id = fields.remove("wxSubAppId");
    let mut params = self.build_params(&fields);
    if let Some(sub_app_id) = sub_app_id {
      params.insert("wxSubAppId".to_string(), sub_app_id);
    }
    let body = serde_json::to_vec(&params)?;
    let request = HttpRequest::post(format!("{}{}", self.config.base_url, endpoints::MICROPAY))
      .header("content-type", "application/json;charset=utf-8")
      .header("accept", "application/json")
      .body(body);
    let response = self.http.send(request).await?;
    let text = response.text();
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "Meituan gateway returned HTTP {}: {}",
        response.status,
        truncate(&text, 512)
      )));
    }
    let value: Value = serde_json::from_str(&text)?;
    if self.config.verify_response {
      let map = value_to_map(&value);
      if let Some(sign_value) = map.get("sign").filter(|s| !s.is_empty()) {
        sign::verify(&map, &self.config.app_secret, sign_value)?;
      }
    }
    Self::check_business(&value)?;
    let typed: MicropayResponse = serde_json::from_value(value)?;
    Ok(typed)
  }

  /// `POST /api/pay/query` — query an order.
  pub async fn query_order(&self, fields: BTreeMap<String, String>) -> Result<QueryResponse> {
    let (resp, _) = self.call::<QueryResponse>(endpoints::QUERY, fields).await?;
    Ok(resp)
  }

  /// `POST /api/refund` — refund an order.
  pub async fn refund_order(&self, fields: BTreeMap<String, String>) -> Result<MeituanRefundResponse> {
    let (resp, _) = self
      .call::<MeituanRefundResponse>(endpoints::REFUND, fields)
      .await?;
    Ok(resp)
  }

  /// `POST /api/refund/query` — query a refund.
  pub async fn query_refund_order(&self, fields: BTreeMap<String, String>) -> Result<QueryRefundResponse> {
    let (resp, _) = self
      .call::<QueryRefundResponse>(endpoints::REFUND_QUERY, fields)
      .await?;
    Ok(resp)
  }

  /// `POST /api/cancel` — cancel an order.
  pub async fn cancel_order(&self, fields: BTreeMap<String, String>) -> Result<OrderActionResponse> {
    let (resp, _) = self
      .call::<OrderActionResponse>(endpoints::CANCEL, fields)
      .await?;
    Ok(resp)
  }

  /// `POST /api/close` — close an order.
  pub async fn close_order(&self, fields: BTreeMap<String, String>) -> Result<OrderActionResponse> {
    let (resp, _) = self.call::<OrderActionResponse>(endpoints::CLOSE, fields).await?;
    Ok(resp)
  }

  /// Parse and verify a Meituan Pay asynchronous notification.
  ///
  /// Notifications arrive as `application/x-www-form-urlencoded` form fields
  /// (JSON is also accepted). When a `sign` field is present it is verified
  /// with the app secret; unsigned notifications are rejected unless
  /// `verify_response` was disabled.
  pub fn parse_notify(&self, body: &[u8]) -> Result<NotifyPayload> {
    let text =
      std::str::from_utf8(body).map_err(|_| Error::invalid_param("Meituan notify body is not UTF-8"))?;
    let trimmed = text.trim();
    let map: BTreeMap<String, String> = if trimmed.starts_with('{') {
      let value: Value = serde_json::from_str(trimmed)?;
      value_to_map(&value)
    } else {
      form_urlencoded::parse(trimmed.as_bytes())
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect()
    };
    if self.config.verify_response {
      let sign_value = map
        .get("sign")
        .cloned()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Error::signature("Meituan notify missing sign field"))?;
      sign::verify(&map, &self.config.app_secret, &sign_value)?;
    }
    Ok(NotifyPayload {
      out_trade_no: map.get("outTradeNo").cloned().unwrap_or_default(),
      transaction_id: map.get("transactionId").cloned().unwrap_or_default(),
      total_fee: map.get("totalFee").cloned().unwrap_or_default(),
      order_status: map
        .get("orderStatus")
        .or_else(|| map.get("status"))
        .cloned()
        .unwrap_or_default(),
      channel: map.get("channel").cloned().unwrap_or_default(),
      notify_time: map.get("notifyTime").cloned().unwrap_or_default(),
      fields: map,
    })
  }

  /// Verify a notification and translate it into a unified [`NotifyEvent`].
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    let payload = self.parse_notify(&request.body)?;
    let state = map_order_status(&payload.order_status);
    let total_amount = payload.total_fee.parse::<i64>().ok().map(Amount::from_cents);
    Ok(NotifyEvent {
      channel: "meituan".to_string(),
      event_type: payload.order_status.clone(),
      out_trade_no: payload.out_trade_no.clone(),
      trade_no: Some(payload.transaction_id.clone()).filter(|s| !s.is_empty()),
      state,
      total_amount,
      notify_id: None,
      raw: serde_json::to_value(&payload)?,
    })
  }
}

fn value_to_map(value: &Value) -> BTreeMap<String, String> {
  let mut map = BTreeMap::new();
  if let Some(object) = value.as_object() {
    for (key, item) in object {
      if let Some(text) = item.as_str() {
        map.insert(key.clone(), text.to_string());
      } else if item.is_number() || item.is_boolean() {
        map.insert(key.clone(), item.to_string());
      }
    }
  }
  map
}

fn map_order_status(status: &str) -> TradeState {
  match status.to_ascii_uppercase().as_str() {
    "ORDER_SUCCESS" | "SUCCESS" | "TRADE_SUCCESS" => TradeState::Paid,
    "ORDER_PAYING" | "ORDER_CREATED" | "WAIT_PAY" | "NOTPAY" | "USERPAYING" => TradeState::Pending,
    "ORDER_CLOSE" | "ORDER_FAILED" | "CLOSED" | "FAILED" | "CANCEL" => TradeState::Closed,
    "ORDER_REFUNDED" | "REFUND" | "REFUNDED" => TradeState::Refunded,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_status(status: &str) -> RefundState {
  match status.to_ascii_uppercase().as_str() {
    "ORDER_SUCCESS" | "SUCCESS" | "REFUND_SUCCESS" => RefundState::Success,
    "ORDER_PAYING" | "PROCESSING" | "REFUNDING" => RefundState::Processing,
    "ORDER_CLOSE" | "ORDER_FAILED" | "FAILED" | "REFUND_FAILED" => RefundState::Failed,
    other => RefundState::Unknown(other.to_string()),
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

fn merge_extra(fields: &mut BTreeMap<String, String>, extra: Option<&Value>) {
  if let Some(object) = extra.and_then(Value::as_object) {
    for (key, value) in object {
      let text = match value {
        Value::Null => continue,
        Value::String(s) => s.clone(),
        other => other.to_string(),
      };
      if !text.is_empty() {
        fields.insert(key.clone(), text);
      }
    }
  }
}

fn expire_minutes(timeout_express: Option<&str>) -> Option<String> {
  let expr = timeout_express?.trim();
  if expr.is_empty() {
    return None;
  }
  let (digits, is_hours, is_seconds) = match expr.chars().last()? {
    'h' | 'H' => (&expr[..expr.len() - 1], true, false),
    'm' | 'M' => (&expr[..expr.len() - 1], false, false),
    's' | 'S' => (&expr[..expr.len() - 1], false, true),
    _ => (expr, false, false),
  };
  let value: i64 = digits.parse().ok()?;
  let minutes = if is_hours {
    value * 60
  } else if is_seconds {
    (value + 59) / 60
  } else {
    value
  };
  Some(minutes.max(1).to_string())
}

#[async_trait]
impl PaymentChannel for MeituanClient {
  fn name(&self) -> &'static str {
    "meituan"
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
      .unwrap_or_default();
    let mut fields = BTreeMap::new();
    fields.insert("outTradeNo".to_string(), request.out_trade_no.clone());
    fields.insert("totalFee".to_string(), request.amount.cents().to_string());
    fields.insert("subject".to_string(), request.subject.clone());
    fields.insert(
      "body".to_string(),
      request.body.clone().unwrap_or_else(|| request.subject.clone()),
    );
    fields.insert(
      "expireMinutes".to_string(),
      expire_minutes(request.timeout_express.as_deref()).unwrap_or_else(|| "5".to_string()),
    );
    if !notify_url.is_empty() {
      fields.insert("notifyUrl".to_string(), notify_url);
    }
    merge_extra(&mut fields, request.extra.as_ref());

    match &request.scene {
      PaymentScene::Native => {
        fields
          .entry("tradeType".to_string())
          .or_insert_with(|| "NATIVE".to_string());
        fields
          .entry("channel".to_string())
          .or_insert_with(|| "wx_scan_pay".to_string());
        let resp = self.precreate(fields).await?;
        let code_url = if !resp.qr_code.is_empty() {
          resp.qr_code.clone()
        } else if let Some(url) = resp.common.fields.get("codeUrl").filter(|s| !s.is_empty()) {
          url.clone()
        } else {
          return Err(Error::UnexpectedResponse(
            "Meituan precreate response missing qrCode".to_string(),
          ));
        };
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::QrCode { code_url },
          raw: Some(serde_json::to_value(&resp)?),
        })
      }
      PaymentScene::Jsapi { openid } => {
        fields
          .entry("tradeType".to_string())
          .or_insert_with(|| "JSAPI".to_string());
        fields
          .entry("channel".to_string())
          .or_insert_with(|| "wx_scan_pay".to_string());
        fields.insert("openId".to_string(), openid.clone());
        if let Some(return_url) = &request.return_url {
          fields.insert("return_url".to_string(), return_url.clone());
        }
        let resp = self.precreate(fields).await?;
        let mut cashier = format!(
          "{CASHIER_BASE_URL}?bizId={}&appId={}&nonceStr={}&prepay_id={}&paySign={}&timeStamp={}&signType={}",
          urlencode(&self.config.app_id),
          urlencode(&resp.app_id),
          urlencode(&resp.nonce_str),
          urlencode(&resp.prepay_id),
          urlencode(&resp.pay_sign),
          urlencode(&resp.time_stamp),
          urlencode(&resp.sign_type),
        );
        if let Some(return_url) = &request.return_url {
          cashier.push_str("&redirect_uri=");
          cashier.push_str(&urlencode(return_url));
        }
        let params = serde_json::json!({
          "prepay_id": resp.prepay_id,
          "paySign": resp.pay_sign,
          "timeStamp": resp.time_stamp,
          "nonceStr": resp.nonce_str,
          "signType": resp.sign_type,
          "appId": resp.app_id,
          "payUrl": cashier,
        });
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams { params },
          raw: Some(serde_json::to_value(&resp)?),
        })
      }
      PaymentScene::App => {
        fields
          .entry("tradeType".to_string())
          .or_insert_with(|| "APP".to_string());
        fields
          .entry("channel".to_string())
          .or_insert_with(|| "wx_scan_pay".to_string());
        let resp = self.precreate(fields).await?;
        let params = serde_json::json!({
          "prepay_id": resp.prepay_id,
          "paySign": resp.pay_sign,
          "timeStamp": resp.time_stamp,
          "nonceStr": resp.nonce_str,
          "signType": resp.sign_type,
          "appId": resp.app_id,
          "tradeNo": resp.trade_no,
        });
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams { params },
          raw: Some(serde_json::to_value(&resp)?),
        })
      }
      PaymentScene::H5 | PaymentScene::Page => {
        fields
          .entry("tradeType".to_string())
          .or_insert_with(|| "WAP".to_string());
        fields
          .entry("channel".to_string())
          .or_insert_with(|| "wx_scan_pay".to_string());
        let resp = self.precreate(fields).await?;
        let url = resp
          .common
          .fields
          .get("payUrl")
          .or_else(|| resp.common.fields.get("codeUrl"))
          .filter(|s| !s.is_empty())
          .cloned()
          .or_else(|| {
            if resp.qr_code.is_empty() {
              None
            } else {
              Some(resp.qr_code.clone())
            }
          })
          .ok_or_else(|| {
            Error::UnexpectedResponse("Meituan precreate response missing payUrl".to_string())
          })?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::RedirectUrl { url },
          raw: Some(serde_json::to_value(&resp)?),
        })
      }
    }
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    let out_trade_no = request
      .out_trade_no
      .clone()
      .ok_or_else(|| Error::invalid_param("Meituan query requires out_trade_no"))?;
    let mut fields = BTreeMap::new();
    fields.insert("outTradeNo".to_string(), out_trade_no.clone());
    let resp = self.query_order(fields).await?;
    Ok(PaymentQueryResponse {
      out_trade_no: if resp.out_trade_no.is_empty() {
        out_trade_no
      } else {
        resp.out_trade_no.clone()
      },
      trade_no: Some(resp.trade_no.clone()).filter(|s| !s.is_empty()),
      state: map_order_status(&resp.order_status),
      total_amount: resp.total_fee.parse::<i64>().ok().map(Amount::from_cents),
      payer: Some(resp.user_id.clone()).filter(|s| !s.is_empty()),
      paid_at: Some(resp.pay_time.clone()).filter(|s| !s.is_empty()),
      raw: Some(serde_json::to_value(&resp)?),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let mut fields = BTreeMap::new();
    fields.insert("outTradeNo".to_string(), request.out_trade_no.clone());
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
    let mut fields = BTreeMap::new();
    fields.insert("outTradeNo".to_string(), request.out_trade_no.clone());
    fields.insert("refundFee".to_string(), request.refund_amount.cents().to_string());
    fields.insert("refundNo".to_string(), request.out_refund_no.clone());
    if let Some(reason) = &request.reason {
      fields.insert("refundReason".to_string(), reason.clone());
    }
    merge_extra(&mut fields, request.extra.as_ref());
    let resp = self.refund_order(fields).await?;
    let refund_amount = resp
      .refund_fee
      .parse::<i64>()
      .ok()
      .map_or(request.refund_amount, Amount::from_cents);
    Ok(RefundResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(resp.refund_no.clone()).filter(|s| !s.is_empty()),
      state: map_refund_status(&resp.order_status),
      refund_amount,
      raw: Some(serde_json::to_value(&resp)?),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_trade_no.trim().is_empty() || request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "out_trade_no and out_refund_no must not be empty",
      ));
    }
    let mut fields = BTreeMap::new();
    fields.insert("outTradeNo".to_string(), request.out_trade_no.clone());
    fields.insert("refundNo".to_string(), request.out_refund_no.clone());
    let resp = self.query_refund_order(fields).await?;
    Ok(RefundQueryResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(resp.refund_no.clone()).filter(|s| !s.is_empty()),
      state: map_refund_status(&resp.order_status),
      refund_amount: resp.refund_fee.parse::<i64>().ok().map(Amount::from_cents),
      raw: Some(serde_json::to_value(&resp)?),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    MeituanClient::verify_notify(self, request)
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::json(200, r#"{"status":"SUCCESS"}"#)
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    let _ = reason;
    NotifyAck::json(200, r#"{"status":"FAIL"}"#)
  }
}

fn urlencode(input: &str) -> String {
  form_urlencoded::byte_serialize(input.as_bytes()).collect()
}

/// Keep the common response envelope type referenced for API compatibility.
#[allow(dead_code)]
fn _types_in_use(_: MeituanResponse) {}
