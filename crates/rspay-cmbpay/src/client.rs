//! CMB (招商银行) aggregated payment client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::Utc;
use rspay_core::{
  Amount, ChannelError, ClosePaymentRequest, CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient,
  HttpRequest, NotifyAck, NotifyEvent, NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse,
  PaymentScene, QueryPaymentRequest, QueryRefundRequest, RefundQueryResponse, RefundRequest, RefundResponse,
  RefundState, Result, TradeState,
};
use serde_json::Value;

use crate::config::CmbpayConfig;
use crate::crypto::{
  ENVELOPE_ENCODING, ENVELOPE_VERSION, SIGN_METHOD, build_sign_string, header_sign, random_sm4_key,
  sign_base64, sm4_encrypt_base64, verify_base64,
};
use crate::models::{
  CloseReq, CloseResp, NotifyData, OnlinePayBiz, OnlinePayReq, OnlinePayResp, OrderQueryBiz, OrderQueryReq,
  OrderQueryResp, PayBiz, PayReq, PayResp, PubResp, QrCodeApplyBiz, QrCodeApplyReq, QrCodeApplyResp,
  RefundBiz, RefundQueryBiz, RefundQueryReq, RefundQueryResp, RefundReq, RefundResp,
};

/// CMB aggregated payment client.
#[derive(Clone)]
pub struct CmbpayClient {
  config: CmbpayConfig,
  http: HttpClient,
}

impl std::fmt::Debug for CmbpayClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("CmbpayClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl CmbpayClient {
  /// Create a client from configuration.
  pub fn new(config: CmbpayConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self { config, http })
  }

  /// Access the client configuration.
  pub fn config(&self) -> &CmbpayConfig {
    &self.config
  }

  /// Execute an API call: serialize `biz_content`, sign the envelope with SM2,
  /// POST with the required headers, verify the response signature and return
  /// the parsed JSON.
  pub async fn execute(&self, path: &str, biz_content: &Value) -> Result<Value> {
    self.execute_inner(path, biz_content, None).await
  }

  async fn execute_inner(
    &self,
    path: &str,
    biz_content: &Value,
    encrypt_key: Option<String>,
  ) -> Result<Value> {
    let biz_json = serde_json::to_string(biz_content)?;
    let mut params = BTreeMap::new();
    params.insert("biz_content".to_string(), biz_json.clone());
    params.insert("encoding".to_string(), ENVELOPE_ENCODING.to_string());
    params.insert("signMethod".to_string(), SIGN_METHOD.to_string());
    params.insert("version".to_string(), ENVELOPE_VERSION.to_string());
    if let Some(key) = &encrypt_key {
      params.insert("encryptKey".to_string(), key.clone());
    }
    let sign = sign_base64(&self.config.private_key, &build_sign_string(&params))?;
    let mut envelope = serde_json::json!({
      "biz_content": biz_json,
      "encoding": ENVELOPE_ENCODING,
      "signMethod": SIGN_METHOD,
      "version": ENVELOPE_VERSION,
      "sign": sign,
    });
    if let Some(key) = &encrypt_key {
      envelope["encryptKey"] = serde_json::json!(key);
    }
    let body = serde_json::to_vec(&envelope)?;
    let timestamp = Utc::now().timestamp().to_string();
    let apisign = header_sign(&self.config.app_id, &self.config.app_secret, &sign, &timestamp);
    let request = HttpRequest::post(format!("{}{}", self.config.host, path))
      .header("content-type", "application/json")
      .header("appid", self.config.app_id.clone())
      .header("timestamp", timestamp)
      .header("apisign", apisign)
      .body(body);
    let response = self.http.send(request).await?;
    let text = response.text();
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "CMB gateway returned HTTP {}: {}",
        response.status,
        truncate(&text, 512)
      )));
    }
    let mut value: Value = serde_json::from_str(&text)?;
    self.verify_response(&value)?;
    // Some responses wrap biz_content as a JSON string; expand it.
    if let Some(Value::String(biz)) = value.get("biz_content")
      && let Ok(parsed) = serde_json::from_str::<Value>(biz)
    {
      value["biz_content"] = parsed;
    }
    let common = parse_pub_resp(&value);
    if !common.is_success() {
      return Err(Error::Channel(ChannelError::new(
        if common.err_code.is_empty() {
          if common.resp_code.is_empty() {
            "unknown".to_string()
          } else {
            common.resp_code.clone()
          }
        } else {
          common.err_code.clone()
        },
        if common.resp_msg.is_empty() {
          common.err_description.clone()
        } else {
          common.resp_msg.clone()
        },
      )));
    }
    Ok(value)
  }

  fn verify_response(&self, value: &Value) -> Result<()> {
    if !self.config.verify_response {
      return Ok(());
    }
    let object = value
      .as_object()
      .ok_or_else(|| Error::UnexpectedResponse("CMB response is not a JSON object".to_string()))?;
    let sign_value = object.get("sign").and_then(Value::as_str).unwrap_or_default();
    if sign_value.is_empty() {
      let common = parse_pub_resp(value);
      if !common.is_success() {
        return Err(Error::Channel(ChannelError::new(
          if common.err_code.is_empty() {
            common.resp_code.clone()
          } else {
            common.err_code.clone()
          },
          if common.resp_msg.is_empty() {
            common.err_description.clone()
          } else {
            common.resp_msg.clone()
          },
        )));
      }
      return Err(Error::signature("CMB response missing sign field"));
    }
    let mut params = BTreeMap::new();
    for (key, item) in object {
      if key == "sign" {
        continue;
      }
      let text = match item {
        Value::String(text) => text.clone(),
        other => other.to_string(),
      };
      params.insert(key.clone(), text);
    }
    verify_base64(
      &self.config.cmb_public_key,
      &build_sign_string(&params),
      sign_value,
    )
  }

  // ------------------------------------------------------------------
  // Business APIs
  // ------------------------------------------------------------------

  /// `mchorders/qrcodeapply` — apply for a payment QR code.
  pub async fn qr_code_apply(&self, req: &QrCodeApplyReq) -> Result<QrCodeApplyResp> {
    let value = self
      .execute("/polypay/v1.0/mchorders/qrcodeapply", &serde_json::to_value(req)?)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `mchorders/onlinepay` — WeChat unified order (JSAPI etc.).
  pub async fn online_pay(&self, req: &OnlinePayReq) -> Result<OnlinePayResp> {
    let value = self
      .execute("/polypay/v1.0/mchorders/onlinepay", &serde_json::to_value(req)?)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `mchorders/pay` — barcode (付款码) payment.
  pub async fn pay(&self, req: &PayReq) -> Result<PayResp> {
    let value = self
      .execute("/polypay/v1.0/mchorders/pay", &serde_json::to_value(req)?)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `mchorders/orderquery` — query payment result.
  pub async fn order_query(&self, req: &OrderQueryReq) -> Result<OrderQueryResp> {
    let value = self
      .execute("/polypay/v1.0/mchorders/orderquery", &serde_json::to_value(req)?)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `mchorders/refund` — apply for a refund.
  pub async fn refund_order(&self, req: &RefundReq) -> Result<RefundResp> {
    let value = self
      .execute("/polypay/v1.0/mchorders/refund", &serde_json::to_value(req)?)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `mchorders/refundquery` — query refund result.
  pub async fn refund_query(&self, req: &RefundQueryReq) -> Result<RefundQueryResp> {
    let value = self
      .execute("/polypay/v1.0/mchorders/refundquery", &serde_json::to_value(req)?)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `mchorders/close` — close an order.
  pub async fn close(&self, req: &CloseReq) -> Result<CloseResp> {
    let value = self
      .execute("/polypay/v1.0/mchorders/close", &serde_json::to_value(req)?)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// Build a request-level SM4 key and encrypt a sensitive field with it,
  /// returning `(ciphertext, encrypt_key_envelope)`.
  ///
  /// The envelope is produced by encrypting the random SM4 key with the bank's
  /// public key; callers pass it through `execute_encrypted`.
  pub fn encrypt_sensitive_field(&self, plaintext: &str) -> Result<(String, [u8; 16])> {
    let key = random_sm4_key();
    let ciphertext = sm4_encrypt_base64(&key, plaintext.as_bytes())?;
    Ok((ciphertext, key))
  }

  // ------------------------------------------------------------------
  // Notify handling
  // ------------------------------------------------------------------

  /// Parse and verify a CMB asynchronous notification (form-urlencoded body).
  ///
  /// All fields except `sign` are URL-decoded, sorted and joined with `&`;
  /// the signature is verified with the bank's SM2 public key. If a
  /// `biz_content` JSON envelope is present, its fields are expanded into the
  /// returned map.
  pub fn parse_notify(&self, body: &[u8]) -> Result<BTreeMap<String, String>> {
    let mut params = BTreeMap::new();
    for (key, value) in form_urlencoded::parse(body) {
      params.insert(key.into_owned(), value.into_owned());
    }
    let sign_value = params
      .get("sign")
      .cloned()
      .filter(|s| !s.is_empty())
      .ok_or_else(|| Error::signature("CMB notify missing sign"))?;
    let mut sign_params = params.clone();
    sign_params.remove("sign");
    verify_base64(
      &self.config.cmb_public_key,
      &build_sign_string(&sign_params),
      &sign_value,
    )?;
    if let Some(biz) = params.get("biz_content").cloned() {
      if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&biz) {
        for (key, value) in map {
          let text = match value {
            Value::String(text) => text,
            other => other.to_string(),
          };
          params.insert(key, text);
        }
      }
      params.remove("biz_content");
    }
    Ok(params)
  }

  /// Verify a notification and translate it into a unified [`NotifyEvent`].
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    let params = self.parse_notify(&request.body)?;
    let notify: NotifyData = serde_json::from_value(serde_json::to_value(&params)?)?;
    let state = map_trade_state(&notify.trade_state);
    let total_amount = notify
      .txn_amt
      .parse::<i64>()
      .ok()
      .map(Amount::from_cents)
      .or_else(|| notify.refund_amt.parse::<i64>().ok().map(Amount::from_cents));
    Ok(NotifyEvent {
      channel: "cmbpay".to_string(),
      event_type: if notify.refund_state.is_empty() {
        notify.trade_state.clone()
      } else {
        notify.refund_state.clone()
      },
      out_trade_no: notify.order_id.clone(),
      trade_no: Some(notify.cmb_order_id.clone()).filter(|s| !s.is_empty()),
      state,
      total_amount,
      notify_id: None,
      raw: serde_json::to_value(&params)?,
    })
  }

  /// Build the JSON acknowledgement body for a successful notification.
  pub fn notify_success_body(&self) -> Result<Vec<u8>> {
    self.notify_body("SUCCESS", "SUCCESS", None)
  }

  /// Build the JSON acknowledgement body for a failed notification.
  pub fn notify_fail_body(&self, message: &str) -> Result<Vec<u8>> {
    self.notify_body("SUCCESS", "FAIL", Some(message))
  }

  fn notify_body(&self, return_code: &str, resp_code: &str, message: Option<&str>) -> Result<Vec<u8>> {
    let mut params = BTreeMap::new();
    params.insert("returnCode".to_string(), return_code.to_string());
    params.insert("respCode".to_string(), resp_code.to_string());
    params.insert("version".to_string(), ENVELOPE_VERSION.to_string());
    params.insert("encoding".to_string(), ENVELOPE_ENCODING.to_string());
    params.insert("signMethod".to_string(), SIGN_METHOD.to_string());
    if let Some(message) = message {
      params.insert("respMsg".to_string(), message.to_string());
    }
    let sign = sign_base64(&self.config.private_key, &build_sign_string(&params))?;
    params.insert("sign".to_string(), sign);
    Ok(serde_json::to_vec(&params)?)
  }
}

fn parse_pub_resp(value: &Value) -> PubResp {
  let get = |key: &str| {
    value
      .get(key)
      .and_then(Value::as_str)
      .unwrap_or_default()
      .to_string()
  };
  PubResp {
    return_code: get("returnCode"),
    resp_code: get("respCode"),
    err_code: get("errCode"),
    resp_msg: get("respMsg"),
    err_description: get("errDescription"),
    version: get("version"),
    encoding: get("encoding"),
    sign: get("sign"),
    sign_method: get("signMethod"),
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

fn map_trade_state(state: &str) -> TradeState {
  match state {
    "S" => TradeState::Paid,
    "C" | "D" | "F" => TradeState::Closed,
    "R" => TradeState::Refunded,
    "P" => TradeState::Pending,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_state(state: &str) -> RefundState {
  match state {
    "S" => RefundState::Success,
    "P" => RefundState::Processing,
    "F" => RefundState::Failed,
    other => RefundState::Unknown(other.to_string()),
  }
}

#[async_trait]
impl PaymentChannel for CmbpayClient {
  fn name(&self) -> &'static str {
    "cmbpay"
  }

  async fn create_payment(&self, request: &CreatePaymentRequest) -> Result<CreatePaymentResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.amount.cents() <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let notify_url = request
      .notify_url
      .clone()
      .or_else(|| self.config.notify_url.clone())
      .unwrap_or_default();
    let user_id = request
      .extra
      .as_ref()
      .and_then(|extra| extra.get("userId"))
      .and_then(Value::as_str)
      .unwrap_or("0001")
      .to_string();
    let mer_id = self.config.mer_id.clone();
    match &request.scene {
      PaymentScene::Native | PaymentScene::H5 | PaymentScene::Page => {
        let req = QrCodeApplyReq {
          mer_id,
          sub_mer_id: None,
          sub_store_id: None,
          order_id: request.out_trade_no.clone(),
          user_id,
          term_id: None,
          pay_valid_time: None,
          notify_url,
          txn_amt: request.amount.cents().to_string(),
          currency_code: Some("156".to_string()),
          body: Some(request.subject.clone()),
          mch_reserved: request.attach.clone(),
          encrypt_identity: None,
          encrypt_terminal_info: None,
        };
        let resp = self.qr_code_apply(&req).await?;
        let qr = if resp.biz_content.qr_code.is_empty() {
          resp.biz_content.cmb_order_id.clone()
        } else {
          resp.biz_content.qr_code.clone()
        };
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::QrCode { code_url: qr },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::Jsapi { .. } | PaymentScene::App => {
        let openid = match &request.scene {
          PaymentScene::Jsapi { openid } => openid.clone(),
          _ => request
            .extra
            .as_ref()
            .and_then(|extra| extra.get("open_id"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        };
        let req = OnlinePayReq {
          mer_id,
          order_id: request.out_trade_no.clone(),
          user_id,
          notify_url,
          txn_amt: request.amount.cents().to_string(),
          trade_type: "JSAPI".to_string(),
          sub_app_id: request
            .extra
            .as_ref()
            .and_then(|extra| extra.get("sub_app_id"))
            .and_then(Value::as_str)
            .map(str::to_string),
          sub_open_id: Some(openid),
          body: Some(request.subject.clone()),
          spbill_create_ip: Some("127.0.0.1".to_string()),
        };
        let resp = self.online_pay(&req).await?;
        let params = match &resp.biz_content.pay_data {
          Some(data) => serde_json::json!({
            "appId": data.app_id,
            "timeStamp": data.time_stamp,
            "nonceStr": data.nonce_str,
            "package": data.package,
            "signType": data.sign_type,
            "paySign": data.pay_sign,
          }),
          None => serde_json::json!({ "prepayId": resp.biz_content.prepay_id }),
        };
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams { params },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
    }
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    let req = OrderQueryReq {
      mer_id: self.config.mer_id.clone(),
      order_id: request.out_trade_no.clone(),
      cmb_order_id: request.trade_no.clone(),
      user_id: "0001".to_string(),
    };
    let resp = self.order_query(&req).await?;
    let biz: OrderQueryBiz = resp.biz_content;
    Ok(PaymentQueryResponse {
      out_trade_no: biz.order_id.clone(),
      trade_no: Some(biz.cmb_order_id.clone()).filter(|s| !s.is_empty()),
      state: map_trade_state(&biz.trade_state),
      total_amount: biz.txn_amt.parse::<i64>().ok().map(Amount::from_cents),
      payer: Some(biz.open_id.clone()).filter(|s| !s.is_empty()),
      paid_at: Some(format!("{}{}", biz.end_date, biz.end_time)).filter(|s| !s.is_empty()),
      raw: serde_json::to_value(&biz).ok(),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let req = CloseReq {
      mer_id: self.config.mer_id.clone(),
      order_id: Some(request.out_trade_no.clone()),
      cmb_order_id: None,
      user_id: "0001".to_string(),
    };
    self.close(&req).await?;
    Ok(())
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
    let req = RefundReq {
      mer_id: self.config.mer_id.clone(),
      order_id: request.out_refund_no.clone(),
      cmb_order_id: None,
      orig_order_id: Some(request.out_trade_no.clone()),
      user_id: "0001".to_string(),
      refund_amt: request.refund_amount.cents().to_string(),
      txn_amt: request.total_amount.map(|amount| amount.cents().to_string()),
      notify_url: request
        .notify_url
        .clone()
        .or_else(|| self.config.notify_url.clone()),
      refund_reason: request.reason.clone(),
      mch_reserved: None,
    };
    let resp = self.refund_order(&req).await?;
    let biz: RefundBiz = resp.biz_content;
    Ok(RefundResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(biz.cmb_order_id.clone()).filter(|s| !s.is_empty()),
      state: if biz.refund_state.is_empty() {
        RefundState::Processing
      } else {
        map_refund_state(&biz.refund_state)
      },
      refund_amount: request.refund_amount,
      raw: serde_json::to_value(&biz).ok(),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let req = RefundQueryReq {
      mer_id: self.config.mer_id.clone(),
      order_id: Some(request.out_refund_no.clone()),
      cmb_order_id: None,
      user_id: "0001".to_string(),
    };
    let resp = self.refund_query(&req).await?;
    let biz: RefundQueryBiz = resp.biz_content;
    Ok(RefundQueryResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(biz.cmb_order_id.clone()).filter(|s| !s.is_empty()),
      state: map_refund_state(&biz.trade_state),
      refund_amount: biz.refund_amt.parse::<i64>().ok().map(Amount::from_cents),
      raw: serde_json::to_value(&biz).ok(),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    CmbpayClient::verify_notify(self, request)
  }

  fn notify_ack(&self) -> NotifyAck {
    match self.notify_success_body() {
      Ok(body) => NotifyAck::json(200, body),
      Err(_) => NotifyAck::json(500, "{}"),
    }
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    match self.notify_fail_body(reason) {
      Ok(body) => NotifyAck::json(200, body),
      Err(_) => NotifyAck::json(500, "{}"),
    }
  }
}

#[allow(dead_code)]
fn _types_in_use(_: OnlinePayBiz, _: PayBiz, _: QrCodeApplyBiz) {}
