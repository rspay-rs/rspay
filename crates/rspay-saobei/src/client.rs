//! Saobei (扫呗) client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::{FixedOffset, Utc};
use rspay_core::{
  Amount, ChannelError, ClosePaymentRequest, CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient,
  HttpRequest, NotifyAck, NotifyEvent, NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse,
  PaymentScene, QueryPaymentRequest, QueryRefundRequest, RefundQueryResponse, RefundRequest, RefundResponse,
  RefundState, Result, TradeState,
};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::config::SaobeiConfig;
use crate::models::{BarcodePayRsp, MiniPayRsp, QueryRefundRsp, QueryRsp, RefundRsp, RspBase, SaobeiNotify};
use crate::sign;

/// Saobei client.
#[derive(Clone)]
pub struct SaobeiClient {
  config: SaobeiConfig,
  http: HttpClient,
}

impl std::fmt::Debug for SaobeiClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("SaobeiClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl SaobeiClient {
  /// Create a client from configuration.
  pub fn new(config: SaobeiConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self { config, http })
  }

  /// Access the client configuration.
  pub fn config(&self) -> &SaobeiConfig {
    &self.config
  }

  fn build_params(&self, fields: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut params = fields.clone();
    params
      .entry("pay_ver".to_string())
      .or_insert_with(|| self.config.pay_ver.clone());
    params
      .entry("service_id".to_string())
      .or_insert_with(|| self.config.service_id.clone());
    params
      .entry("merchant_no".to_string())
      .or_insert_with(|| self.config.merchant_no.clone());
    params
      .entry("terminal_id".to_string())
      .or_insert_with(|| self.config.terminal_id.clone());
    let signature = sign::sign(&params, &self.config.access_token);
    params.insert("key_sign".to_string(), signature);
    params
  }

  async fn call<T: DeserializeOwned>(
    &self,
    path: &str,
    fields: BTreeMap<String, String>,
  ) -> Result<(T, Value)> {
    let params = self.build_params(&fields);
    let body = serde_json::to_vec(&params)?;
    let request = HttpRequest::post(format!("{}{}", self.config.base_url, path))
      .header("content-type", "application/json;charset=utf-8")
      .header("accept", "application/json")
      .body(body);
    let response = self.http.send(request).await?;
    let text = response.text();
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "Saobei gateway returned HTTP {}: {}",
        response.status,
        truncate(&text, 512)
      )));
    }
    let value: Value = serde_json::from_str(&text)?;
    // Verify response signature (excluding key_sign).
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
    if let Some(key_sign) = map.get("key_sign").cloned().filter(|s| !s.is_empty()) {
      sign::verify(&map, &self.config.access_token, &key_sign)?;
    }
    let typed: T = serde_json::from_value(value.clone())?;
    Ok((typed, value))
  }

  /// Mini program pay (`/pay/open/minipay`).
  pub async fn mini_pay(&self, fields: BTreeMap<String, String>) -> Result<MiniPayRsp> {
    let (resp, _) = self.call::<MiniPayRsp>("/pay/open/minipay", fields).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Barcode (scan) pay (`/pay/open/barcodepay`).
  pub async fn barcode_pay(&self, fields: BTreeMap<String, String>) -> Result<BarcodePayRsp> {
    let (resp, _) = self.call::<BarcodePayRsp>("/pay/open/barcodepay", fields).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Query payment (`/pay/open/query`).
  pub async fn query(&self, fields: BTreeMap<String, String>) -> Result<QueryRsp> {
    let (resp, _) = self.call::<QueryRsp>("/pay/open/query", fields).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Refund (`/pay/open/refund`).
  pub async fn refund_order(&self, fields: BTreeMap<String, String>) -> Result<RefundRsp> {
    let (resp, _) = self.call::<RefundRsp>("/pay/open/refund", fields).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Query refund (`/pay/open/queryrefund`).
  pub async fn query_refund(&self, fields: BTreeMap<String, String>) -> Result<QueryRefundRsp> {
    let (resp, _) = self
      .call::<QueryRefundRsp>("/pay/open/queryrefund", fields)
      .await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  fn check_error(common: &RspBase) -> Result<()> {
    if common.is_success() {
      Ok(())
    } else {
      let code = if common.result_code.is_empty() {
        common.return_code.clone()
      } else {
        common.result_code.clone()
      };
      Err(Error::Channel(ChannelError::new(code, common.return_msg.clone())))
    }
  }

  /// Verify and parse a Saobei notification (JSON body).
  pub fn parse_notify(&self, body: &[u8]) -> Result<BTreeMap<String, String>> {
    let value: Value = serde_json::from_slice(body)?;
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
    let key_sign = map
      .get("key_sign")
      .cloned()
      .filter(|s| !s.is_empty())
      .ok_or_else(|| Error::signature("Saobei notify missing key_sign"))?;
    sign::verify(&map, &self.config.access_token, &key_sign)?;
    Ok(map)
  }

  /// Parse and verify a notification into the typed [`SaobeiNotify`].
  ///
  /// All notification fields are kept in `fields`.
  pub fn parse_notify_data(&self, body: &[u8]) -> Result<SaobeiNotify> {
    let params = self.parse_notify(body)?;
    let mut notify: SaobeiNotify = serde_json::from_value(serde_json::to_value(&params)?)?;
    notify.fields = params;
    Ok(notify)
  }

  /// Verify a notification and translate it into a unified [`NotifyEvent`].
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    let params = self.parse_notify(&request.body)?;
    let trade_state = params.get("trade_state").cloned().unwrap_or_default();
    let state = map_trade_state(&trade_state);
    let total_amount = params
      .get("total_fee")
      .and_then(|value| value.parse::<i64>().ok())
      .map(Amount::from_cents);
    Ok(NotifyEvent {
      channel: "saobei".to_string(),
      event_type: trade_state,
      out_trade_no: params.get("terminal_trace").cloned().unwrap_or_default(),
      trade_no: params.get("out_trade_no").cloned(),
      state,
      total_amount,
      notify_id: None,
      raw: serde_json::to_value(&params)?,
    })
  }
}

fn shanghai_time() -> String {
  let tz = FixedOffset::east_opt(8 * 3600).expect("valid +08:00 offset");
  Utc::now().with_timezone(&tz).format("%Y%m%d%H%M%S").to_string()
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
    "REFUND" => TradeState::Refunded,
    "NOTPAY" | "USERPAYING" => TradeState::Pending,
    "CLOSED" | "REVOKED" | "NOPAY" | "PAYERROR" => TradeState::Closed,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_state(state: &str) -> RefundState {
  match state {
    "SUCCESS" => RefundState::Success,
    "PROCESSING" => RefundState::Processing,
    "FAIL" | "CLOSED" => RefundState::Failed,
    other => RefundState::Unknown(other.to_string()),
  }
}

fn parse_fee(value: &str) -> Option<Amount> {
  value.parse::<i64>().ok().map(Amount::from_cents)
}

#[async_trait]
impl PaymentChannel for SaobeiClient {
  fn name(&self) -> &'static str {
    "saobei"
  }

  async fn create_payment(&self, request: &CreatePaymentRequest) -> Result<CreatePaymentResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.amount.cents() <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let mut fields = BTreeMap::new();
    fields.insert("terminal_trace".to_string(), request.out_trade_no.clone());
    fields.insert("terminal_time".to_string(), shanghai_time());
    fields.insert("total_fee".to_string(), request.amount.cents().to_string());
    fields.insert("terminal_ip".to_string(), "127.0.0.1".to_string());
    fields.insert("pay_type".to_string(), "010".to_string());
    if let Some(extra) = request.extra.as_ref().and_then(Value::as_object) {
      for (key, value) in extra {
        let text = value.as_str().map_or_else(|| value.to_string(), str::to_string);
        fields.insert(key.clone(), text);
      }
    }
    match &request.scene {
      PaymentScene::Jsapi { openid } => {
        fields.insert("open_id".to_string(), openid.clone());
        if !fields.contains_key("sub_appid") {
          fields.insert("sub_appid".to_string(), String::new());
        }
        let resp = self.mini_pay(fields).await?;
        let params = serde_json::json!({
          "appId": resp.app_id,
          "timeStamp": resp.time_stamp,
          "nonceStr": resp.nonce_str,
          "package": resp.package_str,
          "signType": resp.sign_type,
          "paySign": resp.pay_sign,
          "aliTradeNo": resp.ali_trade_no,
        });
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams { params },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::App => {
        if let Some(openid) = request
          .extra
          .as_ref()
          .and_then(|extra| extra.get("open_id"))
          .and_then(Value::as_str)
        {
          fields.insert("open_id".to_string(), openid.to_string());
        }
        if !fields.contains_key("sub_appid") {
          fields.insert("sub_appid".to_string(), String::new());
        }
        let resp = self.mini_pay(fields).await?;
        let params = serde_json::json!({
          "appId": resp.app_id,
          "timeStamp": resp.time_stamp,
          "nonceStr": resp.nonce_str,
          "package": resp.package_str,
          "signType": resp.sign_type,
          "paySign": resp.pay_sign,
          "aliTradeNo": resp.ali_trade_no,
        });
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams { params },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::Native | PaymentScene::H5 | PaymentScene::Page => {
        if let Some(auth_no) = request
          .extra
          .as_ref()
          .and_then(|extra| extra.get("auth_no"))
          .and_then(Value::as_str)
        {
          fields.insert("auth_no".to_string(), auth_no.to_string());
          let resp = self.barcode_pay(fields).await?;
          Ok(CreatePaymentResponse {
            out_trade_no: request.out_trade_no.clone(),
            payload: PaymentPayload::PrepayId {
              prepay_id: resp.out_trade_no.clone(),
            },
            raw: serde_json::to_value(&resp).ok(),
          })
        } else {
          Err(Error::invalid_param(
            "Saobei requires extra.auth_no for barcode pay; use PaymentScene::Jsapi for mini program pay",
          ))
        }
      }
    }
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    let mut fields = BTreeMap::new();
    if let Some(out_trade_no) = &request.out_trade_no {
      fields.insert("terminal_trace".to_string(), out_trade_no.clone());
      fields.insert("terminal_time".to_string(), shanghai_time());
    } else if let Some(trade_no) = &request.trade_no {
      fields.insert("out_trade_no".to_string(), trade_no.clone());
    } else {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    fields.insert("pay_type".to_string(), "010".to_string());
    let resp = self.query(fields).await?;
    Ok(PaymentQueryResponse {
      out_trade_no: resp.terminal_trace.clone(),
      trade_no: Some(resp.out_trade_no.clone()).filter(|s| !s.is_empty()),
      state: map_trade_state(&resp.trade_state),
      total_amount: parse_fee(&resp.total_fee),
      payer: Some(resp.user_id.clone()).filter(|s| !s.is_empty()),
      paid_at: Some(resp.pay_time.clone()).filter(|s| !s.is_empty()),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    Err(Error::invalid_param(
      "Saobei does not expose a close-order API; the order expires automatically",
    ))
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
    let mut fields = BTreeMap::new();
    fields.insert("terminal_trace".to_string(), request.out_refund_no.clone());
    fields.insert("terminal_time".to_string(), shanghai_time());
    fields.insert("out_trade_no".to_string(), request.out_trade_no.clone());
    fields.insert(
      "refund_fee".to_string(),
      request.refund_amount.cents().to_string(),
    );
    fields.insert("pay_type".to_string(), "010".to_string());
    let resp = self.refund_order(fields).await?;
    Ok(RefundResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(resp.out_refund_no.clone()).filter(|s| !s.is_empty()),
      state: RefundState::Success,
      refund_amount: parse_fee(&resp.refund_fee).unwrap_or(request.refund_amount),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let mut fields = BTreeMap::new();
    fields.insert("terminal_trace".to_string(), request.out_refund_no.clone());
    fields.insert("terminal_time".to_string(), shanghai_time());
    fields.insert("out_refund_no".to_string(), request.out_refund_no.clone());
    fields.insert("pay_type".to_string(), "010".to_string());
    let resp = self.query_refund(fields).await?;
    Ok(RefundQueryResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(resp.out_refund_no.clone()).filter(|s| !s.is_empty()),
      state: map_refund_state(&resp.refund_state),
      refund_amount: parse_fee(&resp.refund_fee),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    SaobeiClient::verify_notify(self, request)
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
fn _types_in_use(_: QueryRsp, _: BarcodePayRsp) {}
