//! End-to-end tests for `rspay-wechat` against a local mock API v3 server.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::Response;
use axum::routing::any;
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier, aes256_gcm_encrypt};
use rspay_core::{
  Amount, CreatePaymentRequest, Error, NotifyRequest, PaymentChannel, PaymentPayload, PaymentScene,
  QueryPaymentRequest, RefundRequest, RefundState, TradeState,
};
use rspay_wechat::sign::{NotifyResource, decrypt_notify_resource};
use rspay_wechat::{WechatClient, WechatConfig};

const MERCHANT_PRIVATE: &str = include_str!("fixtures/merchant_private.pem");
const MERCHANT_PUBLIC: &str = include_str!("fixtures/merchant_public.pem");
const PLATFORM_PRIVATE: &str = include_str!("fixtures/platform_private.pem");
const PLATFORM_PUBLIC: &str = include_str!("fixtures/platform_public.pem");
const API_V3_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";
const MCH_ID: &str = "1900000001";
const APP_ID: &str = "wx1234567890abcdef";
const SERIAL_NO: &str = "MERCHANT_SERIAL_001";
const PLATFORM_SERIAL: &str = "PLATFORM_SERIAL_001";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  body: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  merchant_verifier: RsaVerifier,
  platform_signer: RsaSigner,
  response_status: u16,
  response_body: Arc<Mutex<String>>,
  sign_responses: bool,
}

async fn mock_api(
  State(state): State<MockState>,
  method: Method,
  uri: Uri,
  headers: HeaderMap,
  body: Bytes,
) -> Response {
  let body_text = String::from_utf8_lossy(&body).into_owned();
  let path = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  let authorization = headers
    .get("authorization")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default()
    .to_string();

  // Verify the WECHATPAY2-SHA256-RSA2048 request signature.
  verify_authorization(
    &state.merchant_verifier,
    method.as_str(),
    &path,
    &body_text,
    &authorization,
  );

  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path,
    body: body_text.clone(),
  });

  let response_body = state.response_body.lock().unwrap().clone();
  let mut builder = Response::builder()
    .status(StatusCode::from_u16(state.response_status).unwrap())
    .header("content-type", "application/json");
  if state.sign_responses {
    let timestamp = "1700000000";
    let nonce = "mocknonce";
    let message = format!("{timestamp}\n{nonce}\n{response_body}\n");
    let signature = state
      .platform_signer
      .sign(HashAlgorithm::Sha256, message.as_bytes())
      .unwrap();
    builder = builder
      .header("Wechatpay-Timestamp", timestamp)
      .header("Wechatpay-Nonce", nonce)
      .header("Wechatpay-Signature", signature)
      .header("Wechatpay-Serial", PLATFORM_SERIAL)
      .header("Wechatpay-Signature-Type", "WECHATPAY2-SHA256-RSA2048");
  }
  builder.body(axum::body::Body::from(response_body)).unwrap()
}

/// Parse the Authorization header and verify its signature.
fn verify_authorization(verifier: &RsaVerifier, method: &str, path: &str, body: &str, header: &str) {
  let rest = header
    .strip_prefix("WECHATPAY2-SHA256-RSA2048 ")
    .unwrap_or_else(|| panic!("unexpected authorization scheme: {header}"));
  let mut fields = HashMap::new();
  for pair in rest.split(',') {
    let (key, value) = pair.split_once('=').unwrap();
    fields.insert(key.to_string(), value.trim_matches('"').to_string());
  }
  assert_eq!(fields.get("mchid").map(String::as_str), Some(MCH_ID));
  assert_eq!(fields.get("serial_no").map(String::as_str), Some(SERIAL_NO));
  let timestamp = fields.get("timestamp").unwrap();
  let nonce = fields.get("nonce_str").unwrap();
  let signature = fields.get("signature").unwrap();
  let message = format!("{method}\n{path}\n{timestamp}\n{nonce}\n{body}\n");
  verifier
    .verify(HashAlgorithm::Sha256, message.as_bytes(), signature)
    .expect("merchant request signature must verify");
}

async fn spawn_mock(state: MockState) -> String {
  let app = Router::new().fallback(any(mock_api)).with_state(state);
  let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
  let addr = listener.local_addr().unwrap();
  tokio::spawn(async move {
    axum::serve(listener, app).await.unwrap();
  });
  format!("http://{addr}")
}

fn mock_state(response_body: &str) -> (MockState, Captured, Arc<Mutex<String>>) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let body = Arc::new(Mutex::new(response_body.to_string()));
  let state = MockState {
    captured: captured.clone(),
    merchant_verifier: RsaVerifier::from_pem(MERCHANT_PUBLIC).unwrap(),
    platform_signer: RsaSigner::from_pem(PLATFORM_PRIVATE).unwrap(),
    response_status: 200,
    response_body: body.clone(),
    sign_responses: true,
  };
  (state, captured, body)
}

fn client_for(base_url: &str) -> WechatClient {
  let config = WechatConfig::new(MCH_ID, APP_ID, SERIAL_NO, API_V3_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .base_url(base_url)
    .notify_url("https://merchant.example.com/wechat/notify")
    .with_platform_key(PLATFORM_SERIAL, PLATFORM_PUBLIC)
    .unwrap();
  WechatClient::new(config).unwrap()
}

#[tokio::test]
async fn native_payment_success() {
  let (state, captured, _body) = mock_state(r#"{"code_url":"weixin://wxpay/bizpayurl?pr=abc123"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = CreatePaymentRequest::new("ORDER_1", Amount::from_cents(1), "测试商品", PaymentScene::Native);
  let resp = client.create_payment(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_1");
  match resp.payload {
    PaymentPayload::QrCode { code_url } => assert_eq!(code_url, "weixin://wxpay/bizpayurl?pr=abc123"),
    other => panic!("unexpected payload: {other:?}"),
  }

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/pay/transactions/native");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["mchid"], MCH_ID);
  assert_eq!(sent["appid"], APP_ID);
  assert_eq!(sent["out_trade_no"], "ORDER_1");
  assert_eq!(sent["description"], "测试商品");
  assert_eq!(sent["amount"]["total"], 1);
  assert_eq!(sent["amount"]["currency"], "CNY");
  assert_eq!(sent["notify_url"], "https://merchant.example.com/wechat/notify");
}

#[tokio::test]
async fn jsapi_payment_returns_signed_sdk_params() {
  let (state, captured, _body) = mock_state(r#"{"prepay_id":"wx201410272009395522657a690389285100"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = CreatePaymentRequest::new(
    "ORDER_2",
    Amount::from_cents(250),
    "JSAPI 商品",
    PaymentScene::Jsapi {
      openid: "oUpF8uMuAJO_M2pxb1Q9zNjWeS6o".into(),
    },
  );
  let resp = client.create_payment(&request).await.unwrap();
  let params = match resp.payload {
    PaymentPayload::SdkParams { params } => params,
    other => panic!("unexpected payload: {other:?}"),
  };
  assert_eq!(params["appId"], APP_ID);
  assert_eq!(
    params["package"],
    "prepay_id=wx201410272009395522657a690389285100"
  );
  assert_eq!(params["signType"], "RSA");
  assert!(params["paySign"].as_str().unwrap().len() > 100);

  // Verify paySign with the merchant public key.
  let message = format!(
    "{}\n{}\n{}\n{}\n",
    params["appId"].as_str().unwrap(),
    params["timeStamp"].as_str().unwrap(),
    params["nonceStr"].as_str().unwrap(),
    params["package"].as_str().unwrap()
  );
  RsaVerifier::from_pem(MERCHANT_PUBLIC)
    .unwrap()
    .verify(
      HashAlgorithm::Sha256,
      message.as_bytes(),
      params["paySign"].as_str().unwrap(),
    )
    .unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/v3/pay/transactions/jsapi");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["payer"]["openid"], "oUpF8uMuAJO_M2pxb1Q9zNjWeS6o");
  assert_eq!(sent["amount"]["total"], 250);
}

#[tokio::test]
async fn query_close_and_refund() {
  let (state, captured, body) = mock_state(
    r#"{"out_trade_no":"ORDER_3","transaction_id":"4200000001","trade_state":"SUCCESS","amount":{"total":100},"payer":{"openid":"o1"},"success_time":"2024-01-01T12:00:00+08:00"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_3"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.trade_no.as_deref(), Some("4200000001"));
  assert_eq!(query.total_amount, Some(Amount::from_cents(100)));
  assert_eq!(query.payer.as_deref(), Some("o1"));

  // Close
  *body.lock().unwrap() = String::new();
  client
    .close_payment(&rspay_core::ClosePaymentRequest {
      out_trade_no: "ORDER_3".into(),
    })
    .await
    .unwrap();

  // Refund
  *body.lock().unwrap() = r#"{"refund_id":"5000000001","out_refund_no":"REFUND_1","out_trade_no":"ORDER_3","status":"PROCESSING","amount":{"refund":50,"total":100}}"#.to_string();
  let mut refund_req = RefundRequest::new("ORDER_3", "REFUND_1", Amount::from_cents(50));
  refund_req.total_amount = Some(Amount::from_cents(100));
  let refund = client.refund(&refund_req).await.unwrap();
  assert_eq!(refund.state, RefundState::Processing);
  assert_eq!(refund.refund_amount, Amount::from_cents(50));
  assert_eq!(refund.refund_id.as_deref(), Some("5000000001"));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "GET");
  assert_eq!(
    captured[0].path,
    "/v3/pay/transactions/out-trade-no/ORDER_3?mchid=1900000001"
  );
  assert_eq!(captured[1].method, "POST");
  assert_eq!(
    captured[1].path,
    "/v3/pay/transactions/out-trade-no/ORDER_3/close"
  );
  assert_eq!(captured[2].path, "/v3/refund/domestic/refunds");
  let sent: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(sent["amount"]["refund"], 50);
  assert_eq!(sent["amount"]["total"], 100);
}

#[tokio::test]
async fn api_error_maps_to_channel_error() {
  let (mut state, _captured, body) = mock_state("");
  *body.lock().unwrap() = r#"{"code":"PARAM_ERROR","message":"参数错误"}"#.to_string();
  state.response_status = 400;
  state.sign_responses = false;
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let err = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_4"))
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "PARAM_ERROR");
  assert_eq!(channel.message, "参数错误");
}

#[tokio::test]
async fn response_with_bad_signature_is_rejected() {
  let (mut state, _captured, _body) = mock_state(r#"{"code_url":"weixin://wxpay/bizpayurl?pr=bad"}"#);
  // Sign with the merchant key instead of the platform key.
  state.platform_signer = RsaSigner::from_pem(MERCHANT_PRIVATE).unwrap();
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = CreatePaymentRequest::new("ORDER_5", Amount::from_cents(1), "x", PaymentScene::Native);
  let err = client.create_payment(&request).await.unwrap_err();
  assert!(matches!(err, Error::Signature(_)), "got {err:?}");
}

#[tokio::test]
async fn missing_platform_key_is_reported() {
  let (state, _captured, _body) = mock_state(r#"{"code_url":"weixin://x"}"#);
  let base = spawn_mock(state).await;
  // Same as client_for but without registering the platform key.
  let config = WechatConfig::new(MCH_ID, APP_ID, SERIAL_NO, API_V3_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .base_url(&base)
    .notify_url("https://merchant.example.com/wechat/notify");
  let client = WechatClient::new(config).unwrap();
  let err = client
    .create_payment(&CreatePaymentRequest::new(
      "ORDER_6",
      Amount::from_cents(1),
      "x",
      PaymentScene::Native,
    ))
    .await
    .unwrap_err();
  assert!(matches!(err, Error::Signature(_)), "got {err:?}");
}

#[tokio::test]
async fn notify_verification_and_decryption() {
  let config = WechatConfig::new(MCH_ID, APP_ID, SERIAL_NO, API_V3_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .with_platform_key(PLATFORM_SERIAL, PLATFORM_PUBLIC)
    .unwrap();
  let client = WechatClient::new(config).unwrap();

  let plaintext = r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","out_trade_no":"ORDER_7","transaction_id":"4200000007","trade_type":"NATIVE","trade_state":"SUCCESS","trade_state_desc":"支付成功","success_time":"2024-01-01T12:00:00+08:00","payer":{"openid":"o1"},"amount":{"total":99,"payer_total":99,"currency":"CNY"}}"#;
  let nonce = "0123456789ab";
  let aad = "transaction";
  let ciphertext = aes256_gcm_encrypt(
    API_V3_KEY.as_bytes(),
    nonce.as_bytes(),
    aad.as_bytes(),
    plaintext.as_bytes(),
  )
  .unwrap();
  let resource = NotifyResource {
    algorithm: "AEAD_AES_256_GCM".into(),
    original_type: Some("transaction".into()),
    ciphertext: base64_encode(&ciphertext),
    associated_data: aad.into(),
    nonce: nonce.into(),
  };
  assert_eq!(
    decrypt_notify_resource(API_V3_KEY.as_bytes(), &resource).unwrap(),
    plaintext.as_bytes()
  );

  let body = serde_json::json!({
    "id": "EV-2024010100000001",
    "create_time": "2024-01-01T12:00:01+08:00",
    "resource_type": "encrypt-resource",
    "event_type": "TRANSACTION.SUCCESS",
    "summary": "支付成功",
    "resource": resource,
  })
  .to_string();

  let timestamp = "1700000000";
  let notify_nonce = "notifynonce";
  let message = format!("{timestamp}\n{notify_nonce}\n{body}\n");
  let signature = RsaSigner::from_pem(PLATFORM_PRIVATE)
    .unwrap()
    .sign(HashAlgorithm::Sha256, message.as_bytes())
    .unwrap();

  let mut headers = HashMap::new();
  headers.insert("Wechatpay-Timestamp".to_string(), timestamp.to_string());
  headers.insert("Wechatpay-Nonce".to_string(), notify_nonce.to_string());
  headers.insert("Wechatpay-Signature".to_string(), signature.clone());
  headers.insert("Wechatpay-Serial".to_string(), PLATFORM_SERIAL.to_string());
  headers.insert(
    "Wechatpay-Signature-Type".to_string(),
    "WECHATPAY2-SHA256-RSA2048".to_string(),
  );

  let request = NotifyRequest::new(headers.clone(), body.clone().into_bytes());
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.channel, "wechat");
  assert_eq!(event.event_type, "TRANSACTION.SUCCESS");
  assert_eq!(event.out_trade_no, "ORDER_7");
  assert_eq!(event.trade_no.as_deref(), Some("4200000007"));
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(99)));
  assert_eq!(event.notify_id.as_deref(), Some("EV-2024010100000001"));

  // Tampered body must fail signature verification.
  let tampered = body.replace("TRANSACTION.SUCCESS", "TRANSACTION.FAIL");
  let request = NotifyRequest::new(headers, tampered.into_bytes());
  assert!(matches!(client.verify_notify(&request), Err(Error::Signature(_))));
}

fn base64_encode(data: &[u8]) -> String {
  const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  let mut out = String::new();
  for chunk in data.chunks(3) {
    let b0 = u32::from(chunk[0]);
    let b1 = u32::from(*chunk.get(1).unwrap_or(&0));
    let b2 = u32::from(*chunk.get(2).unwrap_or(&0));
    let n = (b0 << 16) | (b1 << 8) | b2;
    out.push(TABLE[((n >> 18) & 63) as usize] as char);
    out.push(TABLE[((n >> 12) & 63) as usize] as char);
    out.push(if chunk.len() > 1 {
      TABLE[((n >> 6) & 63) as usize] as char
    } else {
      '='
    });
    out.push(if chunk.len() > 2 {
      TABLE[(n & 63) as usize] as char
    } else {
      '='
    });
  }
  out
}
