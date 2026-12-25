//! WeChat Pay v2 (XML) client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use base64::Engine as _;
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
use serde_json::{Map, Value, json};

use crate::v2::config::WechatV2Config;
use crate::v2::models::{
  AuthCodeToOpenIdRequest, AuthCodeToOpenIdResponse, BatchQueryCommentRequest, CloseOrderRequest,
  CloseOrderResponse, DownloadBillRequest, DownloadFundFlowRequest, MicropayRequest, MicropayResponse,
  NotifyRequest as WechatNotifyRequest, NotifyResponse, OrderQueryRequest, OrderQueryResponse,
  PayBankRequest, PayBankResponse, ProfitSharingFinishRequest, ProfitSharingMerchantRatioQueryRequest,
  ProfitSharingMerchantRatioResponse, ProfitSharingOrderAmountQueryRequest,
  ProfitSharingOrderAmountQueryResponse, ProfitSharingQueryRequest, ProfitSharingQueryResponse,
  ProfitSharingReceiver, ProfitSharingReceiverRequest, ProfitSharingReceiverResponse, ProfitSharingRequest,
  ProfitSharingResponse, ProfitSharingReturnQueryRequest, ProfitSharingReturnRequest,
  ProfitSharingReturnResponse, QueryBankRequest, QueryBankResponse, QueryRedRecordRequest,
  QueryRedRecordResponse, QueryRefundRequest as WxQueryRefundRequest, QueryRefundResponse, RedPacketRequest,
  RefundNotify, RefundNotifyRequest, RefundOrderRequest, RefundQueryItem, RefundResponse as WxRefundResponse,
  ReportRequest, ReportResponse, ReverseRequest, ReverseResponse, RsaPublicKeyResponse,
  SendRedPacketResponse, TransferInfoRequest, TransferRequest as WxTransferRequest, TransfersInfoResponse,
  TransfersResponse, UnifiedOrderRequest, UnifiedOrderResponse, WxResponse,
};
use crate::v2::sign::{
  SignType, app_pay_params, decrypt_refund_notify_req_info, jsapi_pay_params, sign_params, verify_params,
};
use crate::v2::xml::{parse_xml, to_xml};

/// WeChat Pay v2 endpoint paths (relative to the configured base URL).
pub mod endpoints {
  /// `POST /pay/micropay`
  pub const MICRO_PAY: &str = "/pay/micropay";
  /// `POST /pay/unifiedorder`
  pub const UNIFIED_ORDER: &str = "/pay/unifiedorder";
  /// `POST /pay/orderquery`
  pub const ORDER_QUERY: &str = "/pay/orderquery";
  /// `POST /pay/closeorder`
  pub const CLOSE_ORDER: &str = "/pay/closeorder";
  /// `POST /secapi/pay/refund` (client certificate)
  pub const REFUND: &str = "/secapi/pay/refund";
  /// `POST /secapi/pay/reverse` (client certificate)
  pub const REVERSE: &str = "/secapi/pay/reverse";
  /// `POST /pay/refundquery`
  pub const REFUND_QUERY: &str = "/pay/refundquery";
  /// `POST /pay/downloadbill`
  pub const DOWNLOAD_BILL: &str = "/pay/downloadbill";
  /// `POST /pay/downloadfundflow` (client certificate)
  pub const DOWNLOAD_FUND_FLOW: &str = "/pay/downloadfundflow";
  /// `POST /payitil/report`
  pub const REPORT: &str = "/payitil/report";
  /// `POST /billcommentsp/batchquerycomment` (client certificate)
  pub const BATCH_QUERY_COMMENT: &str = "/billcommentsp/batchquerycomment";
  /// `POST /mmpaymkttransfers/promotion/transfers` (client certificate)
  pub const TRANSFERS: &str = "/mmpaymkttransfers/promotion/transfers";
  /// `POST /mmpaymkttransfers/gettransferinfo` (client certificate)
  pub const GET_TRANSFER_INFO: &str = "/mmpaymkttransfers/gettransferinfo";
  /// `POST /mmpaymkttransfers/sendredpack` (client certificate)
  pub const SEND_CASH_RED: &str = "/mmpaymkttransfers/sendredpack";
  /// `POST /mmpaymkttransfers/sendgroupredpack` (client certificate)
  pub const SEND_GROUP_CASH_RED: &str = "/mmpaymkttransfers/sendgroupredpack";
  /// `POST /mmpaymkttransfers/sendminiprogramhb` (client certificate)
  pub const SEND_APPLET_RED: &str = "/mmpaymkttransfers/sendminiprogramhb";
  /// `POST /mmpaymkttransfers/gethbinfo` (client certificate)
  pub const GET_RED_RECORD: &str = "/mmpaymkttransfers/gethbinfo";
  /// `POST /tools/authcodetoopenid`
  pub const AUTH_CODE_TO_OPENID: &str = "/tools/authcodetoopenid";
  /// `POST /secapi/pay/profitsharing` (client certificate)
  pub const PROFIT_SHARING: &str = "/secapi/pay/profitsharing";
  /// `POST /secapi/pay/multiprofitsharing` (client certificate)
  pub const MULTI_PROFIT_SHARING: &str = "/secapi/pay/multiprofitsharing";
  /// `POST /pay/profitsharingquery`
  pub const PROFIT_SHARING_QUERY: &str = "/pay/profitsharingquery";
  /// `POST /pay/profitsharingaddreceiver`
  pub const PROFIT_SHARING_ADD_RECEIVER: &str = "/pay/profitsharingaddreceiver";
  /// `POST /pay/profitsharingremovereceiver`
  pub const PROFIT_SHARING_REMOVE_RECEIVER: &str = "/pay/profitsharingremovereceiver";
  /// `POST /secapi/pay/profitsharingfinish` (client certificate)
  pub const PROFIT_SHARING_FINISH: &str = "/secapi/pay/profitsharingfinish";
  /// `POST /pay/profitsharingorderamountquery`
  pub const PROFIT_SHARING_ORDER_AMOUNT_QUERY: &str = "/pay/profitsharingorderamountquery";
  /// `POST /pay/profitsharingmerchantratioquery`
  pub const PROFIT_SHARING_MERCHANT_RATIO_QUERY: &str = "/pay/profitsharingmerchantratioquery";
  /// `POST /secapi/pay/profitsharingreturn` (client certificate)
  pub const PROFIT_SHARING_RETURN: &str = "/secapi/pay/profitsharingreturn";
  /// `POST /pay/profitsharingreturnquery`
  pub const PROFIT_SHARING_RETURN_QUERY: &str = "/pay/profitsharingreturnquery";
  /// `POST /mmpaysptrans/pay_bank` (client certificate)
  pub const PAY_BANK: &str = "/mmpaysptrans/pay_bank";
  /// `POST /mmpaysptrans/query_bank` (client certificate)
  pub const QUERY_BANK: &str = "/mmpaysptrans/query_bank";
  /// `POST /risk/getpublickey` on the fraud host (client certificate)
  pub const GET_RSA_PUBLIC_KEY: &str = "/risk/getpublickey";
  /// `POST /cgi-bin/mch/customs/customdeclareorder` — customs declaration.
  pub const CUSTOMS_DECLARE_ORDER: &str = "/cgi-bin/mch/customs/customdeclareorder";
  /// `POST /cgi-bin/mch/customs/customdeclarequery` — customs declaration query.
  pub const CUSTOMS_DECLARE_QUERY: &str = "/cgi-bin/mch/customs/customdeclarequery";
  /// `POST /cgi-bin/mch/newcustoms/customdeclareredeclare` — customs re-declaration.
  pub const CUSTOMS_REDECLARE_ORDER: &str = "/cgi-bin/mch/newcustoms/customdeclareredeclare";
  /// `GET /papay/entrustweb` — service-account pure contract signing URL.
  pub const ENTRUST_PUBLIC: &str = "/papay/entrustweb";
  /// `POST /papay/preentrustweb` — App pure contract pre-signing.
  pub const ENTRUST_APP_PRE: &str = "/papay/preentrustweb";
  /// `GET /papay/h5entrustweb` — H5 pure contract signing.
  pub const ENTRUST_H5: &str = "/papay/h5entrustweb";
  /// `POST /pay/contractorder` — contract signing during payment.
  pub const ENTRUST_PAYING: &str = "/pay/contractorder";
  /// `POST /papay/querycontract` — query a contract.
  pub const ENTRUST_QUERY: &str = "/papay/querycontract";
  /// `POST /pay/pappayapply` — apply a deduction under a contract.
  pub const ENTRUST_APPLY_PAY: &str = "/pay/pappayapply";
  /// `POST /papay/deletecontract` — terminate a contract.
  pub const ENTRUST_DELETE: &str = "/papay/deletecontract";
}

/// Options controlling how a v2 XML request is signed and sent.
#[derive(Debug, Clone, Copy)]
#[allow(clippy::struct_excessive_bools)]
pub(super) struct RequestOptions {
  /// Use the client-certificate HTTP client.
  pub(super) tls: bool,
  /// Force a signature type and include `sign_type` in the request.
  pub(super) force_sign_type: Option<SignType>,
  /// Add `appid` when missing.
  pub(super) add_appid: bool,
  /// Add `mch_id` when missing.
  pub(super) add_mch_id: bool,
  /// Add `nonce_str` when missing.
  pub(super) add_nonce_str: bool,
  /// Use the fraud host (`fraud.mch.weixin.qq.com`) instead of the API host.
  pub(super) fraud_host: bool,
  /// Return raw response bytes instead of parsing XML (for bill downloads).
  pub(super) raw_response: bool,
}

impl Default for RequestOptions {
  fn default() -> Self {
    Self {
      tls: false,
      force_sign_type: None,
      add_appid: true,
      add_mch_id: true,
      add_nonce_str: true,
      fraud_host: false,
      raw_response: false,
    }
  }
}

impl RequestOptions {
  pub(super) fn tls(mut self) -> Self {
    self.tls = true;
    self
  }

  pub(super) fn sign_type(mut self, sign_type: SignType) -> Self {
    self.force_sign_type = Some(sign_type);
    self
  }

  pub(super) fn no_appid(mut self) -> Self {
    self.add_appid = false;
    self
  }

  pub(super) fn no_mch_id(mut self) -> Self {
    self.add_mch_id = false;
    self
  }

  pub(super) fn no_nonce_str(mut self) -> Self {
    self.add_nonce_str = false;
    self
  }
}

/// A request ready to be sent: signed XML body and effective routing.
struct PreparedRequest {
  path: String,
  base_url: String,
  body: String,
  sign_type: SignType,
  api_key: String,
}

/// Signed request fields plus effective routing (used by XML POST and GET
/// endpoints).
pub(super) struct SignedRequest {
  pub(super) path: String,
  pub(super) base_url: String,
  pub(super) map: BTreeMap<String, String>,
  pub(super) sign_type: SignType,
  pub(super) api_key: String,
}

/// Map a production path to its `/sandboxnew` equivalent.
fn sandbox_path(path: &str) -> Result<&'static str> {
  match path {
    endpoints::MICRO_PAY => Ok("/sandboxnew/pay/micropay"),
    endpoints::UNIFIED_ORDER => Ok("/sandboxnew/pay/unifiedorder"),
    endpoints::ORDER_QUERY => Ok("/sandboxnew/pay/orderquery"),
    endpoints::CLOSE_ORDER => Ok("/sandboxnew/pay/closeorder"),
    endpoints::REFUND => Ok("/sandboxnew/pay/refund"),
    endpoints::REVERSE => Ok("/sandboxnew/pay/reverse"),
    endpoints::REFUND_QUERY => Ok("/sandboxnew/pay/refundquery"),
    endpoints::DOWNLOAD_BILL => Ok("/sandboxnew/pay/downloadbill"),
    endpoints::REPORT => Ok("/sandboxnew/payitil/report"),
    other => Err(Error::invalid_param(format!(
      "WeChat v2 endpoint {other} is not supported in the sandbox environment"
    ))),
  }
}

/// WeChat Pay v2 (XML protocol) client.
///
/// Cloning is cheap: the inner HTTP clients are shared.
#[derive(Clone)]
pub struct WechatV2Client {
  pub(super) config: WechatV2Config,
  pub(super) http: HttpClient,
  pub(super) tls_http: HttpClient,
  pub(super) sandbox_key: std::sync::Arc<std::sync::RwLock<Option<String>>>,
}

impl std::fmt::Debug for WechatV2Client {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("WechatV2Client")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl WechatV2Client {
  /// Create a client from configuration.
  pub fn new(config: WechatV2Config) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    let tls_http = match (&config.client_cert_pem, &config.client_key_pem) {
      (Some(cert), Some(key)) => {
        let mut pem = cert.clone();
        if !pem.ends_with(b"\n") {
          pem.push(b'\n');
        }
        pem.extend_from_slice(key);
        let identity = reqwest::Identity::from_pem(&pem)
          .map_err(|e| Error::config(format!("invalid WeChat client certificate: {e}")))?;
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
      sandbox_key: std::sync::Arc::new(std::sync::RwLock::new(None)),
    })
  }

  /// Access the client configuration.
  pub fn config(&self) -> &WechatV2Config {
    &self.config
  }

  // ------------------------------------------------------------------
  // Request plumbing
  // ------------------------------------------------------------------

  /// Execute an arbitrary v2 XML endpoint.
  ///
  /// `fields` is the JSON object of request fields; nested objects are
  /// serialized to JSON strings (matching WeChat's `scene_info` convention).
  /// `appid` / `mch_id` / `nonce_str` / `sign` are added automatically.
  pub async fn execute_xml(&self, path: &str, fields: Value) -> Result<BTreeMap<String, String>> {
    self.send_xml(path, fields, RequestOptions::default()).await
  }

  /// Execute an arbitrary v2 XML endpoint requiring the client certificate.
  pub async fn execute_xml_tls(&self, path: &str, fields: Value) -> Result<BTreeMap<String, String>> {
    self.send_xml(path, fields, RequestOptions::default().tls()).await
  }

  pub(super) async fn send_xml(
    &self,
    path: &str,
    fields: Value,
    options: RequestOptions,
  ) -> Result<BTreeMap<String, String>> {
    let prepared = self.prepare_request(path, &fields, options).await?;
    let request = HttpRequest::post(format!("{}{}", prepared.base_url, prepared.path))
      .header("content-type", "text/xml;charset=utf-8")
      .header("accept", "text/xml")
      .body(prepared.body.into_bytes());
    let client = if options.tls { &self.tls_http } else { &self.http };
    let response = client.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "WeChat v2 gateway returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    let text = response.text();
    if options.raw_response {
      return Ok(BTreeMap::from([("__raw__".to_string(), text)]));
    }
    if text.contains("<html") || text.contains("<HTML") {
      return Err(Error::UnexpectedResponse(format!(
        "WeChat v2 gateway returned HTML: {}",
        truncate(&text, 256)
      )));
    }
    let parsed = parse_xml(&text)?;
    if self.config.verify_response && parsed.contains_key("sign") {
      let response_sign_type = match parsed.get("sign_type").filter(|s| !s.is_empty()) {
        Some(value) => SignType::parse(value)?,
        None => prepared.sign_type,
      };
      verify_params(&parsed, &prepared.api_key, response_sign_type)?;
    }
    check_business(&parsed)?;
    Ok(parsed)
  }

  /// Build the signed fields, effective path, base URL and API key for a
  /// request (handling sandbox rewriting and the sandbox key fetch).
  pub(super) async fn sign_request(
    &self,
    path: &str,
    fields: &Value,
    options: RequestOptions,
  ) -> Result<SignedRequest> {
    let sandbox = self.config.sandbox && !options.fraud_host;
    let effective_path = if sandbox {
      sandbox_path(path)?.to_string()
    } else {
      path.to_string()
    };
    let api_key = if sandbox {
      self.sandbox_api_key().await?
    } else {
      self.config.api_key.clone()
    };
    let mut map = value_to_fields(fields);
    if options.add_appid {
      map
        .entry("appid".to_string())
        .or_insert_with(|| self.config.app_id.clone());
    }
    if options.add_mch_id {
      map
        .entry("mch_id".to_string())
        .or_insert_with(|| self.config.mch_id.clone());
    }
    if options.add_nonce_str {
      map.entry("nonce_str".to_string()).or_insert_with(random_nonce);
    }

    let sign_type = if sandbox {
      // WeChat sandbox only supports MD5 signing.
      map.insert("sign_type".to_string(), SignType::Md5.as_str().to_string());
      SignType::Md5
    } else if let Some(forced) = options.force_sign_type {
      map.insert("sign_type".to_string(), forced.as_str().to_string());
      forced
    } else if let Some(existing) = map.get("sign_type").filter(|s| !s.is_empty()) {
      SignType::parse(existing)?
    } else if self.config.sign_type == SignType::HmacSha256 {
      // The server needs to know the algorithm; MD5 is the default and is
      // omitted to match gopay's wire format.
      map.insert("sign_type".to_string(), SignType::HmacSha256.as_str().to_string());
      SignType::HmacSha256
    } else {
      self.config.sign_type
    };
    let sign = sign_params(&map, sign_type, &api_key)?;
    map.insert("sign".to_string(), sign);

    let base_url = if options.fraud_host {
      self.config.fraud_base_url.clone()
    } else {
      self.config.base_url.clone()
    };
    Ok(SignedRequest {
      path: effective_path,
      base_url,
      map,
      sign_type,
      api_key,
    })
  }

  /// Build the signed XML body, effective path, base URL and API key for a
  /// request (handling sandbox rewriting and the sandbox key fetch).
  async fn prepare_request(
    &self,
    path: &str,
    fields: &Value,
    options: RequestOptions,
  ) -> Result<PreparedRequest> {
    let signed = self.sign_request(path, fields, options).await?;
    Ok(PreparedRequest {
      path: signed.path,
      base_url: signed.base_url,
      body: to_xml(&signed.map),
      sign_type: signed.sign_type,
      api_key: signed.api_key,
    })
  }

  /// Fetch (and cache) the sandbox API key from `/sandboxnew/pay/getsignkey`.
  async fn sandbox_api_key(&self) -> Result<String> {
    if let Ok(guard) = self.sandbox_key.read()
      && let Some(key) = guard.as_ref()
    {
      return Ok(key.clone());
    }
    let nonce = random_nonce();
    let mut map = BTreeMap::new();
    map.insert("mch_id".to_string(), self.config.mch_id.clone());
    map.insert("nonce_str".to_string(), nonce);
    let sign = sign_params(&map, SignType::Md5, &self.config.api_key)?;
    map.insert("sign".to_string(), sign);
    let request = HttpRequest::post(&self.config.sandbox_sign_key_url)
      .header("content-type", "text/xml;charset=utf-8")
      .header("accept", "text/xml")
      .body(to_xml(&map).into_bytes());
    let response = self.http.send(request).await?;
    let text = response.text();
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "WeChat sandbox get-sign-key returned HTTP {}: {}",
        response.status,
        truncate(&text, 256)
      )));
    }
    let parsed = parse_xml(&text)?;
    check_business(&parsed)?;
    let key = parsed
      .get("sandbox_signkey")
      .cloned()
      .filter(|s| !s.is_empty())
      .ok_or_else(|| {
        Error::UnexpectedResponse("WeChat sandbox response missing sandbox_signkey".to_string())
      })?;
    if let Ok(mut guard) = self.sandbox_key.write() {
      *guard = Some(key.clone());
    }
    Ok(key)
  }

  pub(super) async fn call<T: serde::de::DeserializeOwned>(
    &self,
    path: &str,
    fields: Value,
    options: RequestOptions,
  ) -> Result<T> {
    let map = self.send_xml(path, fields, options).await?;
    let json = serde_json::to_value(&map)?;
    Ok(serde_json::from_value(json)?)
  }

  /// Send a signed GET request with query parameters and parse the XML
  /// response (used by WeChat v2 `papay` GET endpoints).
  pub(super) async fn send_get_xml(
    &self,
    base_url: &str,
    path: &str,
    query: &BTreeMap<String, String>,
    default_sign_type: SignType,
  ) -> Result<BTreeMap<String, String>> {
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    for (key, value) in query {
      serializer.append_pair(key, value);
    }
    let url = format!("{base_url}{path}?{}", serializer.finish());
    let request = HttpRequest::get(url).header("accept", "text/xml");
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "WeChat v2 gateway returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    let text = response.text();
    if text.contains("<html") || text.contains("<HTML") {
      return Err(Error::UnexpectedResponse(format!(
        "WeChat v2 gateway returned HTML: {}",
        truncate(&text, 256)
      )));
    }
    let parsed = parse_xml(&text)?;
    if self.config.verify_response && parsed.contains_key("sign") {
      let response_sign_type = match parsed.get("sign_type").filter(|s| !s.is_empty()) {
        Some(value) => SignType::parse(value)?,
        None => default_sign_type,
      };
      verify_params(&parsed, &self.config.api_key, response_sign_type)?;
    }
    check_business(&parsed)?;
    Ok(parsed)
  }

  // ------------------------------------------------------------------
  // Payment APIs
  // ------------------------------------------------------------------

  /// `POST /pay/unifiedorder` — create a unified order.
  pub async fn unified_order(&self, request: &UnifiedOrderRequest) -> Result<UnifiedOrderResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.body.trim().is_empty() {
      return Err(Error::invalid_param("body must not be empty"));
    }
    if request.total_fee <= 0 {
      return Err(Error::invalid_param("total_fee must be positive"));
    }
    if request.trade_type.trim().is_empty() {
      return Err(Error::invalid_param("trade_type must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(endpoints::UNIFIED_ORDER, fields, RequestOptions::default())
      .await
  }

  /// `POST /pay/micropay` — submit a payment barcode.
  pub async fn micro_pay(&self, request: &MicropayRequest) -> Result<MicropayResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.auth_code.trim().is_empty() {
      return Err(Error::invalid_param("auth_code must not be empty"));
    }
    if request.total_fee <= 0 {
      return Err(Error::invalid_param("total_fee must be positive"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(endpoints::MICRO_PAY, fields, RequestOptions::default())
      .await
  }

  /// `POST /pay/orderquery` — query an order.
  pub async fn order_query(&self, request: &OrderQueryRequest) -> Result<OrderQueryResponse> {
    if request.out_trade_no.is_none() && request.transaction_id.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and transaction_id must not both be empty",
      ));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(endpoints::ORDER_QUERY, fields, RequestOptions::default())
      .await
  }

  /// `POST /pay/closeorder` — close an unpaid order.
  pub async fn close_order(&self, request: &CloseOrderRequest) -> Result<CloseOrderResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(endpoints::CLOSE_ORDER, fields, RequestOptions::default())
      .await
  }

  /// `POST /secapi/pay/refund` — apply for a refund (requires client certificate).
  pub async fn refund_order(&self, request: &RefundOrderRequest) -> Result<WxRefundResponse> {
    if request.out_trade_no.is_none() && request.transaction_id.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and transaction_id must not both be empty",
      ));
    }
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    if request.total_fee <= 0 || request.refund_fee <= 0 {
      return Err(Error::invalid_param("total_fee and refund_fee must be positive"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(endpoints::REFUND, fields, RequestOptions::default().tls())
      .await
  }

  /// `POST /pay/refundquery` — query a refund.
  pub async fn refund_query(&self, request: &WxQueryRefundRequest) -> Result<QueryRefundResponse> {
    if request.out_trade_no.is_none()
      && request.transaction_id.is_none()
      && request.out_refund_no.is_none()
      && request.refund_id.is_none()
    {
      return Err(Error::invalid_param(
        "one of out_trade_no, transaction_id, out_refund_no or refund_id is required",
      ));
    }
    let fields = serde_json::to_value(request)?;
    let map = self
      .send_xml(endpoints::REFUND_QUERY, fields, RequestOptions::default())
      .await?;
    let mut response: QueryRefundResponse = serde_json::from_value(serde_json::to_value(&map)?)?;
    response.refunds = parse_refund_items(&map);
    Ok(response)
  }

  /// `POST /secapi/pay/reverse` — reverse (撤销) an order (requires client certificate).
  pub async fn reverse(&self, request: &ReverseRequest) -> Result<ReverseResponse> {
    if request.out_trade_no.is_none() && request.transaction_id.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and transaction_id must not both be empty",
      ));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(endpoints::REVERSE, fields, RequestOptions::default().tls())
      .await
  }

  /// `POST /payitil/report` — report API execution status (交易保障).
  pub async fn report(&self, request: &ReportRequest) -> Result<ReportResponse> {
    if request.interface_url.trim().is_empty() {
      return Err(Error::invalid_param("interface_url must not be empty"));
    }
    if request.return_code.trim().is_empty() {
      return Err(Error::invalid_param("return_code must not be empty"));
    }
    if request.return_msg.trim().is_empty() {
      return Err(Error::invalid_param("return_msg must not be empty"));
    }
    if request.result_code.trim().is_empty() {
      return Err(Error::invalid_param("result_code must not be empty"));
    }
    if request.user_ip.trim().is_empty() {
      return Err(Error::invalid_param("user_ip must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(endpoints::REPORT, fields, RequestOptions::default())
      .await
  }

  /// `POST /tools/authcodetoopenid` — exchange a payment barcode for an openid.
  pub async fn auth_code_to_openid(
    &self,
    request: &AuthCodeToOpenIdRequest,
  ) -> Result<AuthCodeToOpenIdResponse> {
    if request.auth_code.trim().is_empty() {
      return Err(Error::invalid_param("auth_code must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(endpoints::AUTH_CODE_TO_OPENID, fields, RequestOptions::default())
      .await
  }

  // ------------------------------------------------------------------
  // Transfers (企业付款)
  // ------------------------------------------------------------------

  /// `POST /mmpaymkttransfers/promotion/transfers` — transfer to a user's
  /// WeChat balance (requires client certificate).
  ///
  /// WeChat uses `mch_appid` / `mchid` instead of `appid` / `mch_id`.
  pub async fn transfer_to_balance(&self, request: &WxTransferRequest) -> Result<TransfersResponse> {
    if request.partner_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("partner_trade_no must not be empty"));
    }
    if request.openid.trim().is_empty() {
      return Err(Error::invalid_param("openid must not be empty"));
    }
    if request.amount <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let mut fields = serde_json::to_value(request)?;
    if let Value::Object(map) = &mut fields {
      map.insert("mch_appid".to_string(), json!(self.config.app_id));
      map.insert("mchid".to_string(), json!(self.config.mch_id));
    }
    self
      .call(
        endpoints::TRANSFERS,
        fields,
        RequestOptions::default().tls().no_appid().no_mch_id(),
      )
      .await
  }

  /// `POST /mmpaymkttransfers/gettransferinfo` — query a transfer.
  pub async fn get_transfer_info(&self, request: &TransferInfoRequest) -> Result<TransfersInfoResponse> {
    if request.partner_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("partner_trade_no must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::GET_TRANSFER_INFO,
        fields,
        RequestOptions::default().tls(),
      )
      .await
  }

  /// `POST /mmpaysptrans/pay_bank` — transfer to a bank card (requires client certificate).
  pub async fn pay_bank(&self, request: &PayBankRequest) -> Result<PayBankResponse> {
    if request.partner_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("partner_trade_no must not be empty"));
    }
    if request.enc_bank_no.trim().is_empty() || request.enc_true_name.trim().is_empty() {
      return Err(Error::invalid_param(
        "enc_bank_no and enc_true_name must not be empty",
      ));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::PAY_BANK,
        fields,
        RequestOptions::default().tls().no_appid(),
      )
      .await
  }

  /// `POST /mmpaysptrans/query_bank` — query a bank card transfer.
  pub async fn query_bank(&self, request: &QueryBankRequest) -> Result<QueryBankResponse> {
    if request.partner_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("partner_trade_no must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::QUERY_BANK,
        fields,
        RequestOptions::default().tls().no_appid(),
      )
      .await
  }

  /// `POST /risk/getpublickey` on the fraud host — fetch WeChat's RSA public
  /// key for encrypting bank card fields (requires client certificate).
  pub async fn get_rsa_public_key(&self, sign_type: Option<SignType>) -> Result<RsaPublicKeyResponse> {
    let st = sign_type.unwrap_or(self.config.sign_type);
    let fields = json!({ "mch_id": self.config.mch_id, "sign_type": st.as_str() });
    let options = RequestOptions {
      tls: true,
      force_sign_type: Some(st),
      add_appid: false,
      add_mch_id: false,
      add_nonce_str: true,
      fraud_host: true,
      raw_response: false,
    };
    self.call(endpoints::GET_RSA_PUBLIC_KEY, fields, options).await
  }

  // ------------------------------------------------------------------
  // Profit sharing (分账)
  // ------------------------------------------------------------------

  /// `POST /secapi/pay/profitsharing` — single profit-sharing request
  /// (requires client certificate).
  pub async fn profit_sharing(&self, request: &ProfitSharingRequest) -> Result<ProfitSharingResponse> {
    self
      .profit_sharing_inner(request, endpoints::PROFIT_SHARING)
      .await
  }

  /// `POST /secapi/pay/multiprofitsharing` — multi profit-sharing request
  /// (requires client certificate).
  pub async fn multi_profit_sharing(&self, request: &ProfitSharingRequest) -> Result<ProfitSharingResponse> {
    self
      .profit_sharing_inner(request, endpoints::MULTI_PROFIT_SHARING)
      .await
  }

  async fn profit_sharing_inner(
    &self,
    request: &ProfitSharingRequest,
    path: &str,
  ) -> Result<ProfitSharingResponse> {
    if request.transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    if request.out_order_no.trim().is_empty() {
      return Err(Error::invalid_param("out_order_no must not be empty"));
    }
    if request.receivers.is_empty() {
      return Err(Error::invalid_param("receivers must not be empty"));
    }
    let receivers = serde_json::to_string(&request.receivers)?;
    let mut fields = serde_json::to_value(request)?;
    if let Value::Object(map) = &mut fields {
      map.insert("receivers".to_string(), json!(receivers));
    }
    self
      .call(
        path,
        fields,
        RequestOptions::default().tls().sign_type(SignType::HmacSha256),
      )
      .await
  }

  /// `POST /pay/profitsharingquery` — query a profit-sharing result.
  pub async fn profit_sharing_query(
    &self,
    request: &ProfitSharingQueryRequest,
  ) -> Result<ProfitSharingQueryResponse> {
    if request.transaction_id.trim().is_empty() || request.out_order_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "transaction_id and out_order_no must not be empty",
      ));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::PROFIT_SHARING_QUERY,
        fields,
        RequestOptions::default()
          .no_appid()
          .sign_type(SignType::HmacSha256),
      )
      .await
  }

  /// `POST /pay/profitsharingaddreceiver` — add a profit-sharing receiver.
  pub async fn profit_sharing_add_receiver(
    &self,
    request: &ProfitSharingReceiverRequest,
  ) -> Result<ProfitSharingReceiverResponse> {
    self
      .profit_sharing_receiver_inner(request, endpoints::PROFIT_SHARING_ADD_RECEIVER)
      .await
  }

  /// `POST /pay/profitsharingremovereceiver` — remove a profit-sharing receiver.
  pub async fn profit_sharing_remove_receiver(
    &self,
    request: &ProfitSharingReceiverRequest,
  ) -> Result<ProfitSharingReceiverResponse> {
    self
      .profit_sharing_receiver_inner(request, endpoints::PROFIT_SHARING_REMOVE_RECEIVER)
      .await
  }

  async fn profit_sharing_receiver_inner(
    &self,
    request: &ProfitSharingReceiverRequest,
    path: &str,
  ) -> Result<ProfitSharingReceiverResponse> {
    let receiver = serde_json::to_string(&request.receiver)?;
    let fields = json!({ "receiver": receiver });
    self
      .call(
        path,
        fields,
        RequestOptions::default().sign_type(SignType::HmacSha256),
      )
      .await
  }

  /// `POST /secapi/pay/profitsharingfinish` — finish profit sharing and unfreeze
  /// the remaining amount (requires client certificate).
  pub async fn profit_sharing_finish(
    &self,
    request: &ProfitSharingFinishRequest,
  ) -> Result<ProfitSharingResponse> {
    if request.transaction_id.trim().is_empty() || request.out_order_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "transaction_id and out_order_no must not be empty",
      ));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::PROFIT_SHARING_FINISH,
        fields,
        RequestOptions::default().tls().sign_type(SignType::HmacSha256),
      )
      .await
  }

  /// `POST /pay/profitsharingorderamountquery` — query the remaining
  /// unsplit amount for an order.
  pub async fn profit_sharing_order_amount_query(
    &self,
    request: &ProfitSharingOrderAmountQueryRequest,
  ) -> Result<ProfitSharingOrderAmountQueryResponse> {
    if request.transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::PROFIT_SHARING_ORDER_AMOUNT_QUERY,
        fields,
        RequestOptions::default().tls().sign_type(SignType::HmacSha256),
      )
      .await
  }

  /// `POST /pay/profitsharingmerchantratioquery` — query the maximum
  /// profit-sharing ratio.
  pub async fn profit_sharing_merchant_ratio_query(
    &self,
    request: &ProfitSharingMerchantRatioQueryRequest,
  ) -> Result<ProfitSharingMerchantRatioResponse> {
    if request.sub_mch_id.is_none() && request.brand_mch_id.is_none() {
      return Err(Error::invalid_param(
        "sub_mch_id and brand_mch_id must not both be empty",
      ));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::PROFIT_SHARING_MERCHANT_RATIO_QUERY,
        fields,
        RequestOptions::default().tls().sign_type(SignType::HmacSha256),
      )
      .await
  }

  /// `POST /secapi/pay/profitsharingreturn` — return a profit-sharing amount
  /// (requires client certificate).
  pub async fn profit_sharing_return(
    &self,
    request: &ProfitSharingReturnRequest,
  ) -> Result<ProfitSharingReturnResponse> {
    if request.order_id.is_none() && request.out_order_no.is_none() {
      return Err(Error::invalid_param(
        "order_id and out_order_no must not both be empty",
      ));
    }
    if request.out_return_no.trim().is_empty() {
      return Err(Error::invalid_param("out_return_no must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::PROFIT_SHARING_RETURN,
        fields,
        RequestOptions::default().tls().sign_type(SignType::HmacSha256),
      )
      .await
  }

  /// `POST /pay/profitsharingreturnquery` — query a profit-sharing return.
  pub async fn profit_sharing_return_query(
    &self,
    request: &ProfitSharingReturnQueryRequest,
  ) -> Result<ProfitSharingReturnResponse> {
    if request.order_id.is_none() && request.out_order_no.is_none() {
      return Err(Error::invalid_param(
        "order_id and out_order_no must not both be empty",
      ));
    }
    if request.out_return_no.trim().is_empty() {
      return Err(Error::invalid_param("out_return_no must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::PROFIT_SHARING_RETURN_QUERY,
        fields,
        RequestOptions::default().sign_type(SignType::HmacSha256),
      )
      .await
  }

  // ------------------------------------------------------------------
  // Red packets (现金红包)
  // ------------------------------------------------------------------

  /// `POST /mmpaymkttransfers/sendredpack` — send a cash red packet
  /// (requires client certificate).
  pub async fn send_cash_red(&self, request: &RedPacketRequest) -> Result<SendRedPacketResponse> {
    self.red_packet_inner(request, endpoints::SEND_CASH_RED).await
  }

  /// `POST /mmpaymkttransfers/sendgroupredpack` — send a group red packet
  /// (requires client certificate).
  pub async fn send_group_cash_red(&self, request: &RedPacketRequest) -> Result<SendRedPacketResponse> {
    self
      .red_packet_inner(request, endpoints::SEND_GROUP_CASH_RED)
      .await
  }

  /// `POST /mmpaymkttransfers/sendminiprogramhb` — send a mini program red
  /// packet (requires client certificate).
  pub async fn send_applet_red(&self, request: &RedPacketRequest) -> Result<SendRedPacketResponse> {
    self.red_packet_inner(request, endpoints::SEND_APPLET_RED).await
  }

  async fn red_packet_inner(&self, request: &RedPacketRequest, path: &str) -> Result<SendRedPacketResponse> {
    if request.mch_billno.trim().is_empty() {
      return Err(Error::invalid_param("mch_billno must not be empty"));
    }
    if request.re_openid.trim().is_empty() {
      return Err(Error::invalid_param("re_openid must not be empty"));
    }
    if request.total_amount <= 0 {
      return Err(Error::invalid_param("total_amount must be positive"));
    }
    let mut fields = serde_json::to_value(request)?;
    if let Value::Object(map) = &mut fields {
      let wxappid = request
        .wxappid
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| self.config.app_id.clone());
      map.insert("wxappid".to_string(), json!(wxappid));
      map.insert("mch_id".to_string(), json!(self.config.mch_id));
    }
    self
      .call(
        path,
        fields,
        RequestOptions {
          tls: true,
          force_sign_type: Some(SignType::Md5),
          add_appid: false,
          add_mch_id: false,
          add_nonce_str: true,
          fraud_host: false,
          raw_response: false,
        },
      )
      .await
  }

  /// `POST /mmpaymkttransfers/gethbinfo` — query a red packet record
  /// (requires client certificate).
  pub async fn query_red_record(&self, request: &QueryRedRecordRequest) -> Result<QueryRedRecordResponse> {
    if request.mch_billno.trim().is_empty() {
      return Err(Error::invalid_param("mch_billno must not be empty"));
    }
    let mut fields = serde_json::to_value(request)?;
    if let Value::Object(map) = &mut fields {
      let appid = request
        .appid
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| self.config.app_id.clone());
      map.insert("appid".to_string(), json!(appid));
      map.insert("mch_id".to_string(), json!(self.config.mch_id));
      map
        .entry("bill_type".to_string())
        .or_insert_with(|| json!("MCHT"));
    }
    self
      .call(
        endpoints::GET_RED_RECORD,
        fields,
        RequestOptions {
          tls: true,
          force_sign_type: Some(SignType::Md5),
          add_appid: false,
          add_mch_id: false,
          add_nonce_str: true,
          fraud_host: false,
          raw_response: false,
        },
      )
      .await
  }

  // ------------------------------------------------------------------
  // Bills (对账单 / 资金账单)
  // ------------------------------------------------------------------

  /// `POST /pay/downloadbill` — download a trade bill.
  ///
  /// On success WeChat returns CSV text (not XML); on failure it returns an
  /// XML error document. This method returns the raw bytes (still GZIP when
  /// `tar_type = GZIP`).
  pub async fn download_trade_bill(&self, request: &DownloadBillRequest) -> Result<Vec<u8>> {
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    if request.bill_type.trim().is_empty() {
      return Err(Error::invalid_param("bill_type must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .download_bill_inner(endpoints::DOWNLOAD_BILL, fields, RequestOptions::default())
      .await
  }

  /// `POST /pay/downloadfundflow` — download a fund flow bill (requires client
  /// certificate, always signed with HMAC-SHA256).
  pub async fn download_fund_flow(&self, request: &DownloadFundFlowRequest) -> Result<Vec<u8>> {
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    if request.account_type.trim().is_empty() {
      return Err(Error::invalid_param("account_type must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .download_bill_inner(
        endpoints::DOWNLOAD_FUND_FLOW,
        fields,
        RequestOptions::default().tls().sign_type(SignType::HmacSha256),
      )
      .await
  }

  async fn download_bill_inner(&self, path: &str, fields: Value, options: RequestOptions) -> Result<Vec<u8>> {
    let prepared = self.prepare_request(path, &fields, options).await?;
    let request = HttpRequest::post(format!("{}{}", prepared.base_url, prepared.path))
      .header("content-type", "text/xml;charset=utf-8")
      .header("accept", "text/xml")
      .body(prepared.body.into_bytes());
    let client = if options.tls { &self.tls_http } else { &self.http };
    let response = client.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "WeChat v2 bill download returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    // On success WeChat returns CSV (possibly GZIP-compressed) bytes; on
    // failure it returns an XML error document.
    if response.body.starts_with(b"<xml") || response.body.starts_with(b"<?xml") {
      let text = response.text();
      let parsed = parse_xml(&text)?;
      check_business(&parsed)?;
      return Err(Error::UnexpectedResponse(format!(
        "WeChat v2 bill download returned XML instead of a bill: {}",
        truncate(&text, 256)
      )));
    }
    Ok(response.body)
  }

  /// `POST /billcommentsp/batchquerycomment` — fetch order comments
  /// (requires client certificate, HMAC-SHA256).
  ///
  /// The response is CSV text (not XML), returned as raw bytes.
  pub async fn batch_query_comment(&self, request: &BatchQueryCommentRequest) -> Result<Vec<u8>> {
    if request.begin_time.trim().is_empty() || request.end_time.trim().is_empty() {
      return Err(Error::invalid_param("begin_time and end_time must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    let prepared = self
      .prepare_request(
        endpoints::BATCH_QUERY_COMMENT,
        &fields,
        RequestOptions {
          tls: true,
          force_sign_type: Some(SignType::HmacSha256),
          add_appid: true,
          add_mch_id: true,
          add_nonce_str: true,
          fraud_host: false,
          raw_response: true,
        },
      )
      .await?;
    let request = HttpRequest::post(format!("{}{}", prepared.base_url, prepared.path))
      .header("content-type", "text/xml;charset=utf-8")
      .header("accept", "text/xml")
      .body(prepared.body.into_bytes());
    let response = self.tls_http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "WeChat batch query comment returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    if response.body.starts_with(b"<xml") || response.body.starts_with(b"<?xml") {
      let text = response.text();
      let parsed = parse_xml(&text)?;
      check_business(&parsed)?;
      return Err(Error::UnexpectedResponse(format!(
        "WeChat batch query comment returned XML instead of CSV: {}",
        truncate(&text, 256)
      )));
    }
    Ok(response.body)
  }

  // ------------------------------------------------------------------
  // Notify handling
  // ------------------------------------------------------------------

  /// Parse and verify a payment notification (XML body).
  pub fn parse_notify(&self, body: &[u8]) -> Result<WechatNotifyRequest> {
    let text =
      std::str::from_utf8(body).map_err(|_| Error::invalid_param("WeChat notify body is not UTF-8"))?;
    let map = parse_xml(text)?;
    if self.config.verify_response {
      let sign_type = match map.get("sign_type").filter(|s| !s.is_empty()) {
        Some(value) => SignType::parse(value)?,
        None => self.config.sign_type,
      };
      verify_params(&map, &self.config.api_key, sign_type)?;
    }
    Ok(serde_json::from_value(serde_json::to_value(&map)?)?)
  }

  /// Parse, verify and decrypt a refund notification (XML body with encrypted
  /// `req_info`).
  pub fn parse_refund_notify(&self, body: &[u8]) -> Result<RefundNotify> {
    let text = std::str::from_utf8(body)
      .map_err(|_| Error::invalid_param("WeChat refund notify body is not UTF-8"))?;
    let map = parse_xml(text)?;
    let request: RefundNotifyRequest = serde_json::from_value(serde_json::to_value(&map)?)?;
    if request.req_info.is_empty() {
      return Err(Error::invalid_param("WeChat refund notify missing req_info"));
    }
    let plain = decrypt_refund_notify_req_info(&request.req_info, &self.config.api_key)?;
    let plain_text = std::str::from_utf8(&plain)
      .map_err(|_| Error::crypto("decrypted WeChat refund notify is not UTF-8"))?;
    let inner = parse_xml(plain_text)?;
    Ok(serde_json::from_value(serde_json::to_value(&inner)?)?)
  }

  /// Build a notification acknowledgement XML response.
  pub fn notify_response(success: bool, message: &str) -> String {
    if success {
      NotifyResponse::success().to_xml()
    } else {
      NotifyResponse::fail(message).to_xml()
    }
  }
}

/// Convert a JSON object into the flat string map used for signing and XML.
///
/// Nested objects / arrays are serialized as JSON strings (matching WeChat's
/// `scene_info` and `receivers` conventions); numbers and booleans become
/// their decimal / literal text; `null` fields are skipped.
pub(super) fn value_to_fields(value: &Value) -> BTreeMap<String, String> {
  let mut map = BTreeMap::new();
  let Some(object) = value.as_object() else {
    return map;
  };
  for (key, value) in object {
    if key == "sign" {
      continue;
    }
    if key == "nonce_str" || key == "sign_type" {
      if let Some(s) = value.as_str()
        && !s.is_empty()
      {
        map.insert(key.clone(), s.to_string());
      }
      continue;
    }
    match value {
      Value::Null => {}
      Value::String(s) => {
        if !s.is_empty() {
          map.insert(key.clone(), s.clone());
        }
      }
      Value::Number(n) => {
        map.insert(key.clone(), n.to_string());
      }
      Value::Bool(b) => {
        map.insert(key.clone(), b.to_string());
      }
      Value::Array(_) | Value::Object(_) => {
        map.insert(key.clone(), value.to_string());
      }
    }
  }
  map
}

/// Map WeChat's `return_code` / `result_code` failures to [`ChannelError`].
fn check_business(map: &BTreeMap<String, String>) -> Result<()> {
  let return_code = map.get("return_code").map(String::as_str).unwrap_or_default();
  if !return_code.is_empty() && !return_code.eq_ignore_ascii_case("SUCCESS") {
    let msg = map.get("return_msg").cloned().unwrap_or_default();
    return Err(Error::Channel(ChannelError::new(return_code, msg)));
  }
  if let Some(result_code) = map.get("result_code")
    && !result_code.is_empty()
    && !result_code.eq_ignore_ascii_case("SUCCESS")
  {
    let err_code = map
      .get("err_code")
      .cloned()
      .filter(|s| !s.is_empty())
      .unwrap_or_else(|| result_code.clone());
    let msg = map
      .get("err_code_des")
      .or_else(|| map.get("error_msg"))
      .cloned()
      .unwrap_or_default();
    return Err(Error::Channel(ChannelError::new(err_code, msg)));
  }
  Ok(())
}

/// Extract indexed `out_refund_no_{n}` / `refund_status_{n}` fields into a list.
fn parse_refund_items(map: &BTreeMap<String, String>) -> Vec<RefundQueryItem> {
  let mut max_index: Option<usize> = None;
  for key in map.keys() {
    if let Some(rest) = key.strip_prefix("out_refund_no_")
      && let Ok(index) = rest.parse::<usize>()
    {
      max_index = Some(max_index.map_or(index, |current| current.max(index)));
    }
  }
  let count = map
    .get("refund_count")
    .and_then(|s| s.parse::<usize>().ok())
    .unwrap_or(0);
  let limit = max_index.map_or(count, |index| index + 1);
  (0..limit)
    .map(|index| {
      let get = |name: &str| map.get(&format!("{name}_{index}")).cloned().unwrap_or_default();
      RefundQueryItem {
        out_refund_no: get("out_refund_no"),
        refund_id: get("refund_id"),
        refund_channel: get("refund_channel"),
        refund_fee: get("refund_fee"),
        settlement_refund_fee: get("settlement_refund_fee"),
        refund_status: get("refund_status"),
        refund_account: get("refund_account"),
        refund_recv_accout: get("refund_recv_accout"),
        refund_success_time: get("refund_success_time"),
      }
    })
    .collect()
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
    "NOTPAY" | "USERPAYING" => TradeState::Pending,
    "CLOSED" | "REVOKED" | "PAYERROR" => TradeState::Closed,
    "REFUND" => TradeState::Refunded,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_state(status: &str) -> RefundState {
  match status {
    "SUCCESS" => RefundState::Success,
    "PROCESSING" => RefundState::Processing,
    "REFUNDCLOSE" | "CHANGE" => RefundState::Failed,
    other => RefundState::Unknown(other.to_string()),
  }
}

fn map_settle_state(state: &str) -> SettleState {
  match state {
    "FINISHED" => SettleState::Finished,
    "ACCEPTED" | "PROCESSING" => SettleState::Processing,
    "CLOSED" => SettleState::Failed,
    other => SettleState::Unknown(other.to_string()),
  }
}

fn map_transfer_state(state: &str) -> TransferState {
  match state {
    "SUCCESS" => TransferState::Success,
    "PROCESSING" => TransferState::Processing,
    "FAILED" => TransferState::Failed,
    other => TransferState::Unknown(other.to_string()),
  }
}

#[async_trait]
impl PaymentChannel for WechatV2Client {
  fn name(&self) -> &'static str {
    "wechat"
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
      .ok_or_else(|| Error::invalid_param("notify_url is required for wechat payments"))?;

    let trade_type = match &request.scene {
      PaymentScene::Native => "NATIVE",
      PaymentScene::Jsapi { .. } => "JSAPI",
      PaymentScene::App => "APP",
      PaymentScene::H5 => "MWEB",
      PaymentScene::Page => {
        return Err(Error::invalid_param(
          "wechat pay v2 does not support desktop page payment; use Native or H5",
        ));
      }
    };
    let mut fields = Map::new();
    fields.insert("out_trade_no".into(), json!(request.out_trade_no));
    fields.insert("body".into(), json!(request.subject));
    fields.insert("total_fee".into(), json!(request.amount.cents()));
    fields.insert("spbill_create_ip".into(), json!("127.0.0.1"));
    fields.insert("notify_url".into(), json!(notify_url));
    fields.insert("trade_type".into(), json!(trade_type));
    if let Some(attach) = &request.attach {
      fields.insert("attach".into(), json!(attach));
    }
    if let Some(extra) = &request.extra
      && let Value::Object(extra_map) = extra
    {
      for (key, value) in extra_map {
        fields.insert(key.clone(), value.clone());
      }
    }
    match &request.scene {
      PaymentScene::Jsapi { openid } => {
        fields.entry("openid").or_insert_with(|| json!(openid));
      }
      PaymentScene::H5 => {
        fields.entry("scene_info").or_insert_with(|| {
          let wap_url = request
            .return_url
            .clone()
            .unwrap_or_else(|| "https://example.com".into());
          json!({
            "h5_info": {
              "type": "Wap",
              "wap_url": wap_url,
              "wap_name": request.subject,
            }
          })
        });
      }
      PaymentScene::Native => {
        fields
          .entry("product_id")
          .or_insert_with(|| json!(request.out_trade_no));
      }
      _ => {}
    }

    let response: UnifiedOrderResponse = self
      .call(
        endpoints::UNIFIED_ORDER,
        Value::Object(fields),
        RequestOptions::default(),
      )
      .await?;
    let sign_type = match response.common.sign_type.as_str() {
      "" => self.config.sign_type,
      value => SignType::parse(value)?,
    };

    match &request.scene {
      PaymentScene::Native => {
        if response.code_url.is_empty() {
          return Err(Error::UnexpectedResponse(
            "wechat v2 unifiedorder response missing code_url".to_string(),
          ));
        }
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::QrCode {
            code_url: response.code_url.clone(),
          },
          raw: serde_json::to_value(&response).ok(),
        })
      }
      PaymentScene::Jsapi { .. } | PaymentScene::H5 => {
        if response.prepay_id.is_empty() {
          return Err(Error::UnexpectedResponse(
            "wechat v2 unifiedorder response missing prepay_id".to_string(),
          ));
        }
        let timestamp = Utc::now().timestamp().to_string();
        let nonce = random_nonce();
        let params = jsapi_pay_params(
          &self.config.app_id,
          &response.prepay_id,
          sign_type,
          &timestamp,
          &nonce,
          &self.config.api_key,
        )?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams {
            params: serde_json::to_value(params)?,
          },
          raw: serde_json::to_value(&response).ok(),
        })
      }
      PaymentScene::App => {
        if response.prepay_id.is_empty() {
          return Err(Error::UnexpectedResponse(
            "wechat v2 unifiedorder response missing prepay_id".to_string(),
          ));
        }
        let timestamp = Utc::now().timestamp().to_string();
        let nonce = random_nonce();
        let params = app_pay_params(
          &self.config.app_id,
          &self.config.mch_id,
          &response.prepay_id,
          sign_type,
          &timestamp,
          &nonce,
          &self.config.api_key,
        )?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams {
            params: serde_json::to_value(params)?,
          },
          raw: serde_json::to_value(&response).ok(),
        })
      }
      PaymentScene::Page => unreachable!("page scene rejected above"),
    }
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let response = self
      .order_query(&OrderQueryRequest {
        out_trade_no: request.out_trade_no.clone(),
        transaction_id: request.trade_no.clone(),
        ..OrderQueryRequest::default()
      })
      .await?;
    let total_amount = response.total_fee.parse::<i64>().ok().map(Amount::from_cents);
    let raw = serde_json::to_value(&response)?;
    Ok(PaymentQueryResponse {
      out_trade_no: response.out_trade_no.clone(),
      trade_no: Some(response.transaction_id.clone()).filter(|s| !s.is_empty()),
      state: map_trade_state(&response.trade_state),
      total_amount,
      payer: Some(response.openid.clone()).filter(|s| !s.is_empty()),
      paid_at: Some(response.time_end.clone()).filter(|s| !s.is_empty()),
      raw: Some(raw),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    self
      .close_order(&CloseOrderRequest {
        out_trade_no: request.out_trade_no.clone(),
        ..CloseOrderRequest::default()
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
    let total = request
      .total_amount
      .ok_or_else(|| Error::invalid_param("total_amount is required for wechat refunds"))?;
    let response = self
      .refund_order(&RefundOrderRequest {
        out_trade_no: Some(request.out_trade_no.clone()),
        transaction_id: None,
        out_refund_no: request.out_refund_no.clone(),
        total_fee: total.cents(),
        refund_fee: request.refund_amount.cents(),
        refund_desc: request.reason.clone(),
        refund_account: None,
        notify_url: request
          .notify_url
          .clone()
          .or_else(|| self.config.notify_url.clone()),
        sign_type: None,
        extra: extra_to_map(request.extra.as_ref()),
      })
      .await?;
    let refund_amount = response
      .refund_fee
      .parse::<i64>()
      .ok()
      .map_or(request.refund_amount, Amount::from_cents);
    Ok(RefundResponse {
      out_trade_no: if response.out_trade_no.is_empty() {
        request.out_trade_no.clone()
      } else {
        response.out_trade_no.clone()
      },
      out_refund_no: if response.out_refund_no.is_empty() {
        request.out_refund_no.clone()
      } else {
        response.out_refund_no.clone()
      },
      refund_id: Some(response.refund_id.clone()).filter(|s| !s.is_empty()),
      state: RefundState::Success,
      refund_amount,
      raw: serde_json::to_value(&response).ok(),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let response = self
      .refund_query(&WxQueryRefundRequest {
        out_trade_no: Some(request.out_trade_no.clone()),
        out_refund_no: Some(request.out_refund_no.clone()),
        ..WxQueryRefundRequest::default()
      })
      .await?;
    let item = response
      .find_refund(&request.out_refund_no)
      .or_else(|| response.first_refund());
    let state = item.map_or(RefundState::Processing, |item| {
      map_refund_state(&item.refund_status)
    });
    let refund_amount = item
      .and_then(|item| item.refund_fee.parse::<i64>().ok())
      .map(Amount::from_cents);
    let raw = serde_json::to_value(&response)?;
    Ok(RefundQueryResponse {
      out_trade_no: if response.out_trade_no.is_empty() {
        request.out_trade_no.clone()
      } else {
        response.out_trade_no.clone()
      },
      out_refund_no: item
        .map(|item| item.out_refund_no.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| request.out_refund_no.clone()),
      refund_id: item
        .map(|item| item.refund_id.clone())
        .filter(|s| !s.is_empty())
        .or_else(|| Some(response.transaction_id.clone()).filter(|s| !s.is_empty())),
      state,
      refund_amount,
      raw: Some(raw),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    let notify = self.parse_notify(&request.body)?;
    let total_amount = notify.total_fee.parse::<i64>().ok().map(Amount::from_cents);
    let state = if notify.common.return_code.eq_ignore_ascii_case("SUCCESS") {
      TradeState::Paid
    } else {
      TradeState::Unknown(notify.common.return_code.clone())
    };
    Ok(NotifyEvent {
      channel: "wechat".to_string(),
      event_type: notify.common.result_code.clone(),
      out_trade_no: notify.out_trade_no.clone(),
      trade_no: Some(notify.transaction_id.clone()).filter(|s| !s.is_empty()),
      state,
      total_amount,
      notify_id: None,
      raw: serde_json::to_value(&notify)?,
    })
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::wechat_xml(true, "OK")
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    NotifyAck::wechat_xml(false, reason)
  }
}

fn extra_to_map(extra: Option<&Value>) -> BTreeMap<String, Value> {
  match extra {
    Some(Value::Object(map)) => map.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
    _ => BTreeMap::new(),
  }
}

#[async_trait]
impl SettlementChannel for WechatV2Client {
  fn name(&self) -> &'static str {
    "wechat"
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
    let receivers = request
      .receivers
      .iter()
      .map(|receiver| ProfitSharingReceiver {
        receiver_type: receiver.account_type.clone(),
        account: receiver.account.clone(),
        amount: Some(receiver.amount.cents()),
        description: receiver.description.clone(),
        name: None,
        relation_type: None,
      })
      .collect();
    let resp = self
      .profit_sharing(&ProfitSharingRequest {
        transaction_id: request.trade_no.clone(),
        out_order_no: request.out_settle_no.clone(),
        receivers,
        extra: extra_to_map(request.extra.as_ref()),
      })
      .await?;
    Ok(SettleResponse {
      out_settle_no: if resp.out_order_no.is_empty() {
        request.out_settle_no.clone()
      } else {
        resp.out_order_no.clone()
      },
      settle_id: Some(resp.order_id.clone()).filter(|s| !s.is_empty()),
      state: SettleState::Processing,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_settle(&self, request: &QuerySettleRequest) -> Result<SettleQueryResponse> {
    let trade_no = request
      .trade_no
      .clone()
      .ok_or_else(|| Error::invalid_param("trade_no is required for wechat profit-sharing queries"))?;
    let resp = self
      .profit_sharing_query(&ProfitSharingQueryRequest {
        transaction_id: trade_no,
        out_order_no: request.out_settle_no.clone(),
        extra: BTreeMap::new(),
      })
      .await?;
    Ok(SettleQueryResponse {
      out_settle_no: if resp.out_order_no.is_empty() {
        request.out_settle_no.clone()
      } else {
        resp.out_order_no.clone()
      },
      settle_id: Some(resp.order_id.clone()).filter(|s| !s.is_empty()),
      state: map_settle_state(&resp.status),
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
    let (openid, name) = match &request.payee {
      TransferPayee::OpenId { openid, name } => (openid.clone(), name.clone()),
      _ => {
        return Err(Error::invalid_param(
          "wechat v2 transfers require a TransferPayee::OpenId payee",
        ));
      }
    };
    let check_name = if name.is_some() { "FORCE_CHECK" } else { "NO_CHECK" };
    let resp = self
      .transfer_to_balance(&WxTransferRequest {
        partner_trade_no: request.out_bill_no.clone(),
        openid,
        check_name: check_name.to_string(),
        re_user_name: name,
        amount: request.amount.cents(),
        desc: request.description.clone(),
        spbill_create_ip: "127.0.0.1".to_string(),
        device_info: None,
        extra: extra_to_map(request.extra.as_ref()),
      })
      .await?;
    Ok(TransferResponse {
      out_bill_no: if resp.partner_trade_no.is_empty() {
        request.out_bill_no.clone()
      } else {
        resp.partner_trade_no.clone()
      },
      bill_id: Some(resp.payment_no.clone()).filter(|s| !s.is_empty()),
      state: if resp.is_success() {
        TransferState::Success
      } else {
        TransferState::Failed
      },
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_transfer(&self, request: &QueryTransferRequest) -> Result<TransferQueryResponse> {
    if request.out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    let resp = self
      .get_transfer_info(&TransferInfoRequest {
        partner_trade_no: request.out_bill_no.clone(),
        extra: BTreeMap::new(),
      })
      .await?;
    let amount = resp.payment_amount.parse::<i64>().ok().map(Amount::from_cents);
    Ok(TransferQueryResponse {
      out_bill_no: if resp.partner_trade_no.is_empty() {
        request.out_bill_no.clone()
      } else {
        resp.partner_trade_no.clone()
      },
      bill_id: Some(resp.detail_id.clone()).filter(|s| !s.is_empty()),
      state: map_transfer_state(&resp.status),
      amount,
      raw: serde_json::to_value(&resp).ok(),
    })
  }
}

#[async_trait]
impl BillChannel for WechatV2Client {
  fn name(&self) -> &'static str {
    "wechat"
  }

  async fn apply_bill(&self, request: &BillRequest) -> Result<BillResponse> {
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let bill_date = request.bill_date.replace('-', "");
    let tar_type = request
      .extra
      .as_ref()
      .and_then(|extra| extra.get("tar_type"))
      .and_then(Value::as_str)
      .map(str::to_string);
    let bytes = match &request.bill_type {
      BillType::Trade => {
        let bill_type = request
          .extra
          .as_ref()
          .and_then(|extra| extra.get("bill_type"))
          .and_then(Value::as_str)
          .unwrap_or("ALL");
        self
          .download_trade_bill(&DownloadBillRequest {
            bill_date,
            bill_type: bill_type.to_string(),
            tar_type,
            extra: BTreeMap::new(),
          })
          .await?
      }
      BillType::FundFlow => {
        let account_type = request
          .account_type
          .clone()
          .unwrap_or_else(|| "Basic".to_string());
        self
          .download_fund_flow(&DownloadFundFlowRequest {
            bill_date,
            account_type,
            tar_type,
            extra: BTreeMap::new(),
          })
          .await?
      }
      BillType::ProfitShare | BillType::Other(_) => {
        return Err(Error::invalid_param(
          "wechat v2 bills support trade and fund_flow types; use v3 for profit-sharing bills",
        ));
      }
    };
    // WeChat v2 bill APIs return the file bytes directly; expose them through
    // a data URL so callers can use the same flow as URL-based channels.
    let download_url = format!(
      "data:application/octet-stream;base64,{}",
      base64::engine::general_purpose::STANDARD.encode(&bytes)
    );
    Ok(BillResponse {
      download_url,
      hash_type: None,
      hash_value: None,
      raw: None,
    })
  }

  async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    if let Some(encoded) = download_url.strip_prefix("data:application/octet-stream;base64,") {
      return base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|e| Error::invalid_param(format!("invalid bill data URL: {e}")));
    }
    let request = HttpRequest::get(download_url).header("accept", "*/*");
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "wechat bill download returned HTTP {}",
        response.status
      )));
    }
    Ok(response.body)
  }
}

/// Marker impl so `WxResponse` can be used directly in tests.
impl From<WxResponse> for ChannelError {
  fn from(value: WxResponse) -> Self {
    let code = if value.err_code.is_empty() {
      if value.return_code.is_empty() {
        "unknown".to_string()
      } else {
        value.return_code
      }
    } else {
      value.err_code
    };
    let message = if value.err_code_des.is_empty() {
      value.return_msg
    } else {
      value.err_code_des
    };
    ChannelError::new(code, message)
  }
}
