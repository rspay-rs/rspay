//! End-to-end tests for `rspay-jdpay` against a local mock XML gateway.
//!
//! The mock gateway decrypts the request envelope with 3DES, verifies the
//! merchant RSA signature over the inner XML, captures the request path and
//! fields, and returns a platform-signed encrypted response envelope.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::crypto::{RsaSigner, RsaVerifier};
use rspay_core::{
  Amount, CreatePaymentRequest, NotifyRequest, PaymentChannel, PaymentPayload, PaymentScene,
  QueryPaymentRequest, RefundRequest, RefundState, TradeState,
};
use rspay_jdpay::crypto::decode_des_key;
use rspay_jdpay::models::JdpayResult;
use rspay_jdpay::sign;
use rspay_jdpay::xml::{self, XmlNode};
use rspay_jdpay::{JdpayClient, JdpayConfig};

const MERCHANT_PRIVATE: &str = include_str!("fixtures/merchant_private.pem");
const MERCHANT_PUBLIC: &str = include_str!("fixtures/merchant_public.pem");
const PLATFORM_PRIVATE: &str = include_str!("fixtures/platform_private.pem");
const PLATFORM_PUBLIC: &str = include_str!("fixtures/platform_public.pem");
const MERCHANT: &str = "22294531";
const DES_KEY: &str = "ta4E/aspLA3lgFGKmNDNRYU92RkZ4w2t";
const APP_ID: &str = "jd_app_001";
const MD5_KEY: &str = "pvmkZFhudHnwblIxgWsnvFqDHRrVDmfU";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  path: String,
  fields: BTreeMap<String, String>,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  /// Inner response XML (without signature) or a raw envelope when `raw` is set.
  response: Arc<Mutex<String>>,
  /// Raw outer envelope returned verbatim (for error / tamper tests).
  raw_envelope: Arc<Mutex<Option<String>>>,
  platform_signer: RsaSigner,
  merchant_verifier: RsaVerifier,
  des_key: [u8; 24],
}

async fn mock_gateway(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let uri = req.uri().clone();
  let body = req.bytes().await.unwrap();
  let text = String::from_utf8_lossy(&body).into_owned();
  let outer = xml::parse(&text).expect("request envelope must be XML");
  let encrypt = outer
    .child_text("encrypt")
    .expect("envelope must contain encrypt");
  let plain = rspay_jdpay::crypto::decrypt_envelope(&state.des_key, encrypt).unwrap();
  let inner_xml = String::from_utf8(plain).unwrap();
  let node =
    sign::verify_xml(&state.merchant_verifier, &inner_xml).expect("merchant request signature must verify");
  let fields = xml::fields_from_node(&node);
  assert_eq!(fields.get("merchant").map(String::as_str), Some(MERCHANT));
  state.captured.lock().unwrap().push(CapturedRequest {
    path: uri.path().to_string(),
    fields,
  });

  let body = if let Some(raw) = state.raw_envelope.lock().unwrap().clone() {
    raw
  } else {
    let inner = state.response.lock().unwrap().clone();
    let signature = rspay_jdpay::crypto::sign(&state.platform_signer, inner.as_bytes()).unwrap();
    let signed = sign::insert_sign(&inner, &signature).unwrap();
    let encrypt = rspay_jdpay::crypto::encrypt_envelope(&state.des_key, signed.as_bytes()).unwrap();
    format!(
      "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><version>V2.0</version><merchant>{MERCHANT}</merchant><result><code>000000</code><desc>成功</desc></result><encrypt>{encrypt}</encrypt></jdpay>"
    )
  };
  Response::builder()
    .status(StatusCode::OK)
    .header_str("content-type", "application/xml;charset=utf-8")
    .body(desirable::Body::from(body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_gateway);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn mock_state(response: &str) -> (MockState, Captured, Arc<Mutex<String>>) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let response = Arc::new(Mutex::new(response.to_string()));
  let state = MockState {
    captured: captured.clone(),
    response: response.clone(),
    raw_envelope: Arc::new(Mutex::new(None)),
    platform_signer: RsaSigner::from_pem(PLATFORM_PRIVATE).unwrap(),
    merchant_verifier: RsaVerifier::from_pem(MERCHANT_PUBLIC).unwrap(),
    des_key: decode_des_key(DES_KEY).unwrap(),
  };
  (state, captured, response)
}

fn client_for(base_url: &str) -> JdpayClient {
  let config = JdpayConfig::new(MERCHANT, DES_KEY, MERCHANT_PRIVATE, PLATFORM_PUBLIC)
    .unwrap()
    .base_url(base_url)
    .app_id(APP_ID)
    .md5_key(MD5_KEY)
    .notify_url("https://merchant.example.com/jdpay/notify");
  JdpayClient::new(config).unwrap()
}

fn success_inner(body: &str) -> String {
  format!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><version>V2.0</version><merchant>{MERCHANT}</merchant><result><code>000000</code><desc>成功</desc></result>{body}</jdpay>"
  )
}

#[tokio::test]
async fn unified_order_native_returns_qr_code() {
  let (state, captured, _) = mock_state(&success_inner(
    "<tradeNum>ORDER_1</tradeNum><orderId>JD_ORDER_1</orderId><amount>100</amount><expireTime>300</expireTime><qrCode>https://h5pay.jd.com/code?c=abc</qrCode>",
  ));
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_cents(100),
    "京东测试",
    PaymentScene::Native,
  )
  .with_notify_url("https://merchant.example.com/jdpay/notify");
  let resp = client.create_payment(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_1");
  match resp.payload {
    PaymentPayload::QrCode { code_url } => {
      assert_eq!(code_url, "https://h5pay.jd.com/code?c=abc");
    }
    other => panic!("unexpected payload: {other:?}"),
  }
  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/service/uniorder");
  let sent = &captured[0].fields;
  assert_eq!(sent.get("tradeNum").map(String::as_str), Some("ORDER_1"));
  assert_eq!(sent.get("tradeName").map(String::as_str), Some("京东测试"));
  assert_eq!(sent.get("amount").map(String::as_str), Some("100"));
  assert_eq!(sent.get("tradeType").map(String::as_str), Some("QR"));
  assert_eq!(sent.get("currency").map(String::as_str), Some("CNY"));
  assert_eq!(sent.get("version").map(String::as_str), Some("V2.0"));
}

#[tokio::test]
async fn unified_order_app_returns_sdk_params_with_sign_data() {
  let (state, captured, _) = mock_state(&success_inner(
    "<tradeNum>ORDER_2</tradeNum><orderId>JD_ORDER_2</orderId><amount>250</amount>",
  ));
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let request = CreatePaymentRequest::new("ORDER_2", Amount::from_cents(250), "App 商品", PaymentScene::App);
  let resp = client.create_payment(&request).await.unwrap();
  match resp.payload {
    PaymentPayload::SdkParams { params } => {
      assert_eq!(params["orderId"], "JD_ORDER_2");
      assert_eq!(params["merchant"], MERCHANT);
      assert_eq!(params["appId"], APP_ID);
      assert_eq!(params["signData"], "b87c2c267784cf23a2a002df4088ce80");
    }
    other => panic!("unexpected payload: {other:?}"),
  }
  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].fields.get("tradeType").map(String::as_str),
    Some("GEN")
  );
}

#[tokio::test]
async fn save_order_pc_and_h5_build_signed_encrypted_forms() {
  let (state, _captured, _) = mock_state(&success_inner(""));
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let request = CreatePaymentRequest::new("ORDER_3", Amount::from_cents(100), "PC 商品", PaymentScene::Page)
    .with_return_url("https://merchant.example.com/return")
    .with_notify_url("https://merchant.example.com/notify");

  let resp = client.create_payment(&request).await.unwrap();
  let (url, fields) = match resp.payload {
    PaymentPayload::FormPost { url, fields } => (url, fields),
    other => panic!("unexpected payload: {other:?}"),
  };
  assert_eq!(url, rspay_jdpay::PC_SAVE_ORDER_URL);
  assert_eq!(fields.get("version").map(String::as_str), Some("V2.0"));
  assert_eq!(fields.get("merchant").map(String::as_str), Some(MERCHANT));
  assert!(fields.contains_key("sign"));
  // Encrypted fields must be hex (not plaintext).
  let trade_num_hex = fields.get("tradeNum").expect("tradeNum field");
  assert_eq!(trade_num_hex.len() % 16, 0);
  assert!(trade_num_hex.chars().all(|c| c.is_ascii_hexdigit()));
  assert_ne!(Some(trade_num_hex.as_str()), Some("ORDER_3"));

  // Decrypt the form and verify the merchant signature.
  let key = decode_des_key(DES_KEY).unwrap();
  let mut decrypted = BTreeMap::new();
  for (name, value) in &fields {
    if name == "version" || name == "merchant" || name == "sign" {
      decrypted.insert(name.clone(), value.clone());
    } else {
      let plain = rspay_jdpay::crypto::decrypt_3des_hex(&key, value).unwrap();
      decrypted.insert(name.clone(), String::from_utf8(plain).unwrap());
    }
  }
  assert_eq!(decrypted.get("tradeNum").map(String::as_str), Some("ORDER_3"));
  assert_eq!(decrypted.get("amount").map(String::as_str), Some("100"));
  assert_eq!(decrypted.get("tradeName").map(String::as_str), Some("PC 商品"));
  assert_eq!(
    decrypted.get("callbackUrl").map(String::as_str),
    Some("https://merchant.example.com/return")
  );
  let verifier = RsaVerifier::from_pem(MERCHANT_PUBLIC).unwrap();
  sign::verify_form(&verifier, &decrypted).unwrap();

  // H5 uses the H5 cashier URL.
  let h5_request = CreatePaymentRequest::new("ORDER_4", Amount::from_cents(100), "H5 商品", PaymentScene::H5);
  let resp = client.create_payment(&h5_request).await.unwrap();
  match resp.payload {
    PaymentPayload::FormPost { url, .. } => assert_eq!(url, rspay_jdpay::H5_SAVE_ORDER_URL),
    other => panic!("unexpected payload: {other:?}"),
  }
}

#[tokio::test]
async fn fkm_pay_and_query_map_to_unified_types() {
  let (state, captured, response) = mock_state(&success_inner(
    "<tradeNum>ORDER_5</tradeNum><orderId>JD_ORDER_5</orderId><amount>100</amount><currency>CNY</currency><tradeTime>20240101120000</tradeTime><status>2</status>",
  ));
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mut fields = BTreeMap::new();
  fields.insert("tradeNum".to_string(), "ORDER_5".to_string());
  fields.insert("tradeName".to_string(), "付款码".to_string());
  fields.insert("amount".to_string(), "100".to_string());
  fields.insert("device".to_string(), "DEV_1".to_string());
  fields.insert("token".to_string(), "285678901234567890".to_string());
  let resp = client.fkm_pay(fields).await.unwrap();
  assert_eq!(resp.order_id, "JD_ORDER_5");
  assert_eq!(resp.status, "2");
  assert_eq!(captured.lock().unwrap()[0].path, "/service/fkmPay");

  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_5"))
    .await
    .unwrap();
  assert_eq!(query.out_trade_no, "ORDER_5");
  assert_eq!(query.trade_no.as_deref(), Some("JD_ORDER_5"));
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.total_amount, Some(Amount::from_cents(100)));
  assert_eq!(
    captured.lock().unwrap()[1]
      .fields
      .get("tradeNum")
      .map(String::as_str),
    Some("ORDER_5")
  );
  assert_eq!(
    captured.lock().unwrap()[1]
      .fields
      .get("tradeType")
      .map(String::as_str),
    Some("0")
  );

  // Pending / closed / unknown status mapping.
  *response.lock().unwrap() =
    success_inner("<tradeNum>ORDER_6</tradeNum><orderId>JD_ORDER_6</orderId><status>1</status>");
  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_6"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Pending);
}

#[tokio::test]
async fn refund_and_query_refund() {
  let (state, captured, response) = mock_state(&success_inner(
    "<tradeNum>REFUND_1</tradeNum><oTradeNum>ORDER_7</oTradeNum><amount>50</amount><status>1</status>",
  ));
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let refund = client
    .refund(&RefundRequest::new("ORDER_7", "REFUND_1", Amount::from_cents(50)))
    .await
    .unwrap();
  assert_eq!(refund.out_refund_no, "REFUND_1");
  assert_eq!(refund.state, RefundState::Success);
  assert_eq!(refund.refund_amount, Amount::from_cents(50));
  assert_eq!(captured.lock().unwrap()[0].path, "/service/refund");
  assert_eq!(
    captured.lock().unwrap()[0]
      .fields
      .get("oTradeNum")
      .map(String::as_str),
    Some("ORDER_7")
  );

  *response.lock().unwrap() = success_inner(
    "<refList><refund><tradeType>1</tradeType><tradeNum>REFUND_1</tradeNum><oTradeNum>ORDER_7</oTradeNum><amount>50</amount><currency>CNY</currency><tradeTime>20240101120000</tradeTime><status>1</status></refund></refList>",
  );
  let query = client
    .query_refund(&rspay_core::QueryRefundRequest {
      out_trade_no: "ORDER_7".into(),
      out_refund_no: "REFUND_1".into(),
    })
    .await
    .unwrap();
  assert_eq!(query.state, RefundState::Success);
  assert_eq!(query.refund_amount, Some(Amount::from_cents(50)));
  assert_eq!(captured.lock().unwrap()[1].path, "/service/queryRefund");
  assert_eq!(
    captured.lock().unwrap()[1]
      .fields
      .get("tradeType")
      .map(String::as_str),
    Some("1")
  );
  assert_eq!(
    captured.lock().unwrap()[1]
      .fields
      .get("oTradeNum")
      .map(String::as_str),
    Some("ORDER_7")
  );
}

#[tokio::test]
async fn close_payment_revokes_unpaid_order() {
  let (state, captured, response) = mock_state(&success_inner(
    "<tradeNum>ORDER_8</tradeNum><orderId>JD_ORDER_8</orderId><amount>100</amount><status>0</status>",
  ));
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  client
    .close_payment(&rspay_core::ClosePaymentRequest {
      out_trade_no: "ORDER_8".into(),
    })
    .await
    .unwrap();
  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].path, "/service/query");
    assert_eq!(captured[1].path, "/service/revoke");
    assert_eq!(
      captured[1].fields.get("oTradeNum").map(String::as_str),
      Some("ORDER_8")
    );
    assert_eq!(captured[1].fields.get("amount").map(String::as_str), Some("100"));
  }

  // A paid order cannot be closed through revoke.
  *response.lock().unwrap() = success_inner(
    "<tradeNum>ORDER_9</tradeNum><orderId>JD_ORDER_9</orderId><amount>100</amount><status>2</status>",
  );
  let err = client
    .close_payment(&rspay_core::ClosePaymentRequest {
      out_trade_no: "ORDER_9".into(),
    })
    .await
    .unwrap_err();
  assert!(matches!(err, rspay_core::Error::InvalidParam(_)), "got {err:?}");
}

#[tokio::test]
async fn business_error_is_mapped_to_channel_error() {
  let (state, _captured, _) = mock_state("");
  {
    let mut guard = state.raw_envelope.lock().unwrap();
    *guard = Some(
      "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><version>V2.0</version><merchant>22294531</merchant><result><code>100001</code><desc>商户不存在</desc></result></jdpay>".to_string(),
    );
  }
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let err = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_X"))
    .await
    .unwrap_err();
  match err {
    rspay_core::Error::Channel(channel) => {
      assert_eq!(channel.code, "100001");
      assert_eq!(channel.message, "商户不存在");
    }
    other => panic!("expected channel error, got {other:?}"),
  }
}

#[tokio::test]
async fn tampered_response_fails_verification() {
  let key = decode_des_key(DES_KEY).unwrap();
  let inner = success_inner("<tradeNum>ORDER_10</tradeNum><orderId>JD_ORDER_10</orderId><status>2</status>");
  let signer = RsaSigner::from_pem(PLATFORM_PRIVATE).unwrap();
  let wrong_sig = rspay_jdpay::crypto::sign(&signer, b"other content").unwrap();
  let signed = sign::insert_sign(&inner, &wrong_sig).unwrap();
  let encrypt = rspay_jdpay::crypto::encrypt_envelope(&key, signed.as_bytes()).unwrap();
  let raw = format!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><version>V2.0</version><merchant>{MERCHANT}</merchant><result><code>000000</code><desc>成功</desc></result><encrypt>{encrypt}</encrypt></jdpay>"
  );
  let (state, _captured, _) = mock_state("");
  {
    let mut guard = state.raw_envelope.lock().unwrap();
    *guard = Some(raw);
  }
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let err = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_10"))
    .await
    .unwrap_err();
  assert!(matches!(err, rspay_core::Error::Signature(_)), "got {err:?}");
}

#[tokio::test]
async fn notify_verification_and_ack() {
  let (state, _captured, _) = mock_state(&success_inner(""));
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let key = decode_des_key(DES_KEY).unwrap();
  let signer = RsaSigner::from_pem(PLATFORM_PRIVATE).unwrap();
  let inner = success_inner(
    "<tradeNum>ORDER_NOTIFY</tradeNum><orderId>JD_NOTIFY_1</orderId><tradeType>0</tradeType><amount>199</amount><currency>CNY</currency><tradeTime>20240101120000</tradeTime><status>2</status><payList><pay><payType>0</payType><amount>199</amount><currency>CNY</currency><tradeTime>20240101120000</tradeTime></pay></payList>",
  );
  let signature = rspay_jdpay::crypto::sign(&signer, inner.as_bytes()).unwrap();
  let signed = sign::insert_sign(&inner, &signature).unwrap();
  let encrypt = rspay_jdpay::crypto::encrypt_envelope(&key, signed.as_bytes()).unwrap();
  let body = format!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><version>V2.0</version><merchant>{MERCHANT}</merchant><result><code>000000</code><desc>success</desc></result><encrypt>{encrypt}</encrypt></jdpay>"
  );
  let request = NotifyRequest::new(std::collections::HashMap::default(), body.clone().into_bytes());
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.channel, "jdpay");
  assert_eq!(event.out_trade_no, "ORDER_NOTIFY");
  assert_eq!(event.trade_no.as_deref(), Some("JD_NOTIFY_1"));
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(199)));

  let ack = client.notify_ack();
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, b"success");

  // A notification whose inner signature does not match the payload fails.
  let inner_tampered = success_inner(
    "<tradeNum>ORDER_NOTIFY</tradeNum><orderId>JD_NOTIFY_1</orderId><tradeType>0</tradeType><amount>1</amount><status>2</status>",
  );
  let bad_sig = rspay_jdpay::crypto::sign(&signer, inner_tampered.as_bytes()).unwrap();
  let signed_tampered = sign::insert_sign(&inner_tampered, &bad_sig).unwrap();
  // Replace the signed payload content after signing.
  let signed_tampered = signed_tampered.replace("<amount>1</amount>", "<amount>999</amount>");
  let encrypt = rspay_jdpay::crypto::encrypt_envelope(&key, signed_tampered.as_bytes()).unwrap();
  let tampered = format!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><version>V2.0</version><merchant>{MERCHANT}</merchant><result><code>000000</code><desc>success</desc></result><encrypt>{encrypt}</encrypt></jdpay>"
  );
  let request = NotifyRequest::new(std::collections::HashMap::default(), tampered.into_bytes());
  let err = client.verify_notify(&request).unwrap_err();
  assert!(matches!(err, rspay_core::Error::Signature(_)), "got {err:?}");
}

#[tokio::test]
async fn request_model_validation() {
  let config = JdpayConfig::new(MERCHANT, DES_KEY, MERCHANT_PRIVATE, PLATFORM_PUBLIC).unwrap();
  let client = JdpayClient::new(config).unwrap();
  let err = client
    .create_payment(&CreatePaymentRequest::new(
      "",
      Amount::from_cents(1),
      "x",
      PaymentScene::Native,
    ))
    .await
    .unwrap_err();
  assert!(matches!(err, rspay_core::Error::InvalidParam(_)));
  let err = client
    .create_payment(&CreatePaymentRequest::new(
      "ORDER_1",
      Amount::from_cents(0),
      "x",
      PaymentScene::Native,
    ))
    .await
    .unwrap_err();
  assert!(matches!(err, rspay_core::Error::InvalidParam(_)));
  let err = client
    .refund(&RefundRequest::new("ORDER_1", "REFUND_1", Amount::from_cents(0)))
    .await
    .unwrap_err();
  assert!(matches!(err, rspay_core::Error::InvalidParam(_)));
}

#[tokio::test]
async fn user_relation_endpoints() {
  let (state, captured, _) = mock_state(&success_inner("<isHas>true</isHas>"));
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let mut fields = BTreeMap::new();
  fields.insert("userId".to_string(), "user_1".to_string());
  let resp = client.get_user_relation(fields.clone()).await.unwrap();
  assert_eq!(resp.is_has, "true");
  let resp = client.cancel_user_relation(fields).await.unwrap();
  assert_eq!(resp.is_has, "true");
  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/service/getUserRelation");
  assert_eq!(captured[1].path, "/service/cancelUserRelation");
}

#[allow(dead_code)]
fn _types_in_use(_: JdpayResult, _: XmlNode) {}
