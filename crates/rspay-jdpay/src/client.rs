//! JD Pay (京东支付) V2.0 client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::{FixedOffset, Utc};
use rspay_core::{
  Amount, ChannelError, ClosePaymentRequest, CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient,
  HttpRequest, NotifyAck, NotifyEvent, NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse,
  PaymentScene, QueryPaymentRequest, QueryRefundRequest, RefundQueryResponse, RefundRequest, RefundResponse,
  RefundState, Result, TradeState,
};
use serde_json::Value;

use crate::config::JdpayConfig;
use crate::crypto;
use crate::models::{
  FkmPayResponse, JdpayResult, NotifyPayload, QueryRefundResponse, QueryResponse,
  RefundResponse as JdpayRefundResponse, RevokeResponse, UnifiedOrderResponse, UserRelationResponse,
};
use crate::sign;
use crate::xml::{self, XmlNode};

/// JD Pay XML API paths (relative to the configured base URL).
mod endpoints {
  pub(super) const UNIORDER: &str = "/service/uniorder";
  pub(super) const FKM_PAY: &str = "/service/fkmPay";
  pub(super) const QUERY: &str = "/service/query";
  pub(super) const REFUND: &str = "/service/refund";
  pub(super) const REVOKE: &str = "/service/revoke";
  pub(super) const QUERY_REFUND: &str = "/service/queryRefund";
  pub(super) const GET_USER_RELATION: &str = "/service/getUserRelation";
  pub(super) const CANCEL_USER_RELATION: &str = "/service/cancelUserRelation";
}

/// JD Pay client.
#[derive(Clone)]
pub struct JdpayClient {
  config: JdpayConfig,
  http: HttpClient,
}

impl std::fmt::Debug for JdpayClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("JdpayClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl JdpayClient {
  /// Create a client from configuration.
  pub fn new(config: JdpayConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self { config, http })
  }

  /// Access the client configuration.
  pub fn config(&self) -> &JdpayConfig {
    &self.config
  }

  fn now_timestamp() -> String {
    let tz = FixedOffset::east_opt(8 * 3600).expect("valid +08:00 offset");
    Utc::now().with_timezone(&tz).format("%Y%m%d%H%M%S").to_string()
  }

  fn random_string(len: usize) -> String {
    use rand::RngExt;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::rng();
    (0..len)
      .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
      .collect()
  }

  /// Sign and encrypt `fields` into an XML API request body.
  pub fn build_request_body(&self, mut fields: BTreeMap<String, String>) -> Result<String> {
    fields
      .entry("version".to_string())
      .or_insert_with(|| "V2.0".to_string());
    fields
      .entry("merchant".to_string())
      .or_insert_with(|| self.config.merchant.clone());
    fields
      .entry("currency".to_string())
      .or_insert_with(|| "CNY".to_string());
    fields.remove("sign");
    let signature = sign::sign_xml(&self.config.signer, &fields)?;
    let inner = sign::compact_xml(&fields);
    let signed = sign::insert_sign(&inner, &signature)?;
    let encrypt = crypto::encrypt_envelope(&self.config.des_key, signed.as_bytes())?;
    let mut outer = BTreeMap::new();
    outer.insert("version".to_string(), "V2.0".to_string());
    outer.insert("merchant".to_string(), self.config.merchant.clone());
    outer.insert("encrypt".to_string(), encrypt);
    Ok(xml::with_declaration(&xml::fields_to_xml(&outer)))
  }

  /// Decrypt and verify an XML response / notification envelope.
  ///
  /// Returns the parsed inner XML root node.
  pub fn parse_envelope(&self, body: &str) -> Result<XmlNode> {
    let outer = xml::parse(body)?;
    let outer_result = JdpayResult::from_node(&outer);
    if !outer_result.is_success() {
      return Err(Error::Channel(ChannelError::new(
        outer_result.code,
        outer_result.desc,
      )));
    }
    let encrypt = outer
      .child_text("encrypt")
      .filter(|s| !s.is_empty())
      .ok_or_else(|| Error::UnexpectedResponse("JD Pay envelope missing encrypt".to_string()))?;
    let plain = crypto::decrypt_envelope(&self.config.des_key, encrypt)?;
    let inner_xml = String::from_utf8(plain)
      .map_err(|_| Error::UnexpectedResponse("JD Pay decrypted payload is not UTF-8".to_string()))?;
    let node = if self.config.verify_response {
      sign::verify_xml(&self.config.verifier, &inner_xml)?
    } else {
      xml::parse(&inner_xml)?
    };
    let inner_result = JdpayResult::from_node(&node);
    if !inner_result.is_success() {
      return Err(Error::Channel(ChannelError::new(
        inner_result.code,
        inner_result.desc,
      )));
    }
    Ok(node)
  }

  /// Send a signed XML request and return the decrypted response fields.
  async fn call_xml(
    &self,
    path: &str,
    fields: BTreeMap<String, String>,
  ) -> Result<(XmlNode, BTreeMap<String, String>)> {
    let body = self.build_request_body(fields)?;
    let request = HttpRequest::post(format!("{}{path}", self.config.base_url))
      .header("content-type", "application/xml;charset=utf-8")
      .header("accept", "application/xml")
      .body(body.into_bytes());
    let response = self.http.send(request).await?;
    let text = response.text();
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "JD Pay gateway returned HTTP {}: {}",
        response.status,
        truncate(&text, 512)
      )));
    }
    let node = self.parse_envelope(&text)?;
    let fields = xml::fields_from_node(&node);
    Ok((node, fields))
  }

  /// `POST /service/uniorder` — unified order (统一下单).
  pub async fn unified_order(&self, fields: BTreeMap<String, String>) -> Result<UnifiedOrderResponse> {
    let (node, fields) = self.call_xml(endpoints::UNIORDER, fields).await?;
    Ok(UnifiedOrderResponse::from_fields(&fields, &node))
  }

  /// `POST /service/fkmPay` — barcode (付款码) payment.
  pub async fn fkm_pay(&self, fields: BTreeMap<String, String>) -> Result<FkmPayResponse> {
    let (node, fields) = self.call_xml(endpoints::FKM_PAY, fields).await?;
    Ok(FkmPayResponse::from_fields(&fields, &node))
  }

  /// `POST /service/query` — order query (交易查询).
  pub async fn query_order(&self, fields: BTreeMap<String, String>) -> Result<QueryResponse> {
    let (node, fields) = self.call_xml(endpoints::QUERY, fields).await?;
    Ok(QueryResponse::from_fields(&fields, &node))
  }

  /// `POST /service/refund` — refund application (退款申请).
  pub async fn refund_order(&self, fields: BTreeMap<String, String>) -> Result<JdpayRefundResponse> {
    let (node, fields) = self.call_xml(endpoints::REFUND, fields).await?;
    Ok(JdpayRefundResponse::from_fields(&fields, &node))
  }

  /// `POST /service/revoke` — revoke / cancel (撤销申请).
  pub async fn revoke(&self, fields: BTreeMap<String, String>) -> Result<RevokeResponse> {
    let (node, fields) = self.call_xml(endpoints::REVOKE, fields).await?;
    Ok(RevokeResponse::from_fields(&fields, &node))
  }

  /// `POST /service/queryRefund` — refund query (退款查询).
  pub async fn query_refund_order(&self, fields: BTreeMap<String, String>) -> Result<QueryRefundResponse> {
    let (node, fields) = self.call_xml(endpoints::QUERY_REFUND, fields).await?;
    Ok(QueryRefundResponse::from_fields(&fields, &node))
  }

  /// `POST /service/getUserRelation` — query the user relation.
  pub async fn get_user_relation(&self, fields: BTreeMap<String, String>) -> Result<UserRelationResponse> {
    let (node, fields) = self.call_xml(endpoints::GET_USER_RELATION, fields).await?;
    Ok(UserRelationResponse::from_fields(&fields, &node))
  }

  /// `POST /service/cancelUserRelation` — cancel the user relation.
  pub async fn cancel_user_relation(&self, fields: BTreeMap<String, String>) -> Result<UserRelationResponse> {
    let (node, fields) = self.call_xml(endpoints::CANCEL_USER_RELATION, fields).await?;
    Ok(UserRelationResponse::from_fields(&fields, &node))
  }

  /// Build the PC / H5 `saveOrder` form.
  ///
  /// The form fields are signed over their sorted `k=v&...` string and every
  /// field except `version`, `merchant` and `sign` is 3DES-encrypted to hex.
  pub fn build_save_order_form(
    &self,
    url: &str,
    mut fields: BTreeMap<String, String>,
  ) -> Result<PaymentPayload> {
    fields.insert("version".to_string(), "V2.0".to_string());
    fields.insert("merchant".to_string(), self.config.merchant.clone());
    fields
      .entry("currency".to_string())
      .or_insert_with(|| "CNY".to_string());
    fields
      .entry("tradeTime".to_string())
      .or_insert_with(Self::now_timestamp);
    fields
      .entry("orderType".to_string())
      .or_insert_with(|| "0".to_string());
    fields.remove("sign");
    let signature = sign::sign_form(&self.config.signer, &fields)?;
    let mut encrypted = BTreeMap::new();
    for (key, value) in &fields {
      if value.is_empty() || key == "version" || key == "merchant" {
        encrypted.insert(key.clone(), value.clone());
      } else {
        encrypted.insert(
          key.clone(),
          crypto::encrypt_3des_hex(&self.config.des_key, value.as_bytes())?,
        );
      }
    }
    encrypted.insert("sign".to_string(), signature);
    Ok(PaymentPayload::FormPost {
      url: url.to_string(),
      fields: encrypted,
    })
  }

  /// Build the PC `saveOrder` form payload.
  pub fn save_order_pc(&self, fields: BTreeMap<String, String>) -> Result<PaymentPayload> {
    self.build_save_order_form(&self.config.pc_pay_url, fields)
  }

  /// Build the H5 `saveOrder` form payload.
  pub fn save_order_h5(&self, fields: BTreeMap<String, String>) -> Result<PaymentPayload> {
    self.build_save_order_form(&self.config.h5_pay_url, fields)
  }

  /// Build APP SDK payment parameters from a unified order response.
  ///
  /// `signData` is the lowercase MD5 of
  /// `merchant={merchant}&orderId={order_id}&key={md5_key}`.
  pub fn app_pay_params(&self, order_id: &str) -> Result<serde_json::Value> {
    let app_id = self
      .config
      .app_id
      .clone()
      .ok_or_else(|| Error::config("JD Pay APP payment requires config.app_id"))?;
    let md5_key = self
      .config
      .md5_key
      .clone()
      .ok_or_else(|| Error::config("JD Pay APP payment requires config.md5_key"))?;
    let sign_data = crypto::app_sign_data(&self.config.merchant, order_id, &md5_key);
    Ok(serde_json::json!({
      "orderId": order_id,
      "merchant": self.config.merchant,
      "appId": app_id,
      "signData": sign_data,
      "extraInfo": "",
    }))
  }

  /// Parse and verify a JD Pay asynchronous notification.
  pub fn parse_notify(&self, body: &[u8]) -> Result<NotifyPayload> {
    let text =
      std::str::from_utf8(body).map_err(|_| Error::invalid_param("JD Pay notify body is not UTF-8"))?;
    let node = self.parse_envelope(text)?;
    let fields = xml::fields_from_node(&node);
    Ok(NotifyPayload::from_fields(&fields, &node))
  }

  /// Verify a notification and translate it into a unified [`NotifyEvent`].
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    let payload = self.parse_notify(&request.body)?;
    let is_refund = payload.trade_type == "1";
    let state = if is_refund {
      map_refund_notify_state(&payload.status)
    } else {
      map_trade_status(&payload.status)
    };
    let out_trade_no = if is_refund && !payload.o_trade_num.is_empty() {
      payload.o_trade_num.clone()
    } else {
      payload.trade_num.clone()
    };
    let trade_no = if payload.order_id.is_empty() {
      Some(payload.trade_num.clone()).filter(|s| !s.is_empty())
    } else {
      Some(payload.order_id.clone())
    };
    let total_amount = payload.amount.parse::<i64>().ok().map(Amount::from_cents);
    Ok(NotifyEvent {
      channel: "jdpay".to_string(),
      event_type: payload.status.clone(),
      out_trade_no,
      trade_no,
      state,
      total_amount,
      notify_id: None,
      raw: serde_json::to_value(&payload)?,
    })
  }
}

fn map_trade_status(status: &str) -> TradeState {
  match status {
    "2" => TradeState::Paid,
    "0" | "1" => TradeState::Pending,
    "3" | "4" => TradeState::Closed,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_notify_state(status: &str) -> TradeState {
  match status {
    "1" => TradeState::Refunded,
    "0" => TradeState::Pending,
    "2" => TradeState::Closed,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_status(status: &str) -> RefundState {
  match status {
    "1" => RefundState::Success,
    "0" => RefundState::Processing,
    "2" => RefundState::Failed,
    other => RefundState::Unknown(other.to_string()),
  }
}

fn refund_state_from_response(status: &str) -> RefundState {
  match status {
    "1" => RefundState::Success,
    "0" => RefundState::Processing,
    "2" => RefundState::Failed,
    other => RefundState::Unknown(other.to_string()),
  }
}

fn parse_timeout_seconds(expr: &str) -> Option<String> {
  let expr = expr.trim();
  if expr.is_empty() {
    return None;
  }
  let (digits, multiplier) = match expr.chars().last()? {
    'm' | 'M' => (&expr[..expr.len() - 1], 60_i64),
    'h' | 'H' => (&expr[..expr.len() - 1], 3600_i64),
    's' | 'S' => (&expr[..expr.len() - 1], 1_i64),
    _ => (expr, 60_i64),
  };
  let value: i64 = digits.parse().ok()?;
  Some((value * multiplier).to_string())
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

#[async_trait]
impl PaymentChannel for JdpayClient {
  fn name(&self) -> &'static str {
    "jdpay"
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
    fields.insert("tradeNum".to_string(), request.out_trade_no.clone());
    fields.insert("tradeName".to_string(), request.subject.clone());
    fields.insert(
      "tradeDesc".to_string(),
      request.body.clone().unwrap_or_else(|| request.subject.clone()),
    );
    fields.insert("tradeTime".to_string(), Self::now_timestamp());
    fields.insert("amount".to_string(), request.amount.cents().to_string());
    fields.insert("currency".to_string(), "CNY".to_string());
    fields.insert("orderType".to_string(), "0".to_string());
    fields.insert("ip".to_string(), "127.0.0.1".to_string());
    if !notify_url.is_empty() {
      fields.insert("notifyUrl".to_string(), notify_url);
    }
    if let Some(url) = &request.return_url {
      fields.insert("callbackUrl".to_string(), url.clone());
    }
    if let Some(attach) = &request.attach {
      fields.insert("note".to_string(), attach.clone());
    }
    if let Some(timeout) = request.timeout_express.as_deref().and_then(parse_timeout_seconds) {
      fields.insert("expireTime".to_string(), timeout);
    }
    merge_extra(&mut fields, request.extra.as_ref());

    match &request.scene {
      PaymentScene::Native => {
        fields
          .entry("tradeType".to_string())
          .or_insert_with(|| "QR".to_string());
        let resp = self.unified_order(fields).await?;
        let code_url = if !resp.qr_code.is_empty() {
          resp.qr_code.clone()
        } else if !resp.order_id.is_empty() {
          format!("https://h5pay.jd.com/code?c={}", resp.order_id)
        } else {
          return Err(Error::UnexpectedResponse(
            "JD Pay uniorder response missing qrCode".to_string(),
          ));
        };
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::QrCode { code_url },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::App => {
        fields
          .entry("tradeType".to_string())
          .or_insert_with(|| "GEN".to_string());
        let resp = self.unified_order(fields).await?;
        let order_id = if resp.order_id.is_empty() {
          return Err(Error::UnexpectedResponse(
            "JD Pay uniorder response missing orderId".to_string(),
          ));
        } else {
          resp.order_id.clone()
        };
        let params = self.app_pay_params(&order_id)?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams { params },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::Jsapi { openid } => {
        fields
          .entry("tradeType".to_string())
          .or_insert_with(|| "JSAPI".to_string());
        fields.insert("userId".to_string(), openid.clone());
        let resp = self.unified_order(fields).await?;
        let params = serde_json::json!({
          "orderId": resp.order_id,
          "tradeNum": resp.trade_num,
          "merchant": self.config.merchant,
        });
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams { params },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::H5 | PaymentScene::Page => {
        let mut form = fields;
        form.remove("tradeType");
        form.remove("expireTime");
        let payload = if matches!(request.scene, PaymentScene::H5) {
          self.save_order_h5(form)?
        } else {
          self.save_order_pc(form)?
        };
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload,
          raw: None,
        })
      }
    }
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    let mut fields = BTreeMap::new();
    fields.insert("tradeType".to_string(), "0".to_string());
    if let Some(out_trade_no) = &request.out_trade_no {
      fields.insert("tradeNum".to_string(), out_trade_no.clone());
    } else if let Some(trade_no) = &request.trade_no {
      fields.insert("oTradeNum".to_string(), trade_no.clone());
    } else {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let resp = self.query_order(fields).await?;
    let out_trade_no = if resp.trade_num.is_empty() {
      request.out_trade_no.clone().unwrap_or_default()
    } else {
      resp.trade_num.clone()
    };
    let trade_no = if resp.order_id.is_empty() {
      Some(resp.trade_num.clone()).filter(|s| !s.is_empty())
    } else {
      Some(resp.order_id.clone())
    };
    Ok(PaymentQueryResponse {
      out_trade_no,
      trade_no,
      state: map_trade_status(&resp.status),
      total_amount: resp.amount.parse::<i64>().ok().map(Amount::from_cents),
      payer: None,
      paid_at: Some(resp.trade_time.clone()).filter(|s| !s.is_empty()),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    // JD Pay V2.0 has no dedicated close endpoint; revoking an unpaid order
    // cancels it, while revoking a paid order would trigger a refund.
    let mut query_fields = BTreeMap::new();
    query_fields.insert("tradeType".to_string(), "0".to_string());
    query_fields.insert("tradeNum".to_string(), request.out_trade_no.clone());
    let order = self.query_order(query_fields).await?;
    match order.status.as_str() {
      "3" | "4" => return Ok(()),
      "2" => {
        return Err(Error::invalid_param(
          "JD Pay order is already paid; use refund instead of close",
        ));
      }
      _ => {}
    }
    let amount = if order.amount.is_empty() {
      "0".to_string()
    } else {
      order.amount.clone()
    };
    let mut fields = BTreeMap::new();
    fields.insert(
      "tradeNum".to_string(),
      format!("{}_{}", request.out_trade_no, Self::random_string(6)),
    );
    fields.insert("oTradeNum".to_string(), request.out_trade_no.clone());
    fields.insert("amount".to_string(), amount);
    fields.insert("currency".to_string(), "CNY".to_string());
    fields.insert("tradeTime".to_string(), Self::now_timestamp());
    self.revoke(fields).await?;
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
    fields.insert("tradeNum".to_string(), request.out_refund_no.clone());
    fields.insert("oTradeNum".to_string(), request.out_trade_no.clone());
    fields.insert("amount".to_string(), request.refund_amount.cents().to_string());
    fields.insert("currency".to_string(), "CNY".to_string());
    fields.insert("tradeTime".to_string(), Self::now_timestamp());
    let notify_url = request
      .notify_url
      .clone()
      .or_else(|| self.config.notify_url.clone());
    if let Some(url) = notify_url {
      fields.insert("notifyUrl".to_string(), url);
    }
    if let Some(reason) = &request.reason {
      fields.insert("note".to_string(), reason.clone());
    }
    merge_extra(&mut fields, request.extra.as_ref());
    let resp = self.refund_order(fields).await?;
    let refund_amount = resp
      .amount
      .parse::<i64>()
      .ok()
      .map_or(request.refund_amount, Amount::from_cents);
    Ok(RefundResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(resp.trade_num.clone()).filter(|s| !s.is_empty()),
      state: refund_state_from_response(&resp.status),
      refund_amount,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let mut fields = BTreeMap::new();
    fields.insert("tradeType".to_string(), "1".to_string());
    fields.insert("oTradeNum".to_string(), request.out_trade_no.clone());
    if !request.out_refund_no.trim().is_empty() {
      fields.insert("tradeNum".to_string(), request.out_refund_no.clone());
    }
    let resp = self.query_refund_order(fields).await?;
    let item = resp
      .refunds
      .iter()
      .find(|item| item.trade_num == request.out_refund_no)
      .or_else(|| resp.refunds.first());
    let (state, refund_amount, refund_id) = match item {
      Some(item) => (
        map_refund_status(&item.status),
        item.amount.parse::<i64>().ok().map(Amount::from_cents),
        Some(item.trade_num.clone()).filter(|s| !s.is_empty()),
      ),
      None => (RefundState::Unknown("not found".to_string()), None, None),
    };
    Ok(RefundQueryResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id,
      state,
      refund_amount,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    JdpayClient::verify_notify(self, request)
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::text(200, "success")
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    let _ = reason;
    NotifyAck::text(200, "fail")
  }
}
