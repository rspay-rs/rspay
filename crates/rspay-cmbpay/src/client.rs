//! CMB (招商银行) aggregated payment client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::Utc;
use rspay_core::{
  Amount, BillChannel, BillRequest, BillResponse, BillType, ChannelError, ClosePaymentRequest,
  CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient, HttpRequest, NotifyAck, NotifyEvent,
  NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse, PaymentScene, QueryPaymentRequest,
  QueryRefundRequest, RefundQueryResponse, RefundRequest, RefundResponse, RefundState, Result, TradeState,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::config::CmbpayConfig;
use crate::crypto::{
  ENVELOPE_ENCODING, ENVELOPE_VERSION, Encryptor, SIGN_METHOD, build_sign_string, header_sign, sign_base64,
  sign_hex, sm4_encrypt_base64, verify_base64,
};
use crate::endpoints::{
  BILL_RECORD_CODE_BILL_EMPTY, BILL_RECORD_CODE_NO_BILL_1, BILL_RECORD_CODE_NO_BILL_2,
  BILL_RECORD_CODE_NOT_GENERATED_1, BILL_RECORD_CODE_NOT_GENERATED_2, BILL_RECORD_CODE_SUCCESS,
  PATH_BILL_RECORD, PATH_CANCEL, PATH_CLOSE, PATH_CLOUD_PAY, PATH_ECNY_CONTRACT_SUBWALLET_PAY,
  PATH_ECNY_CONTRACT_UNIFIED_ORDER, PATH_ECNY_SUBWALLET_PAY, PATH_ECNY_UNIFIED_ORDER,
  PATH_ECNY_UNIFIED_PAYMENT, PATH_MINI_APP_ORDER_APPLY, PATH_ONLINE_PAY, PATH_OPEN_ID_QRY_BY_AC,
  PATH_ORDER_QR_CODE_APPLY, PATH_ORDER_QUERY, PATH_PAP_ORDER_QUERY, PATH_PAY, PATH_QR_CODE_APPLY,
  PATH_REFUND, PATH_REFUND_QUERY, PATH_SERV_PAY, PATH_STATEMENT_URL, PATH_ZFB_APP, PATH_ZFB_QR_CODE,
  PATH_ZFB_WAP,
};
use crate::models::{
  CloseReq, CloseResp, NotifyData, OnlinePayReq, OnlinePayResp, OrderQueryBiz, OrderQueryReq, OrderQueryResp,
  PayReq, PayResp, PubResp, QrCodeApplyReq, QrCodeApplyResp, RefundBiz, RefundQueryBiz, RefundQueryReq,
  RefundQueryResp, RefundReq, RefundResp,
};
use crate::models_ext::{
  BillRecordReq, BillRecordResp, CancelReq, CancelResp, CloudPayReq, CloudPayResp, EcnySubwalletPayReq,
  EcnySubwalletPayResp, EcnyUnifiedOrderReq, EcnyUnifiedOrderResp, EcnyUnifiedPaymentReq,
  EcnyUnifiedPaymentResp, MiniAppOrderReq, MiniAppOrderResp, OpenIdQryReq, OpenIdQryResp,
  OrderQrCodeApplyReq, OrderQrCodeApplyResp, PapQueryReq, PapQueryResp, ServPayReq, ServPayResp,
  StatementUrlReq, StatementUrlResp, ZfbAppReq, ZfbAppResp, ZfbNativeReq, ZfbNativeResp, ZfbWapReq,
  ZfbWapResp,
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

  /// Execute an API call carrying an SM2 digital envelope (`encryptKey`) built
  /// from `encryptor`'s SM4 key. Use this for requests containing sensitive
  /// fields encrypted with [`Encryptor::encrypt`].
  pub async fn execute_encrypted(
    &self,
    path: &str,
    biz_content: &Value,
    encryptor: &Encryptor,
  ) -> Result<Value> {
    let envelope = encryptor.envelope(&self.config.cmb_public_key)?;
    self.execute_inner(path, biz_content, Some(envelope)).await
  }

  async fn call<T: DeserializeOwned>(&self, path: &str, req: &impl Serialize) -> Result<T> {
    let value = self.execute(path, &serde_json::to_value(req)?).await?;
    Ok(serde_json::from_value(value)?)
  }

  async fn call_encrypted<T: DeserializeOwned>(
    &self,
    path: &str,
    req: &impl Serialize,
    encryptor: &Encryptor,
  ) -> Result<T> {
    let value = self
      .execute_encrypted(path, &serde_json::to_value(req)?, encryptor)
      .await?;
    Ok(serde_json::from_value(value)?)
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

  /// `mchorders/qrcodeapply` — apply for a payment QR code (4.1).
  pub async fn qr_code_apply(&self, req: &QrCodeApplyReq) -> Result<QrCodeApplyResp> {
    self.call(PATH_QR_CODE_APPLY, req).await
  }

  /// `mchorders/qrcodeapply` with a digital envelope for sensitive fields (4.1 + 2.4.4).
  pub async fn qr_code_apply_encrypted(
    &self,
    req: &QrCodeApplyReq,
    encryptor: &Encryptor,
  ) -> Result<QrCodeApplyResp> {
    self.call_encrypted(PATH_QR_CODE_APPLY, req, encryptor).await
  }

  /// `mchorders/onlinepay` — WeChat unified order (JSAPI etc., 4.10).
  pub async fn online_pay(&self, req: &OnlinePayReq) -> Result<OnlinePayResp> {
    self.call(PATH_ONLINE_PAY, req).await
  }

  /// `mchorders/pay` — barcode (付款码) payment (4.8).
  pub async fn pay(&self, req: &PayReq) -> Result<PayResp> {
    self.call(PATH_PAY, req).await
  }

  /// `mchorders/pay` with a digital envelope for sensitive fields (4.8 + 2.4.4).
  pub async fn pay_encrypted(&self, req: &PayReq, encryptor: &Encryptor) -> Result<PayResp> {
    self.call_encrypted(PATH_PAY, req, encryptor).await
  }

  /// `mchorders/cancel` — cancel a barcode payment (4.9).
  pub async fn cancel(&self, req: &CancelReq) -> Result<CancelResp> {
    self.call(PATH_CANCEL, req).await
  }

  /// `mchorders/orderquery` — query payment result (4.2).
  pub async fn order_query(&self, req: &OrderQueryReq) -> Result<OrderQueryResp> {
    self.call(PATH_ORDER_QUERY, req).await
  }

  /// `mchorders/refund` — apply for a refund (4.4).
  pub async fn refund_order(&self, req: &RefundReq) -> Result<RefundResp> {
    self.call(PATH_REFUND, req).await
  }

  /// `mchorders/refundquery` — query refund result (4.5).
  pub async fn refund_query(&self, req: &RefundQueryReq) -> Result<RefundQueryResp> {
    self.call(PATH_REFUND_QUERY, req).await
  }

  /// `mchorders/close` — close an order (4.7).
  pub async fn close(&self, req: &CloseReq) -> Result<CloseResp> {
    self.call(PATH_CLOSE, req).await
  }

  /// `mchorders/servpay` — Alipay service window pay (4.11).
  pub async fn serv_pay(&self, req: &ServPayReq) -> Result<ServPayResp> {
    self.call(PATH_SERV_PAY, req).await
  }

  /// `mchorders/servpay` with a digital envelope (4.11 + 2.4.4).
  pub async fn serv_pay_encrypted(&self, req: &ServPayReq, encryptor: &Encryptor) -> Result<ServPayResp> {
    self.call_encrypted(PATH_SERV_PAY, req, encryptor).await
  }

  /// `mchorders/zfbqrcode` — Alipay native QR pay (4.12).
  pub async fn zfb_native(&self, req: &ZfbNativeReq) -> Result<ZfbNativeResp> {
    self.call(PATH_ZFB_QR_CODE, req).await
  }

  /// `mchorders/zfbqrcode` with a digital envelope (4.12 + 2.4.4).
  pub async fn zfb_native_encrypted(
    &self,
    req: &ZfbNativeReq,
    encryptor: &Encryptor,
  ) -> Result<ZfbNativeResp> {
    self.call_encrypted(PATH_ZFB_QR_CODE, req, encryptor).await
  }

  /// `mchorders/statementurl` — statement download URL query (4.13).
  pub async fn statement_url(&self, req: &StatementUrlReq) -> Result<StatementUrlResp> {
    self.call(PATH_STATEMENT_URL, req).await
  }

  /// `mchorders/orderqrcodeapply` — order QR code apply (4.14).
  pub async fn order_qr_code_apply(&self, req: &OrderQrCodeApplyReq) -> Result<OrderQrCodeApplyResp> {
    self.call(PATH_ORDER_QR_CODE_APPLY, req).await
  }

  /// `mchorders/orderqrcodeapply` with a digital envelope (4.14 + 2.4.4).
  pub async fn order_qr_code_apply_encrypted(
    &self,
    req: &OrderQrCodeApplyReq,
    encryptor: &Encryptor,
  ) -> Result<OrderQrCodeApplyResp> {
    self
      .call_encrypted(PATH_ORDER_QR_CODE_APPLY, req, encryptor)
      .await
  }

  /// `mchorders/MiniAppOrderApply` — WeChat mini program order (4.15).
  pub async fn mini_app_order(&self, req: &MiniAppOrderReq) -> Result<MiniAppOrderResp> {
    self.call(PATH_MINI_APP_ORDER_APPLY, req).await
  }

  /// `mchorders/MiniAppOrderApply` with a digital envelope (4.15 + 2.4.4).
  pub async fn mini_app_order_encrypted(
    &self,
    req: &MiniAppOrderReq,
    encryptor: &Encryptor,
  ) -> Result<MiniAppOrderResp> {
    self
      .call_encrypted(PATH_MINI_APP_ORDER_APPLY, req, encryptor)
      .await
  }

  /// `mchorders/cloudpay` — UnionPay cloud quick pass (4.16).
  pub async fn cloud_pay(&self, req: &CloudPayReq) -> Result<CloudPayResp> {
    self.call(PATH_CLOUD_PAY, req).await
  }

  /// `mchorders/ecny/unifiedOrder` — e-CNY unified order (4.17).
  pub async fn ecny_unified_order(&self, req: &EcnyUnifiedOrderReq) -> Result<EcnyUnifiedOrderResp> {
    self.call(PATH_ECNY_UNIFIED_ORDER, req).await
  }

  /// `mchorders/ecny/contractUnifiedOrder` — e-CNY unified order with contract (4.21).
  pub async fn ecny_contract_unified_order(&self, req: &EcnyUnifiedOrderReq) -> Result<EcnyUnifiedOrderResp> {
    self.call(PATH_ECNY_CONTRACT_UNIFIED_ORDER, req).await
  }

  /// `mchorders/ecny/unifiedPayment` — e-CNY unified payment (4.18).
  pub async fn ecny_unified_payment(&self, req: &EcnyUnifiedPaymentReq) -> Result<EcnyUnifiedPaymentResp> {
    self.call(PATH_ECNY_UNIFIED_PAYMENT, req).await
  }

  /// `mchorders/ecny/subwalletpay` — e-CNY sub-wallet payment (4.19).
  pub async fn ecny_subwallet_pay(&self, req: &EcnySubwalletPayReq) -> Result<EcnySubwalletPayResp> {
    self.call(PATH_ECNY_SUBWALLET_PAY, req).await
  }

  /// `mchorders/ecny/contractsubwalletpay` — e-CNY sub-wallet payment with contract (4.20).
  pub async fn ecny_contract_subwallet_pay(&self, req: &EcnySubwalletPayReq) -> Result<EcnySubwalletPayResp> {
    self.call(PATH_ECNY_CONTRACT_SUBWALLET_PAY, req).await
  }

  /// `mchorders/paporderquery` — WeChat PAP result query (4.23).
  pub async fn pap_query(&self, req: &PapQueryReq) -> Result<PapQueryResp> {
    self.call(PATH_PAP_ORDER_QUERY, req).await
  }

  /// `mchorders/zfbapp` — Alipay APP pay (4.24).
  pub async fn zfb_app(&self, req: &ZfbAppReq) -> Result<ZfbAppResp> {
    self.call(PATH_ZFB_APP, req).await
  }

  /// `mchorders/zfbapp` with a digital envelope (4.24 + 2.4.4).
  pub async fn zfb_app_encrypted(&self, req: &ZfbAppReq, encryptor: &Encryptor) -> Result<ZfbAppResp> {
    self.call_encrypted(PATH_ZFB_APP, req, encryptor).await
  }

  /// `mchorders/zfbwap` — Alipay WAP pay (4.25).
  pub async fn zfb_wap(&self, req: &ZfbWapReq) -> Result<ZfbWapResp> {
    self.call(PATH_ZFB_WAP, req).await
  }

  /// `mchorders/zfbwap` with a digital envelope (4.25 + 2.4.4).
  pub async fn zfb_wap_encrypted(&self, req: &ZfbWapReq, encryptor: &Encryptor) -> Result<ZfbWapResp> {
    self.call_encrypted(PATH_ZFB_WAP, req, encryptor).await
  }

  /// `mchorders/openidqrybyac` — WeChat auth code to openid (4.37).
  pub async fn open_id_query(&self, req: &OpenIdQryReq) -> Result<OpenIdQryResp> {
    self.call(PATH_OPEN_ID_QRY_BY_AC, req).await
  }

  /// Build a request-level SM4 key and encrypt a sensitive field with it,
  /// returning `(ciphertext, sm4_key)`.
  ///
  /// Prefer [`Encryptor`] with the `*_encrypted` methods for new code; this
  /// helper is kept for compatibility.
  pub fn encrypt_sensitive_field(&self, plaintext: &str) -> Result<(String, [u8; 16])> {
    let key = crate::crypto::random_sm4_key();
    let ciphertext = sm4_encrypt_base64(&key, plaintext.as_bytes())?;
    Ok((ciphertext, key))
  }

  /// Download a statement/bill file from a URL returned by [`Self::bill_record`] or
  /// [`Self::statement_url`].
  pub async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    if download_url.trim().is_empty() {
      return Err(Error::invalid_param("download_url must not be empty"));
    }
    let request = HttpRequest::get(download_url).header("accept", "*/*");
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "CMB bill download returned HTTP {}",
        response.status
      )));
    }
    Ok(response.body)
  }

  /// Query the bill record (对账文件) endpoint (`/adapter`).
  ///
  /// This endpoint uses a different protocol from the payment APIs: the body
  /// is `{"requestBody": {...}}`, headers carry an SM2 `sign` (base64) and
  /// `apisign` (hex over `appid=..&secret=..&sign=..&timestamp=..`), and the
  /// response is `{code, data, message, timestamp}`.
  ///
  /// `bill_check_host` overrides the configured [`CmbpayConfig::bill_check_host`];
  /// one of them must be set because the host path differs from the payment host.
  pub async fn bill_record(
    &self,
    bill_check_host: Option<&str>,
    req: &BillRecordReq,
  ) -> Result<BillRecordResp> {
    let host = bill_check_host
      .map(str::trim)
      .filter(|s| !s.is_empty())
      .or(self.config.bill_check_host.as_deref())
      .map(|s| s.trim_end_matches('/'))
      .ok_or_else(|| {
        Error::config(
          "CMB bill check host is empty; pass bill_check_host or configure CmbpayConfig::bill_check_host",
        )
      })?;
    let url = format!("{host}{PATH_BILL_RECORD}");
    let wrapper = serde_json::json!({ "requestBody": req });
    let body = serde_json::to_vec(&wrapper)?;
    let body_text = String::from_utf8(body.clone())
      .map_err(|e| Error::UnexpectedResponse(format!("CMB bill request is not UTF-8: {e}")))?;
    let timestamp = Utc::now().timestamp().to_string();
    let sign_value = sign_base64(&self.config.private_key, &body_text)?;
    let apisign_input = format!(
      "appid={}&secret={}&sign={}&timestamp={}",
      self.config.app_id, self.config.app_secret, sign_value, timestamp
    );
    let apisign = sign_hex(&self.config.private_key, &apisign_input)?;
    let request = HttpRequest::post(url)
      .header("content-type", "application/json")
      .header("timestamp", timestamp)
      .header("appid", self.config.app_id.clone())
      .header("apisign", apisign)
      .header("sign", sign_value)
      .header("verify", "SM3withSM2")
      .header("channel", "AP")
      .header("funcCode", "BILLRECORD_GET_FORAPI")
      .header("sysCode", "AP")
      .body(body);
    let response = self.http.send(request).await?;
    let text = response.text();
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "CMB bill check returned HTTP {}: {}",
        response.status,
        truncate(&text, 512)
      )));
    }
    let bill_resp: BillRecordResp = serde_json::from_str(&text)?;
    match bill_resp.code.as_str() {
      BILL_RECORD_CODE_SUCCESS => Ok(bill_resp),
      BILL_RECORD_CODE_BILL_EMPTY => Err(Error::Channel(ChannelError::new(
        &bill_resp.code,
        format!(
          "CMB bill file is empty: {} - {}",
          bill_resp.code, bill_resp.message
        ),
      ))),
      BILL_RECORD_CODE_NOT_GENERATED_1 | BILL_RECORD_CODE_NOT_GENERATED_2 => {
        Err(Error::Channel(ChannelError::new(
          &bill_resp.code,
          format!(
            "CMB bill not generated yet: {} - {}",
            bill_resp.code, bill_resp.message
          ),
        )))
      }
      BILL_RECORD_CODE_NO_BILL_1 | BILL_RECORD_CODE_NO_BILL_2 => Err(Error::Channel(ChannelError::new(
        &bill_resp.code,
        format!(
          "CMB no bill for the day: {} - {}",
          bill_resp.code, bill_resp.message
        ),
      ))),
      _ => Err(Error::Channel(ChannelError::new(
        &bill_resp.code,
        format!(
          "CMB bill record query failed: {} - {}",
          bill_resp.code, bill_resp.message
        ),
      ))),
    }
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

  /// Parse and verify a CMB notification into the typed [`NotifyData`]
  /// (mirrors gopay's `ParseNotify`).
  ///
  /// `raw` holds every url-decoded field after expanding the `biz_content`
  /// envelope, so extension fields not modelled by [`NotifyData`] remain
  /// accessible.
  pub fn parse_notify_data(&self, body: &[u8]) -> Result<NotifyData> {
    let params = self.parse_notify(body)?;
    let mut notify: NotifyData = serde_json::from_value(serde_json::to_value(&params)?)?;
    notify.raw = params;
    Ok(notify)
  }

  /// Verify a notification and translate it into a unified [`NotifyEvent`].
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    let notify = self.parse_notify_data(&request.body)?;
    let params = notify.raw.clone();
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
          order_id: request.out_trade_no.clone(),
          user_id,
          notify_url,
          txn_amt: request.amount.cents().to_string(),
          currency_code: Some("156".to_string()),
          body: Some(request.subject.clone()),
          mch_reserved: request.attach.clone(),
          ..QrCodeApplyReq::default()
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
          ..OnlinePayReq::default()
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
      ..OrderQueryReq::default()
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
      orig_order_id: Some(request.out_trade_no.clone()),
      user_id: "0001".to_string(),
      refund_amt: request.refund_amount.cents().to_string(),
      txn_amt: request.total_amount.map(|amount| amount.cents().to_string()),
      notify_url: request
        .notify_url
        .clone()
        .or_else(|| self.config.notify_url.clone()),
      refund_reason: request.reason.clone(),
      ..RefundReq::default()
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

#[async_trait]
impl BillChannel for CmbpayClient {
  fn name(&self) -> &'static str {
    "cmbpay"
  }

  async fn apply_bill(&self, request: &BillRequest) -> Result<BillResponse> {
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let bill_type = match &request.bill_type {
      BillType::Trade => "JH_JZ".to_string(),
      BillType::Other(other) => other.clone(),
      BillType::FundFlow | BillType::ProfitShare => {
        return Err(Error::invalid_param(
          "CMB bill check supports trade bills (JH_JZ) or a channel-specific BillType::Other",
        ));
      }
    };
    let resp = self
      .bill_record(
        None,
        &BillRecordReq {
          merchant_no: self.config.mer_id.clone(),
          bill_date: request.bill_date.clone(),
          bill_type,
        },
      )
      .await?;
    let data = resp
      .data
      .clone()
      .ok_or_else(|| Error::UnexpectedResponse("CMB bill record response missing data".to_string()))?;
    if data.download_url.is_empty() {
      return Err(Error::UnexpectedResponse(
        "CMB bill record response missing downloadUrl".to_string(),
      ));
    }
    Ok(BillResponse {
      download_url: data.download_url.clone(),
      hash_type: None,
      hash_value: None,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    CmbpayClient::download_bill(self, download_url).await
  }
}

/// Returns `true` when `err` is CMB's platform internal error
/// (`errCode = SYSTERM_ERROR`).
///
/// For payment, refund and query APIs this error means the transaction result
/// is unknown: query the order until the state is definite instead of treating
/// the payment as failed.
pub fn is_system_error(err: &Error) -> bool {
  matches!(err, Error::Channel(channel) if channel.code == crate::endpoints::ERR_SYSTEM_ERROR)
}
