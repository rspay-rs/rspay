//! Lakala (拉卡拉) client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::Utc;
use rand::RngExt;
use rspay_core::{
  Amount, BillChannel, BillRequest, BillResponse, BillType, ChannelError, ClosePaymentRequest,
  CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient, HttpRequest, NotifyAck, NotifyEvent,
  NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse, PaymentScene, QueryPaymentRequest,
  QueryRefundRequest, RefundQueryResponse, RefundRequest, RefundResponse, RefundState, Result, TradeState,
};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::config::LakalaConfig;
use crate::endpoints::{
  ALIPAY_JSAPI_PAY, ALIPAY_PLUS_H5_PAY, ALIPAY_PLUS_JSAPI_PAY, APPLY_REFUND, CLOSE_ORDER,
  CREATE_REPORT_SEPARATE, CREATE_REPORT_SINGLE, GET_COUPON, GET_ENCRYPT, GET_EXCHANGE_RATE, GET_ORDER_STATUS,
  GET_REFUND_STATUS, H5_PAY, MODIFY_REPORT_SEPARATE, MODIFY_REPORT_SINGLE, NEW_H5_ORDER, NEW_JSAPI_ORDER,
  NEW_MINI_PROGRAM_ORDER, NEW_NATIVE_JSAPI_ORDER, NEW_NATIVE_QRCODE_ORDER, NEW_QRCODE_ORDER,
  NEW_RETAIL_ORDER, NEW_RETAIL_QRCODE_ORDER, NEW_SDK_PAYMENT_ORDER, NEW_WEB_GATEWAY_ORDER, QRCODE_PAY,
  QUERY_CONSULT_PAYMENT, QUERY_ORDER_LIST, QUERY_REPORT_STATUS, QUERY_REPORT_SUB_STATUS, QUERY_SETTLEMENTS,
  QUERY_TRANSACTION_LIST, RESEND_REPORT_SEPARATE, RESEND_REPORT_SINGLE, WECHAT_JSAPI_PAY,
};
use crate::models::{
  ConsultPaymentRsp, EncryptRsp, ExchangeRateRsp, GetCouponRsp, NotifyRequest as LakalaNotifyRequest,
  OrderListRsp, OrdersRsp, PaymentRsp, RefundRsp, ReportRsp, RetailPayRsp, SettlementsRsp,
  TransactionListRsp,
};
use crate::sign;

/// Lakala client.
#[derive(Clone)]
pub struct LakalaClient {
  config: LakalaConfig,
  http: HttpClient,
}

impl std::fmt::Debug for LakalaClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("LakalaClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl LakalaClient {
  /// Create a client from configuration.
  pub fn new(config: LakalaConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self { config, http })
  }

  /// Access the client configuration.
  pub fn config(&self) -> &LakalaConfig {
    &self.config
  }

  /// Build the signed public query parameters (`time`, `nonce_str`, `sign`).
  pub fn public_params(&self) -> BTreeMap<String, String> {
    let time = Utc::now().timestamp_millis().to_string();
    let nonce = random_nonce();
    let sign = sign::sign(
      self.config.partner_code.as_str(),
      &time,
      &nonce,
      &self.config.credential_code,
    );
    let mut params = BTreeMap::new();
    params.insert("time".to_string(), time);
    params.insert("nonce_str".to_string(), nonce);
    params.insert("sign".to_string(), sign);
    params
  }

  fn url_with_params(&self, path: &str, extra: &[(&str, &str)]) -> String {
    let mut params = self.public_params();
    let mut extra_params = BTreeMap::new();
    for (key, value) in extra {
      extra_params.insert((*key).to_string(), (*value).to_string());
    }
    for (key, value) in extra_params {
      params.insert(key, value);
    }
    let query = params
      .iter()
      .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
      .collect::<Vec<_>>()
      .join("&");
    format!("{}{}?{}", self.config.base_url, path, query)
  }

  async fn request_json(
    &self,
    method: reqwest::Method,
    path: &str,
    extra_query: &[(&str, &str)],
    body: Option<Value>,
  ) -> Result<Value> {
    let url = self.url_with_params(path, extra_query);
    let mut headers = vec![("accept".to_string(), "application/json".to_string())];
    let mut req_body = None;
    if let Some(body) = &body {
      headers.push(("content-type".to_string(), "application/json".to_string()));
      req_body = Some(serde_json::to_vec(body)?);
    }
    let request = HttpRequest {
      method,
      url,
      headers,
      body: req_body,
    };
    let response = self.http.send(request).await?;
    let text = response.text();
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "Lakala gateway returned HTTP {}: {}",
        response.status,
        truncate(&text, 512)
      )));
    }
    let value: Value = serde_json::from_str(&text)?;
    Ok(value)
  }

  async fn call<T: DeserializeOwned>(
    &self,
    method: reqwest::Method,
    path: &str,
    extra_query: &[(&str, &str)],
    body: Option<Value>,
  ) -> Result<T> {
    let value = self.request_json(method, path, extra_query, body).await?;
    let typed: T = serde_json::from_value(value)?;
    Ok(typed)
  }

  fn check_error(common: &crate::models::ErrorCode) -> Result<()> {
    if common.is_success() {
      Ok(())
    } else {
      let code = if common.return_code.is_empty() {
        common.result_code.clone()
      } else {
        common.return_code.clone()
      };
      Err(Error::Channel(ChannelError::new(code, common.return_msg.clone())))
    }
  }

  // ------------------------------------------------------------------
  // QR code / H5 / JSAPI / mini program orders
  // ------------------------------------------------------------------

  /// Create a QR code order (`PUT /api/v1.0/gateway/partners/{partner}/orders/{order}`).
  pub async fn create_qrcode_order(&self, order_id: &str, body: Value) -> Result<PaymentRsp> {
    let path = fill(NEW_QRCODE_ORDER, &[self.config.partner_code.as_str(), order_id]);
    let resp: PaymentRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Create a native QR code order.
  pub async fn create_native_qrcode_order(&self, order_id: &str, body: Value) -> Result<PaymentRsp> {
    let path = fill(
      NEW_NATIVE_QRCODE_ORDER,
      &[self.config.partner_code.as_str(), order_id],
    );
    let resp: PaymentRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// QR code payment jump page (`GET /api/v1.0/gateway/partners/{partner}/orders/{order}/pay`).
  pub async fn qrcode_pay(&self, order_id: &str, redirect: &str) -> Result<crate::models::ErrorCode> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    if redirect.trim().is_empty() {
      return Err(Error::invalid_param("redirect must not be empty"));
    }
    let path = fill(QRCODE_PAY, &[self.config.partner_code.as_str(), order_id]);
    let resp: crate::models::ErrorCode = self
      .call(reqwest::Method::GET, &path, &[("redirect", redirect)], None)
      .await?;
    Self::check_error(&resp)?;
    Ok(resp)
  }

  /// Create an H5 payment order.
  pub async fn create_h5_order(&self, order_id: &str, body: Value) -> Result<PaymentRsp> {
    let path = fill(NEW_H5_ORDER, &[self.config.partner_code.as_str(), order_id]);
    let resp: PaymentRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// H5 payment jump page (`GET /api/v1.0/h5_payment/partners/{partner}/orders/{order}/pay`).
  pub async fn h5_pay(&self, order_id: &str, redirect: &str) -> Result<crate::models::ErrorCode> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    if redirect.trim().is_empty() {
      return Err(Error::invalid_param("redirect must not be empty"));
    }
    let path = fill(H5_PAY, &[self.config.partner_code.as_str(), order_id]);
    let resp: crate::models::ErrorCode = self
      .call(reqwest::Method::GET, &path, &[("redirect", redirect)], None)
      .await?;
    Self::check_error(&resp)?;
    Ok(resp)
  }

  /// Alipay+ H5 payment jump page.
  pub async fn h5_alipay_plus_pay(&self, order_id: &str, redirect: &str) -> Result<crate::models::ErrorCode> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    if redirect.trim().is_empty() {
      return Err(Error::invalid_param("redirect must not be empty"));
    }
    let path = fill(ALIPAY_PLUS_H5_PAY, &[self.config.partner_code.as_str(), order_id]);
    let resp: crate::models::ErrorCode = self
      .call(reqwest::Method::GET, &path, &[("redirect", redirect)], None)
      .await?;
    Self::check_error(&resp)?;
    Ok(resp)
  }

  /// Create a JSAPI order.
  pub async fn create_jsapi_order(&self, order_id: &str, body: Value) -> Result<PaymentRsp> {
    let path = fill(NEW_JSAPI_ORDER, &[self.config.partner_code.as_str(), order_id]);
    let resp: PaymentRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Create a native JSAPI (offline) order.
  ///
  /// For WeChat the body must include `appid`; for Alipay it must include `customer_id`.
  pub async fn create_native_jsapi_order(&self, order_id: &str, body: Value) -> Result<PaymentRsp> {
    let channel = body.get("channel").and_then(Value::as_str).unwrap_or_default();
    let field = |name: &str| {
      body
        .get(name)
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty())
    };
    if channel.eq_ignore_ascii_case("Wechat") && !field("appid") {
      return Err(Error::invalid_param("wechat appid is empty"));
    }
    if channel.eq_ignore_ascii_case("Alipay") && !field("customer_id") {
      return Err(Error::invalid_param("alipay customer_id is empty"));
    }
    let path = fill(
      NEW_NATIVE_JSAPI_ORDER,
      &[self.config.partner_code.as_str(), order_id],
    );
    let resp: PaymentRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// WeChat JSAPI payment jump page.
  pub async fn jsapi_wechat_pay(
    &self,
    order_id: &str,
    redirect: &str,
    direct_pay: bool,
  ) -> Result<crate::models::ErrorCode> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    if redirect.trim().is_empty() {
      return Err(Error::invalid_param("redirect must not be empty"));
    }
    let path = fill(WECHAT_JSAPI_PAY, &[self.config.partner_code.as_str(), order_id]);
    let direct = if direct_pay { "true" } else { "false" };
    let resp: crate::models::ErrorCode = self
      .call(
        reqwest::Method::GET,
        &path,
        &[("redirect", redirect), ("directpay", direct)],
        None,
      )
      .await?;
    Self::check_error(&resp)?;
    Ok(resp)
  }

  /// Alipay JSAPI payment jump page.
  pub async fn jsapi_alipay_pay(
    &self,
    order_id: &str,
    redirect: &str,
    direct_pay: bool,
  ) -> Result<crate::models::ErrorCode> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    if redirect.trim().is_empty() {
      return Err(Error::invalid_param("redirect must not be empty"));
    }
    let path = fill(ALIPAY_JSAPI_PAY, &[self.config.partner_code.as_str(), order_id]);
    let direct = if direct_pay { "true" } else { "false" };
    let resp: crate::models::ErrorCode = self
      .call(
        reqwest::Method::GET,
        &path,
        &[("redirect", redirect), ("directpay", direct)],
        None,
      )
      .await?;
    Self::check_error(&resp)?;
    Ok(resp)
  }

  /// Alipay+ JSAPI payment jump page.
  pub async fn jsapi_alipay_plus_pay(
    &self,
    order_id: &str,
    redirect: &str,
  ) -> Result<crate::models::ErrorCode> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    if redirect.trim().is_empty() {
      return Err(Error::invalid_param("redirect must not be empty"));
    }
    let path = fill(
      ALIPAY_PLUS_JSAPI_PAY,
      &[self.config.partner_code.as_str(), order_id],
    );
    let resp: crate::models::ErrorCode = self
      .call(reqwest::Method::GET, &path, &[("redirect", redirect)], None)
      .await?;
    Self::check_error(&resp)?;
    Ok(resp)
  }

  /// Create a mini program order.
  pub async fn create_mini_program_order(&self, order_id: &str, body: Value) -> Result<PaymentRsp> {
    let path = fill(
      NEW_MINI_PROGRAM_ORDER,
      &[self.config.partner_code.as_str(), order_id],
    );
    let resp: PaymentRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Create a retail (offline) order (`PUT /api/v1.0/micropay/...`).
  pub async fn create_retail_order(&self, order_id: &str, body: Value) -> Result<RetailPayRsp> {
    let path = fill(NEW_RETAIL_ORDER, &[self.config.partner_code.as_str(), order_id]);
    let resp: RetailPayRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Create a retail QR code order (`PUT /api/v1.0/retail_qrcode/...`).
  pub async fn create_retail_qrcode_order(&self, order_id: &str, body: Value) -> Result<PaymentRsp> {
    let path = fill(
      NEW_RETAIL_QRCODE_ORDER,
      &[self.config.partner_code.as_str(), order_id],
    );
    let resp: PaymentRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Create a channel web gateway order (`PUT /api/v1.0/web_gateway/...`).
  pub async fn create_web_gateway_order(&self, order_id: &str, body: Value) -> Result<PaymentRsp> {
    let path = fill(
      NEW_WEB_GATEWAY_ORDER,
      &[self.config.partner_code.as_str(), order_id],
    );
    let resp: PaymentRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Create an SDK payment order (`PUT /api/v1.0/gateway/partners/{partner}/app_orders/{order}`).
  ///
  /// For WeChat the body must include `appid`.
  pub async fn create_sdk_payment_order(&self, order_id: &str, body: Value) -> Result<PaymentRsp> {
    let channel = body.get("channel").and_then(Value::as_str).unwrap_or_default();
    if channel.eq_ignore_ascii_case("Wechat")
      && body
        .get("appid")
        .and_then(Value::as_str)
        .is_none_or(|value| value.trim().is_empty())
    {
      return Err(Error::invalid_param("wechat appid is empty"));
    }
    let path = fill(
      NEW_SDK_PAYMENT_ORDER,
      &[self.config.partner_code.as_str(), order_id],
    );
    let resp: PaymentRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Customs reports (报关)
  // ------------------------------------------------------------------

  /// Create a customs report (non-separate).
  pub async fn create_report_single(&self, partner_report_id: &str, body: Value) -> Result<ReportRsp> {
    if partner_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_report_id must not be empty"));
    }
    let path = fill(
      CREATE_REPORT_SINGLE,
      &[self.config.partner_code.as_str(), partner_report_id],
    );
    let resp: ReportRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Create a customs report (separate).
  pub async fn create_report_separate(
    &self,
    partner_report_id: &str,
    partner_sub_report_id: &str,
    body: Value,
  ) -> Result<ReportRsp> {
    if partner_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_report_id must not be empty"));
    }
    if partner_sub_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_sub_report_id must not be empty"));
    }
    let path = fill(
      CREATE_REPORT_SEPARATE,
      &[
        self.config.partner_code.as_str(),
        partner_report_id,
        partner_sub_report_id,
      ],
    );
    let resp: ReportRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Query customs report status.
  pub async fn report_status(&self, partner_report_id: &str) -> Result<ReportRsp> {
    if partner_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_report_id must not be empty"));
    }
    let path = fill(
      QUERY_REPORT_STATUS,
      &[self.config.partner_code.as_str(), partner_report_id],
    );
    let resp: ReportRsp = self.call(reqwest::Method::GET, &path, &[], None).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Query customs sub-report status.
  pub async fn report_sub_status(
    &self,
    partner_report_id: &str,
    partner_sub_report_id: &str,
  ) -> Result<ReportRsp> {
    if partner_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_report_id must not be empty"));
    }
    if partner_sub_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_sub_report_id must not be empty"));
    }
    let path = fill(
      QUERY_REPORT_SUB_STATUS,
      &[
        self.config.partner_code.as_str(),
        partner_report_id,
        partner_sub_report_id,
      ],
    );
    let resp: ReportRsp = self.call(reqwest::Method::GET, &path, &[], None).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Modify a customs report (non-separate).
  pub async fn modify_report_single(&self, partner_report_id: &str, body: Value) -> Result<ReportRsp> {
    if partner_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_report_id must not be empty"));
    }
    let path = fill(
      MODIFY_REPORT_SINGLE,
      &[self.config.partner_code.as_str(), partner_report_id],
    );
    let resp: ReportRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Modify a customs report (separate).
  pub async fn modify_report_separate(
    &self,
    partner_report_id: &str,
    partner_sub_report_id: &str,
    body: Value,
  ) -> Result<ReportRsp> {
    if partner_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_report_id must not be empty"));
    }
    if partner_sub_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_sub_report_id must not be empty"));
    }
    let path = fill(
      MODIFY_REPORT_SEPARATE,
      &[
        self.config.partner_code.as_str(),
        partner_report_id,
        partner_sub_report_id,
      ],
    );
    let resp: ReportRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Resend a customs report (non-separate).
  pub async fn resend_report_single(&self, partner_report_id: &str) -> Result<ReportRsp> {
    if partner_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_report_id must not be empty"));
    }
    let path = fill(
      RESEND_REPORT_SINGLE,
      &[self.config.partner_code.as_str(), partner_report_id],
    );
    let resp: ReportRsp = self.call(reqwest::Method::PUT, &path, &[], None).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Resend a customs sub-report.
  pub async fn resend_report_separate(
    &self,
    partner_report_id: &str,
    partner_sub_report_id: &str,
  ) -> Result<ReportRsp> {
    if partner_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_report_id must not be empty"));
    }
    if partner_sub_report_id.trim().is_empty() {
      return Err(Error::invalid_param("partner_sub_report_id must not be empty"));
    }
    let path = fill(
      RESEND_REPORT_SEPARATE,
      &[
        self.config.partner_code.as_str(),
        partner_report_id,
        partner_sub_report_id,
      ],
    );
    let resp: ReportRsp = self.call(reqwest::Method::PUT, &path, &[], None).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Query / close / refund
  // ------------------------------------------------------------------

  /// Query order status.
  pub async fn order_status(&self, order_id: &str) -> Result<OrdersRsp> {
    let path = fill(GET_ORDER_STATUS, &[self.config.partner_code.as_str(), order_id]);
    let resp: OrdersRsp = self.call(reqwest::Method::GET, &path, &[], None).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Close an order.
  pub async fn close_order(&self, order_id: &str) -> Result<()> {
    let path = fill(CLOSE_ORDER, &[self.config.partner_code.as_str(), order_id]);
    let resp: crate::models::ErrorCode = self.call(reqwest::Method::PUT, &path, &[], None).await?;
    Self::check_error(&resp)?;
    Ok(())
  }

  /// Apply for a refund.
  pub async fn apply_refund(&self, order_id: &str, refund_id: &str, body: Value) -> Result<RefundRsp> {
    let path = fill(
      APPLY_REFUND,
      &[self.config.partner_code.as_str(), order_id, refund_id],
    );
    let resp: RefundRsp = self.call(reqwest::Method::PUT, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Query a refund.
  pub async fn refund_query(&self, order_id: &str, refund_id: &str) -> Result<RefundRsp> {
    let path = fill(
      GET_REFUND_STATUS,
      &[self.config.partner_code.as_str(), order_id, refund_id],
    );
    let resp: RefundRsp = self.call(reqwest::Method::GET, &path, &[], None).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Common APIs
  // ------------------------------------------------------------------

  /// Get current exchange rates.
  pub async fn exchange_rate(&self) -> Result<ExchangeRateRsp> {
    let path = fill(GET_EXCHANGE_RATE, &[self.config.partner_code.as_str()]);
    let resp: ExchangeRateRsp = self.call(reqwest::Method::GET, &path, &[], None).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Get the encryption key.
  pub async fn encrypt_key(&self) -> Result<EncryptRsp> {
    let path = fill(GET_ENCRYPT, &[self.config.partner_code.as_str()]);
    let resp: EncryptRsp = self.call(reqwest::Method::GET, &path, &[], None).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// List orders for a date.
  pub async fn order_list(&self, date: &str, status: &str, page: i64, limit: i64) -> Result<OrderListRsp> {
    let path = fill(QUERY_ORDER_LIST, &[self.config.partner_code.as_str()]);
    let page_s = page.to_string();
    let limit_s = limit.to_string();
    let extra = [
      ("date", date),
      ("status", status),
      ("page", &page_s),
      ("limit", &limit_s),
    ];
    let resp: OrderListRsp = self.call(reqwest::Method::GET, &path, &extra, None).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// List transactions for a date.
  pub async fn transaction_list(&self, date: &str) -> Result<TransactionListRsp> {
    let path = fill(QUERY_TRANSACTION_LIST, &[self.config.partner_code.as_str()]);
    let resp: TransactionListRsp = self
      .call(reqwest::Method::GET, &path, &[("date", date)], None)
      .await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Query settlements for a date.
  pub async fn settlements(&self, date: &str) -> Result<SettlementsRsp> {
    let path = fill(QUERY_SETTLEMENTS, &[self.config.partner_code.as_str()]);
    let resp: SettlementsRsp = self
      .call(reqwest::Method::GET, &path, &[("date", date)], None)
      .await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Consult available payment wallets.
  pub async fn consult_payment(&self, body: Value) -> Result<ConsultPaymentRsp> {
    let path = fill(QUERY_CONSULT_PAYMENT, &[self.config.partner_code.as_str()]);
    let resp: ConsultPaymentRsp = self.call(reqwest::Method::POST, &path, &[], Some(body)).await?;
    Self::check_error(&resp.common)?;
    Ok(resp)
  }

  /// Get coupon information.
  pub async fn get_coupon(&self, coupon_id: &str) -> Result<GetCouponRsp> {
    let path = fill(GET_COUPON, &[self.config.partner_code.as_str(), coupon_id]);
    let resp: GetCouponRsp = self.call(reqwest::Method::GET, &path, &[], None).await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Notify handling
  // ------------------------------------------------------------------

  /// Verify and parse a Lakala payment notification (JSON body).
  pub fn parse_notify(&self, body: &[u8]) -> Result<LakalaNotifyRequest> {
    let notify: LakalaNotifyRequest = serde_json::from_slice(body)?;
    sign::verify(
      self.config.partner_code.as_str(),
      &notify.time,
      &notify.nonce_str,
      &self.config.credential_code,
      &notify.sign,
    )?;
    Ok(notify)
  }

  /// Verify a notification and translate it into a unified [`NotifyEvent`].
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    let notify = self.parse_notify(&request.body)?;
    let state = if notify.pay_time.is_empty() {
      TradeState::Pending
    } else {
      TradeState::Paid
    };
    Ok(NotifyEvent {
      channel: "lakala".to_string(),
      event_type: if state == TradeState::Paid {
        "SUCCESS".to_string()
      } else {
        "PENDING".to_string()
      },
      out_trade_no: notify.partner_order_id.clone(),
      trade_no: Some(notify.order_id.clone()).filter(|s| !s.is_empty()),
      state,
      total_amount: Some(Amount::from_cents(notify.total_fee)),
      notify_id: Some(notify.payment_id.clone()).filter(|s| !s.is_empty()),
      raw: serde_json::to_value(&notify)?,
    })
  }
}

fn fill(template: &str, args: &[&str]) -> String {
  let mut out = String::with_capacity(template.len() + args.iter().map(|a| a.len()).sum::<usize>());
  let mut rest = template;
  for arg in args {
    if let Some((head, tail)) = rest.split_once("{}") {
      out.push_str(head);
      out.push_str(arg);
      rest = tail;
    } else {
      out.push_str(rest);
      rest = "";
      break;
    }
  }
  out.push_str(rest);
  out
}

fn random_nonce() -> String {
  const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
  let mut rng = rand::rng();
  (0..20)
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

fn map_trade_state(status: &str, pay_time: &str) -> TradeState {
  match status.to_ascii_uppercase().as_str() {
    "SUCCESS" | "PAID" | "FINISHED" | "COMPLETED" => TradeState::Paid,
    "CLOSED" | "CANCELLED" | "FAILED" | "FAIL" => TradeState::Closed,
    "REFUND" | "REFUNDED" => TradeState::Refunded,
    "PENDING" | "CREATED" | "PROCESSING" | "" => {
      if pay_time.is_empty() {
        TradeState::Pending
      } else {
        TradeState::Paid
      }
    }
    other => TradeState::Unknown(other.to_string()),
  }
}

#[async_trait]
impl PaymentChannel for LakalaClient {
  fn name(&self) -> &'static str {
    "lakala"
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
    let channel = request
      .extra
      .as_ref()
      .and_then(|extra| extra.get("channel"))
      .and_then(Value::as_str)
      .unwrap_or("Wechat")
      .to_string();
    let notify_url = request
      .notify_url
      .clone()
      .or_else(|| self.config.notify_url.clone())
      .unwrap_or_default();
    let mut body = serde_json::json!({
      "description": request.subject,
      "price": request.amount.cents(),
      "channel": channel,
    });
    if !notify_url.is_empty() {
      body["notify_url"] = serde_json::json!(notify_url);
    }
    if let Some(extra) = request.extra.as_ref().and_then(Value::as_object) {
      for (key, value) in extra {
        if key == "channel" {
          continue;
        }
        body[key] = value.clone();
      }
    }
    match &request.scene {
      PaymentScene::Native => {
        let resp = self.create_qrcode_order(&request.out_trade_no, body).await?;
        let code_url = if !resp.code_url.is_empty() {
          resp.code_url.clone()
        } else if !resp.qrcode_img.is_empty() {
          resp.qrcode_img.clone()
        } else {
          resp.order_id.clone()
        };
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::QrCode { code_url },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::H5 | PaymentScene::Page => {
        let resp = self.create_h5_order(&request.out_trade_no, body).await?;
        let url = if !resp.pay_url.is_empty() {
          resp.pay_url.clone()
        } else if !resp.code_url.is_empty() {
          resp.code_url.clone()
        } else {
          resp.order_id.clone()
        };
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::RedirectUrl { url },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::Jsapi { openid } => {
        body["customer_id"] = serde_json::json!(openid);
        let resp = self.create_jsapi_order(&request.out_trade_no, body).await?;
        let params = if resp.sdk_params.is_empty() {
          serde_json::json!({ "order_id": resp.order_id, "pay_url": resp.pay_url })
        } else {
          serde_json::from_str(&resp.sdk_params)
            .unwrap_or_else(|_| serde_json::json!({ "sdk_params": resp.sdk_params }))
        };
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams { params },
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      PaymentScene::App => {
        let resp = self
          .create_mini_program_order(&request.out_trade_no, body)
          .await?;
        let params = if resp.sdk_params.is_empty() {
          serde_json::json!({ "order_id": resp.order_id, "pay_url": resp.pay_url })
        } else {
          serde_json::from_str(&resp.sdk_params)
            .unwrap_or_else(|_| serde_json::json!({ "sdk_params": resp.sdk_params }))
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
    let order_id = request
      .out_trade_no
      .clone()
      .or_else(|| request.trade_no.clone())
      .filter(|id| !id.trim().is_empty())
      .ok_or_else(|| Error::invalid_param("out_trade_no is required for Lakala queries"))?;
    let resp = self.order_status(&order_id).await?;
    let state = map_trade_state(&resp.status, &resp.pay_time);
    Ok(PaymentQueryResponse {
      out_trade_no: if resp.partner_order_id.is_empty() {
        order_id
      } else {
        resp.partner_order_id.clone()
      },
      trade_no: Some(resp.order_id.clone()).filter(|s| !s.is_empty()),
      state,
      total_amount: (resp.total_fee > 0).then(|| Amount::from_cents(resp.total_fee)),
      payer: Some(resp.customer_id.clone()).filter(|s| !s.is_empty()),
      paid_at: Some(resp.pay_time.clone()).filter(|s| !s.is_empty()),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    self.close_order(&request.out_trade_no).await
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
    let mut body = serde_json::json!({ "fee": request.refund_amount.cents() });
    if let Some(extra) = request.extra.as_ref().and_then(Value::as_object) {
      for (key, value) in extra {
        body[key] = value.clone();
      }
    }
    let resp = self
      .apply_refund(&request.out_trade_no, &request.out_refund_no, body)
      .await?;
    let refund_amount = if resp.amount > 0 {
      Amount::from_cents(resp.amount)
    } else {
      request.refund_amount
    };
    Ok(RefundResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(resp.refund_id.clone()).filter(|s| !s.is_empty()),
      state: RefundState::Success,
      refund_amount,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_trade_no.trim().is_empty() || request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "out_trade_no and out_refund_no must not be empty",
      ));
    }
    let resp = self
      .refund_query(&request.out_trade_no, &request.out_refund_no)
      .await?;
    Ok(RefundQueryResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(resp.refund_id.clone()).filter(|s| !s.is_empty()),
      state: RefundState::Success,
      refund_amount: (resp.amount > 0).then(|| Amount::from_cents(resp.amount)),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    LakalaClient::verify_notify(self, request)
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::text(200, "success")
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    let _ = reason;
    NotifyAck::text(200, "fail")
  }
}

#[async_trait]
impl BillChannel for LakalaClient {
  fn name(&self) -> &'static str {
    "lakala"
  }

  async fn apply_bill(&self, request: &BillRequest) -> Result<BillResponse> {
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    match request.bill_type {
      BillType::Trade => {
        let resp = self.order_list(&request.bill_date, "SUCCESS", 1, 100).await?;
        Ok(BillResponse {
          download_url: format!(
            "data:application/json;base64,{}",
            base64_encode(&serde_json::to_vec(&resp)?)
          ),
          hash_type: None,
          hash_value: None,
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      BillType::FundFlow => {
        let resp = self.transaction_list(&request.bill_date).await?;
        Ok(BillResponse {
          download_url: format!(
            "data:application/json;base64,{}",
            base64_encode(&serde_json::to_vec(&resp)?)
          ),
          hash_type: None,
          hash_value: None,
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      BillType::ProfitShare => {
        let resp = self.settlements(&request.bill_date).await?;
        Ok(BillResponse {
          download_url: format!(
            "data:application/json;base64,{}",
            base64_encode(&serde_json::to_vec(&resp)?)
          ),
          hash_type: None,
          hash_value: None,
          raw: serde_json::to_value(&resp).ok(),
        })
      }
      BillType::Other(_) => Err(Error::invalid_param(
        "unsupported Lakala bill type; use trade, fund_flow or profit_share",
      )),
    }
  }

  async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    if let Some(encoded) = download_url.strip_prefix("data:application/json;base64,") {
      return base64_decode(encoded);
    }
    Err(Error::invalid_param(
      "Lakala bill content is embedded in the data URL returned by apply_bill",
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
