//! End-to-end tests for `rspay-douyin` against a local mock API server.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier, aes256_gcm_encrypt_any_nonce};
use rspay_core::{
  Amount, BillChannel, BillRequest, BillType, CreatePaymentRequest, Error, NotifyRequest, PaymentChannel,
  PaymentPayload, PaymentScene, QueryPaymentRequest, RefundRequest, RefundState, SettleRequest, SettleState,
  SettlementChannel, TradeState, TransferPayee, TransferRequest, TransferState,
};
use rspay_douyin::models::{
  DecryptPayResult, DecryptProfitDynamic, DecryptProfitResult, DecryptRefundResult, DecryptTransferResult,
};
use rspay_douyin::models::{ProfitOrderRequest, ProfitReceiverRequest, ProfitReturnRequest};
use rspay_douyin::sign::{NotifyResource, decrypt_notify_resource};
use rspay_douyin::{DouyinClient, DouyinConfig};

const MERCHANT_PRIVATE: &str = include_str!("fixtures/merchant_private.pem");
const MERCHANT_PUBLIC: &str = include_str!("fixtures/merchant_public.pem");
const PLATFORM_PRIVATE: &str = include_str!("fixtures/platform_private.pem");
const PLATFORM_CERT: &str = include_str!("fixtures/platform_cert.pem");
const API_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";
const MCH_ID: &str = "1900000001";
const APP_ID: &str = "dy1234567890abcdef";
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
  binary_body: Arc<Mutex<Option<Vec<u8>>>>,
}

async fn mock_api(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let method = req.method().clone();
  let uri = req.uri().clone();
  let headers = req.hyper().headers().clone();
  let body = req.bytes().await.unwrap();
  let body_text = String::from_utf8_lossy(&body).into_owned();
  let path = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  let authorization = headers
    .get("authorization")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default()
    .to_string();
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
    body: body_text,
  });

  if let Some(binary) = state.binary_body.lock().unwrap().clone() {
    return Response::builder()
      .status(StatusCode::OK)
      .header_str("content-type", "application/octet-stream")
      .body(desirable::Body::from(binary))
      .unwrap();
  }

  let response_body = state.response_body.lock().unwrap().clone();
  let timestamp = chrono::Utc::now().timestamp().to_string();
  let nonce = "mocknonce";
  let mut builder = Response::builder()
    .status(StatusCode::from_u16(state.response_status).unwrap())
    .header_str("content-type", "application/json");
  if state.sign_responses {
    let message = format!("{timestamp}\n{nonce}\n{response_body}\n");
    let signature = state
      .platform_signer
      .sign(HashAlgorithm::Sha256, message.as_bytes())
      .unwrap();
    builder = builder
      .header_str("Douyinpay-Timestamp", &timestamp)
      .header_str("Douyinpay-Nonce", nonce)
      .header_str("Douyinpay-Signature", signature)
      .header_str("Douyinpay-Serial", PLATFORM_SERIAL);
  }
  builder.body(desirable::Body::from(response_body)).unwrap()
}

fn verify_authorization(verifier: &RsaVerifier, method: &str, path: &str, body: &str, header: &str) {
  let rest = header
    .strip_prefix("DouyinPay-RSA ")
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
  let mut app = Router::new().with_state(state);
  app.fallback(mock_api);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn setup(response_body: &str) -> (MockState, Captured, Arc<Mutex<String>>) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let body = Arc::new(Mutex::new(response_body.to_string()));
  let state = MockState {
    captured: captured.clone(),
    merchant_verifier: RsaVerifier::from_pem(MERCHANT_PUBLIC).unwrap(),
    platform_signer: RsaSigner::from_pem(PLATFORM_PRIVATE).unwrap(),
    response_status: 200,
    response_body: body.clone(),
    sign_responses: true,
    binary_body: Arc::new(Mutex::new(None)),
  };
  (state, captured, body)
}

fn client_for(base_url: &str) -> DouyinClient {
  let config = DouyinConfig::new(MCH_ID, SERIAL_NO, API_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .app_id(APP_ID)
    .base_url(base_url)
    .notify_url("https://merchant.example.com/douyin/notify")
    .with_platform_key(PLATFORM_SERIAL, PLATFORM_CERT)
    .unwrap();
  DouyinClient::new(config).unwrap()
}

#[tokio::test]
async fn native_payment_success() {
  let (state, captured, _body) = setup(r#"{"code_url":"https://qr.douyinpay.com/abc123"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_cents(1),
    "抖音测试商品",
    PaymentScene::Native,
  );
  let resp = client.create_payment(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_1");
  match resp.payload {
    PaymentPayload::QrCode { code_url } => assert_eq!(code_url, "https://qr.douyinpay.com/abc123"),
    other => panic!("unexpected payload: {other:?}"),
  }

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v1/trade/transactions/native");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["mchid"], MCH_ID);
  assert_eq!(sent["appid"], APP_ID);
  assert_eq!(sent["out_trade_no"], "ORDER_1");
  assert_eq!(sent["description"], "抖音测试商品");
  assert_eq!(sent["amount"]["total"], 1);
  assert_eq!(sent["amount"]["currency"], "CNY");
  assert_eq!(sent["notify_url"], "https://merchant.example.com/douyin/notify");
}

#[tokio::test]
async fn jsapi_and_app_payments_return_signed_params() {
  let (state, captured, body) = setup(r#"{"prepay_id":"dy_prepay_001"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let jsapi = CreatePaymentRequest::new(
    "ORDER_2",
    Amount::from_cents(250),
    "JSAPI 商品",
    PaymentScene::Jsapi {
      openid: "openid_001".into(),
    },
  );
  let resp = client.create_payment(&jsapi).await.unwrap();
  let params = match resp.payload {
    PaymentPayload::SdkParams { params } => params,
    other => panic!("unexpected payload: {other:?}"),
  };
  assert_eq!(params["appId"], APP_ID);
  assert_eq!(params["package"], "prepay_id=dy_prepay_001");
  assert_eq!(params["signType"], "DouyinPay-RSA");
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

  let app = CreatePaymentRequest::new("ORDER_3", Amount::from_cents(100), "App 商品", PaymentScene::App);
  let resp = client.create_payment(&app).await.unwrap();
  let params = match resp.payload {
    PaymentPayload::SdkParams { params } => params,
    other => panic!("unexpected payload: {other:?}"),
  };
  assert_eq!(params["appid"], APP_ID);
  assert_eq!(params["partnerid"], MCH_ID);
  assert_eq!(params["prepayid"], "dy_prepay_001");
  assert_eq!(params["package"], "Sign=DYPay");
  let message = format!(
    "{}\n{}\n{}\n{}\n",
    params["appid"].as_str().unwrap(),
    params["timestamp"].as_str().unwrap(),
    params["noncestr"].as_str().unwrap(),
    params["prepayid"].as_str().unwrap()
  );
  RsaVerifier::from_pem(MERCHANT_PUBLIC)
    .unwrap()
    .verify(
      HashAlgorithm::Sha256,
      message.as_bytes(),
      params["sign"].as_str().unwrap(),
    )
    .unwrap();

  // H5
  *body.lock().unwrap() = r#"{"h5_url":"https://h5.douyinpay.com/pay"}"#.to_string();
  let h5 = CreatePaymentRequest::new("ORDER_4", Amount::from_cents(100), "H5 商品", PaymentScene::H5);
  let resp = client.create_payment(&h5).await.unwrap();
  match resp.payload {
    PaymentPayload::RedirectUrl { url } => assert_eq!(url, "https://h5.douyinpay.com/pay"),
    other => panic!("unexpected payload: {other:?}"),
  }

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/v1/trade/transactions/jsapi");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["payer"]["openid"], "openid_001");
  assert_eq!(captured[1].path, "/v1/trade/transactions/app");
  assert_eq!(captured[2].path, "/v1/trade/transactions/h5");
}

#[tokio::test]
async fn query_close_and_refund() {
  let (state, captured, body) = setup(
    r#"{"mchid":"1900000001","appid":"dy1234567890abcdef","out_trade_no":"ORDER_5","transaction_id":"dy_tx_001","trade_type":"NATIVE","trade_state":"SUCCESS","trade_state_desc":"支付成功","success_time":"2024-01-01T12:00:00+08:00","payer":{"openid":"o1"},"amount":{"total":100}}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_5"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.trade_no.as_deref(), Some("dy_tx_001"));
  assert_eq!(query.total_amount, Some(Amount::from_cents(100)));
  assert_eq!(query.payer.as_deref(), Some("o1"));

  // close (empty body)
  *body.lock().unwrap() = String::new();
  client
    .close_payment(&rspay_core::ClosePaymentRequest {
      out_trade_no: "ORDER_5".into(),
    })
    .await
    .unwrap();

  // refund
  *body.lock().unwrap() = r#"{"refund_id":"dy_refund_001","out_refund_no":"REFUND_1","transaction_id":"dy_tx_001","out_trade_no":"ORDER_5","status":"PROCESSING","amount":{"refund":50,"total":100,"payer_total":100,"payer_refund":50,"currency":"CNY"}}"#.to_string();
  let mut refund_req = RefundRequest::new("ORDER_5", "REFUND_1", Amount::from_cents(50));
  refund_req.total_amount = Some(Amount::from_cents(100));
  let refund = client.refund(&refund_req).await.unwrap();
  assert_eq!(refund.state, RefundState::Processing);
  assert_eq!(refund.refund_amount, Amount::from_cents(50));
  assert_eq!(refund.refund_id.as_deref(), Some("dy_refund_001"));

  // refund query
  *body.lock().unwrap() = r#"{"refund_id":"dy_refund_001","out_refund_no":"REFUND_1","out_trade_no":"ORDER_5","status":"SUCCESS","amount":{"refund":50,"total":100,"payer_total":100,"payer_refund":50,"currency":"CNY"}}"#.to_string();
  let refund_query = client
    .query_refund(&rspay_core::QueryRefundRequest {
      out_trade_no: "ORDER_5".into(),
      out_refund_no: "REFUND_1".into(),
    })
    .await
    .unwrap();
  assert_eq!(refund_query.state, RefundState::Success);
  assert_eq!(refund_query.refund_amount, Some(Amount::from_cents(50)));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "GET");
  assert_eq!(
    captured[0].path,
    "/v1/trade/transactions/out-trade-no/ORDER_5?mchid=1900000001"
  );
  assert_eq!(
    captured[1].path,
    "/v1/trade/transactions/out-trade-no/ORDER_5/close"
  );
  assert_eq!(captured[2].path, "/v1/trade/refund/domestic/refunds");
  let sent: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(sent["amount"]["refund"], 50);
  assert_eq!(sent["amount"]["total"], 100);
  assert_eq!(
    captured[3].path,
    "/v1/trade/refund/domestic/refunds/REFUND_1?mchid=1900000001"
  );
}

#[tokio::test]
async fn api_error_maps_to_channel_error() {
  let (mut state, _captured, body) = setup("");
  *body.lock().unwrap() = r#"{"code":"PARAM_ERROR","message":"参数错误"}"#.to_string();
  state.response_status = 400;
  state.sign_responses = false;
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let err = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_X"))
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "PARAM_ERROR");
  assert_eq!(channel.message, "参数错误");
}

#[tokio::test]
async fn bad_response_signature_is_rejected() {
  let (mut state, _captured, _body) = setup(r#"{"code_url":"https://qr.douyinpay.com/bad"}"#);
  state.platform_signer = RsaSigner::from_pem(MERCHANT_PRIVATE).unwrap();
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = CreatePaymentRequest::new("ORDER_6", Amount::from_cents(1), "x", PaymentScene::Native);
  let err = client.create_payment(&request).await.unwrap_err();
  assert!(matches!(err, Error::Signature(_)), "got {err:?}");
}

#[tokio::test]
async fn expired_timestamp_is_rejected() {
  // Build a response signed with a timestamp 10 minutes in the past.
  let state_body = Arc::new(Mutex::new(
    r#"{"code_url":"https://qr.douyinpay.com/x"}"#.to_string(),
  ));
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let signer = RsaSigner::from_pem(PLATFORM_PRIVATE).unwrap();
  let body_text = state_body.lock().unwrap().clone();
  let old_ts = (chrono::Utc::now().timestamp() - 600).to_string();
  let message = format!("{old_ts}\nmocknonce\n{body_text}\n");
  let signature = signer.sign(HashAlgorithm::Sha256, message.as_bytes()).unwrap();

  let mut app = Router::new();
  app.fallback(move |_req: Request| {
    let body = body_text.clone();
    let ts = old_ts.clone();
    let sig = signature.clone();
    async move {
      Response::builder()
        .status(StatusCode::OK)
        .header_str("content-type", "application/json")
        .header_str("Douyinpay-Timestamp", ts)
        .header_str("Douyinpay-Nonce", "mocknonce")
        .header_str("Douyinpay-Signature", sig)
        .header_str("Douyinpay-Serial", PLATFORM_SERIAL)
        .body(desirable::Body::from(body))
        .unwrap()
    }
  });
  let server = TestServer::spawn(app).await;
  let _ = (state_body, captured);
  let client = client_for(&format!("http://{}", server.addr()));
  let err = client
    .create_payment(&CreatePaymentRequest::new(
      "ORDER_7",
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
  let config = DouyinConfig::new(MCH_ID, SERIAL_NO, API_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .app_id(APP_ID)
    .with_platform_key(PLATFORM_SERIAL, PLATFORM_CERT)
    .unwrap();
  let client = DouyinClient::new(config).unwrap();

  let plaintext = r#"{"mchid":"1900000001","appid":"dy1234567890abcdef","out_trade_no":"ORDER_8","transaction_id":"dy_tx_008","trade_type":"NATIVE","trade_state":"SUCCESS","trade_state_desc":"支付成功","success_time":"2024-01-01T12:00:00+08:00","payer":{"openid":"o1"},"amount":{"total":99,"currency":"CNY"}}"#;
  // Douyin may use non-standard nonce lengths (here 16 bytes).
  let nonce = "0123456789abcdef";
  let aad = "transaction";
  let ciphertext = aes256_gcm_encrypt_any_nonce(
    API_KEY.as_bytes(),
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
    mchid: Some(MCH_ID.into()),
  };
  assert_eq!(
    decrypt_notify_resource(API_KEY.as_bytes(), &resource).unwrap(),
    plaintext.as_bytes()
  );

  let body = serde_json::json!({
    "id": "EV-dy-001",
    "create_time": "2024-01-01T12:00:01+08:00",
    "resource_type": "encrypt-resource",
    "event_type": "TRANSACTION.SUCCESS",
    "summary": "支付成功",
    "resource": resource,
  })
  .to_string();

  let timestamp = chrono::Utc::now().timestamp().to_string();
  let notify_nonce = "notifynonce";
  let message = format!("{timestamp}\n{notify_nonce}\n{body}\n");
  let signature = RsaSigner::from_pem(PLATFORM_PRIVATE)
    .unwrap()
    .sign(HashAlgorithm::Sha256, message.as_bytes())
    .unwrap();

  let mut headers = HashMap::new();
  headers.insert("Douyinpay-Timestamp".to_string(), timestamp);
  headers.insert("Douyinpay-Nonce".to_string(), notify_nonce.to_string());
  headers.insert("Douyinpay-Signature".to_string(), signature);
  headers.insert("Douyinpay-Serial".to_string(), PLATFORM_SERIAL.to_string());

  let request = NotifyRequest::new(headers.clone(), body.clone().into_bytes());
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.channel, "douyin");
  assert_eq!(event.event_type, "TRANSACTION.SUCCESS");
  assert_eq!(event.out_trade_no, "ORDER_8");
  assert_eq!(event.trade_no.as_deref(), Some("dy_tx_008"));
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(99)));
  assert_eq!(event.notify_id.as_deref(), Some("EV-dy-001"));

  // Tampered body must fail signature verification.
  let tampered = body.replace("TRANSACTION.SUCCESS", "TRANSACTION.FAIL");
  let request = NotifyRequest::new(headers, tampered.into_bytes());
  assert!(matches!(client.verify_notify(&request), Err(Error::Signature(_))));
}

#[tokio::test]
async fn bills_and_profit_sharing_and_transfer() {
  let (state, captured, body) = setup(
    r#"{"download_url":"https://download.douyinpay.com/bill/2024-01-01.csv.gz","hash_type":"SHA1","hash_value":"abc123"}"#,
  );
  let binary = state.binary_body.clone();
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // Bill application + download
  let bill = client
    .apply_bill(&BillRequest {
      bill_date: "2024-01-01".into(),
      bill_type: BillType::Trade,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(
    bill.download_url,
    "https://download.douyinpay.com/bill/2024-01-01.csv.gz"
  );
  assert_eq!(bill.hash_type.as_deref(), Some("SHA1"));
  *binary.lock().unwrap() = Some(b"gz-bytes".to_vec());
  let bytes = client.download_bill(&bill.download_url).await.unwrap();
  assert_eq!(bytes, b"gz-bytes");
  *binary.lock().unwrap() = None;

  // Profit sharing
  *body.lock().unwrap() = r#"{"mchid":"1900000001","transaction_id":"dy_tx_001","out_order_no":"PS_001","order_id":"dy_ps_001","state":"PROCESSING","receivers":[{"type":"MERCHANT_ID","account":"1900000109","amount":10,"description":"分账","result":"PENDING"}]}"#.to_string();
  let order = client
    .profit_order(&ProfitOrderRequest {
      mchid: MCH_ID.into(),
      appid: APP_ID.into(),
      transaction_id: "dy_tx_001".into(),
      out_order_no: "PS_001".into(),
      receivers: vec![ProfitReceiverRequest {
        receiver_type: "MERCHANT_ID".into(),
        account: "1900000109".into(),
        name: None,
        amount: 10,
        description: Some("分账".into()),
      }],
      unfreeze_unsplit: Some(false),
      notify_url: None,
    })
    .await
    .unwrap();
  assert_eq!(order.order_id.as_deref(), Some("dy_ps_001"));
  assert_eq!(order.state.as_deref(), Some("PROCESSING"));

  *body.lock().unwrap() = r#"{"order_id":"dy_ps_001","out_order_no":"PS_001","out_return_no":"RET_001","return_id":"RID_001","return_mchid":"1900000109","amount":5,"result":"PROCESSING"}"#.to_string();
  let rollback = client
    .profit_rollback(&ProfitReturnRequest {
      mchid: MCH_ID.into(),
      order_id: "dy_ps_001".into(),
      out_order_no: "PS_001".into(),
      out_return_no: "RET_001".into(),
      return_mchid: "1900000109".into(),
      amount: 5,
      description: "回退".into(),
    })
    .await
    .unwrap();
  assert_eq!(rollback.return_id.as_deref(), Some("RID_001"));

  *body.lock().unwrap() =
    r#"{"mchid":"1900000001","transaction_id":"dy_tx_001","unsplit_amount":500}"#.to_string();
  let balance = client.profit_balance_query("dy_tx_001").await.unwrap();
  assert_eq!(balance.unsplit_amount, 500);

  // Unified SettlementChannel
  *body.lock().unwrap() = r#"{"mchid":"1900000001","transaction_id":"dy_tx_001","out_order_no":"SETTLE_001","order_id":"dy_ps_002","state":"FINISHED","receivers":[]}"#.to_string();
  let settled = client
    .settle(&SettleRequest {
      trade_no: "dy_tx_001".into(),
      out_settle_no: "SETTLE_001".into(),
      receivers: vec![rspay_core::SettleReceiver {
        account_type: "MERCHANT_ID".into(),
        account: "1900000109".into(),
        amount: Amount::from_cents(20),
        description: Some("分账".into()),
        name: None,
      }],
      description: None,
      payer_account: None,
      unfreeze_unsplit: None,
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(settled.state, SettleState::Finished);
  assert_eq!(settled.settle_id.as_deref(), Some("dy_ps_002"));

  // Transfer
  *body.lock().unwrap() = r#"{"out_bill_no":"BILL_001","transfer_bill_no":"dy_tr_001","create_time":"2024-01-01T12:00:00+08:00","state":"ACCEPTED","package_info":"pkg"}"#.to_string();
  let transfer = client
    .transfer(&TransferRequest {
      out_bill_no: "BILL_001".into(),
      amount: Amount::from_cents(100),
      payee: TransferPayee::OpenId {
        openid: "openid_001".into(),
        name: None,
      },
      description: "提现".into(),
      notify_url: None,
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(transfer.state, TransferState::Accepted);
  assert_eq!(transfer.bill_id.as_deref(), Some("dy_tr_001"));

  *body.lock().unwrap() = r#"{"mch_id":"1900000001","out_bill_no":"BILL_001","transfer_bill_no":"dy_tr_001","appid":"dy1234567890abcdef","state":"SUCCESS","transfer_amount":100,"transfer_remark":"提现","openid":"openid_001"}"#.to_string();
  let transfer_query = client
    .query_transfer(&rspay_core::QueryTransferRequest {
      out_bill_no: "BILL_001".into(),
    })
    .await
    .unwrap();
  assert_eq!(transfer_query.state, TransferState::Success);
  assert_eq!(transfer_query.amount, Some(Amount::from_cents(100)));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].path,
    "/v1/bill/billapply?mchid=1900000001&bill_date=2024-01-01&tar_type=GZIP&bill_type=TRADE"
  );
  assert_eq!(captured[1].path, "/bill/2024-01-01.csv.gz");
  assert_eq!(captured[2].path, "/v1/trade/profitsharing/orders");
  assert_eq!(captured[3].path, "/v1/trade/profitsharing/return-orders");
  assert_eq!(
    captured[4].path,
    "/v1/trade/profitsharing/order/dy_tx_001/amounts?mchid=1900000001"
  );
  assert_eq!(captured[5].path, "/v1/trade/profitsharing/orders");
  assert_eq!(captured[6].path, "/v1/fund_trade/mch-transfer/transfer-bills");
  assert_eq!(
    captured[7].path,
    "/v1/fund_trade/mch-transfer/transfer-bills/out-bill-no/BILL_001"
  );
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

#[tokio::test]
async fn pay_sign_helpers_match_reference() {
  let client = client_for("http://127.0.0.1:1");

  let jsapi = client.pay_sign_of_jsapi(None, "dy_prepay_001").unwrap();
  assert_eq!(jsapi.app_id, APP_ID);
  assert_eq!(jsapi.package, "prepay_id=dy_prepay_001");
  assert_eq!(jsapi.sign_type, "DouyinPay-RSA");
  let message = format!(
    "{}\n{}\n{}\n{}\n",
    jsapi.app_id, jsapi.time_stamp, jsapi.nonce_str, jsapi.package
  );
  RsaVerifier::from_pem(MERCHANT_PUBLIC)
    .unwrap()
    .verify(HashAlgorithm::Sha256, message.as_bytes(), &jsapi.pay_sign)
    .unwrap();

  let app = client
    .pay_sign_of_app(Some("dy_custom_app"), "dy_prepay_002")
    .unwrap();
  assert_eq!(app.appid, "dy_custom_app");
  assert_eq!(app.partnerid, MCH_ID);
  assert_eq!(app.prepayid, "dy_prepay_002");
  assert_eq!(app.package, "Sign=DYPay");
  let message = format!(
    "{}\n{}\n{}\n{}\n",
    app.appid, app.timestamp, app.noncestr, app.prepayid
  );
  RsaVerifier::from_pem(MERCHANT_PUBLIC)
    .unwrap()
    .verify(HashAlgorithm::Sha256, message.as_bytes(), &app.sign)
    .unwrap();

  assert!(client.pay_sign_of_jsapi(None, "").is_err());
  assert!(client.pay_sign_of_app(None, "").is_err());
  assert!(client.pay_sign_of_app(Some(""), "prepay").is_err());
}

fn signed_notify(event_type: &str, plaintext: &str, nonce: &str, aad: &str) -> NotifyRequest {
  let ciphertext = aes256_gcm_encrypt_any_nonce(
    API_KEY.as_bytes(),
    nonce.as_bytes(),
    aad.as_bytes(),
    plaintext.as_bytes(),
  )
  .unwrap();
  let resource = NotifyResource {
    algorithm: "AEAD_AES_256_GCM".into(),
    original_type: Some(aad.into()),
    ciphertext: base64_encode(&ciphertext),
    associated_data: aad.into(),
    nonce: nonce.into(),
    mchid: Some(MCH_ID.into()),
  };
  let body = serde_json::json!({
    "id": "EV-dy-typed",
    "create_time": "2024-01-01T12:00:01+08:00",
    "resource_type": "encrypt-resource",
    "event_type": event_type,
    "summary": "notify",
    "resource": resource,
  })
  .to_string();
  let timestamp = chrono::Utc::now().timestamp().to_string();
  let notify_nonce = "notifynonce";
  let message = format!("{timestamp}\n{notify_nonce}\n{body}\n");
  let signature = RsaSigner::from_pem(PLATFORM_PRIVATE)
    .unwrap()
    .sign(HashAlgorithm::Sha256, message.as_bytes())
    .unwrap();
  let mut headers = HashMap::new();
  headers.insert("Douyinpay-Timestamp".to_string(), timestamp);
  headers.insert("Douyinpay-Nonce".to_string(), notify_nonce.to_string());
  headers.insert("Douyinpay-Signature".to_string(), signature);
  headers.insert("Douyinpay-Serial".to_string(), PLATFORM_SERIAL.to_string());
  NotifyRequest::new(headers, body.into_bytes())
}

#[tokio::test]
async fn typed_notify_decryption_helpers() {
  let config = DouyinConfig::new(MCH_ID, SERIAL_NO, API_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .app_id(APP_ID)
    .with_platform_key(PLATFORM_SERIAL, PLATFORM_CERT)
    .unwrap();
  let client = DouyinClient::new(config).unwrap();

  // Payment success notification.
  let pay_plain = r#"{"mchid":"1900000001","appid":"dy1234567890abcdef","out_trade_no":"ORDER_PAY","transaction_id":"dy_tx_pay","trade_type":"NATIVE","trade_state":"SUCCESS","trade_state_desc":"支付成功","bank_type":"OTHERS","attach":"attach-1","success_time":"2024-01-01T12:00:00+08:00","payer":{"openid":"o1"},"amount":{"total":1234,"payer_total":1200,"currency":"CNY"},"scene_info":{"payer_client_ip":"127.0.0.1","device_id":"dev-1","store_info":{"id":"S1","name":"store","area_code":"310000","address":"addr"}},"promotion_detail":[{"coupon_id":"C1","name":"coupon","scope":"GLOBAL","type":"CASH","amount":34,"stock_id":"ST1","douyinpay_contribute":10,"merchant_contribute":24,"other_contribute":0,"currency":"CNY","goods_detail":[{"goods_id":"G1","quantity":1,"unit_price":1234,"discount_amount":34,"goods_remark":"remark"}]}]}"#;
  let request = signed_notify(
    "TRANSACTION.SUCCESS",
    pay_plain,
    "0123456789abcdef",
    "transaction",
  );
  let notify = client.parse_notify(&request).unwrap();
  assert_eq!(notify.id, "EV-dy-typed");
  assert_eq!(notify.event_type, "TRANSACTION.SUCCESS");
  let pay: DecryptPayResult = client.decrypt_notify_pay(&notify).unwrap();
  assert_eq!(pay.mchid, MCH_ID);
  assert_eq!(pay.appid, APP_ID);
  assert_eq!(pay.out_trade_no, "ORDER_PAY");
  assert_eq!(pay.transaction_id, "dy_tx_pay");
  assert_eq!(pay.trade_state, "SUCCESS");
  assert_eq!(pay.attach.as_deref(), Some("attach-1"));
  assert_eq!(pay.amount.as_ref().unwrap().total, 1234);
  assert_eq!(pay.payer.as_ref().unwrap().openid, "o1");
  let scene = pay.scene_info.as_ref().unwrap();
  assert_eq!(scene.store_info.as_ref().unwrap().id.as_deref(), Some("S1"));
  let promo = &pay.promotion_detail[0];
  assert_eq!(promo.coupon_id, "C1");
  assert_eq!(promo.promotion_type.as_deref(), Some("CASH"));
  assert_eq!(promo.douyinpay_contribute, Some(10));
  assert_eq!(
    promo.goods_detail.as_ref().unwrap()[0].goods_id.as_deref(),
    Some("G1")
  );

  // Refund notification.
  let refund_plain = r#"{"mchid":"1900000001","out_trade_no":"ORDER_PAY","transaction_id":"dy_tx_pay","out_refund_no":"REF_1","refund_id":"dy_refund_1","refund_status":"SUCCESS","success_time":"2024-01-02T12:00:00+08:00","user_received_account":"BALANCE","amount":{"total":1234,"refund":500,"payer_total":1200,"payer_refund":500},"promotion_detail":[{"promotion_id":"P1","type":"CASH","amount":34,"refund_amount":10,"scope":"GLOBAL","goods_detail":[{"merchant_goods_id":"G1","douyinpay_goods_id":"DG1","goods_name":"goods","unit_price":1234,"refund_amount":10,"refund_quantity":1}]}]}"#;
  let request = signed_notify("REFUND.SUCCESS", refund_plain, "refundnonce12345", "refund");
  let notify = client.parse_notify(&request).unwrap();
  let refund: DecryptRefundResult = client.decrypt_notify_refund(&notify).unwrap();
  assert_eq!(refund.out_refund_no, "REF_1");
  assert_eq!(refund.refund_id, "dy_refund_1");
  assert_eq!(refund.refund_status, "SUCCESS");
  assert_eq!(refund.amount.as_ref().unwrap().refund, 500);
  assert_eq!(refund.promotion_detail[0].refund_amount, 10);
  assert_eq!(refund.promotion_detail[0].goods_detail[0].merchant_goods_id, "G1");

  // Profit-sharing result notification.
  let profit_plain = r#"{"mchid":"1900000001","order_id":"PO_1","out_order_no":"OUT_PO_1","transaction_id":"dy_tx_pay","state":"FINISHED","receivers":[{"amount":100,"description":"share","type":"MERCHANT_ID","account":"M1","result":"SUCCESS","detail_id":"D1","create_time":"t1","finish_time":"t2"}],"finish_amount":100,"finish_description":"done","split_finish_time":"t3","spilt_finish_time":"t4"}"#;
  let request = signed_notify("ASYNC_SPLIT.FINISH", profit_plain, "profitnonce12345", "profit");
  let notify = client.parse_notify(&request).unwrap();
  let profit: DecryptProfitResult = client.decrypt_notify_profit_result(&notify).unwrap();
  assert_eq!(profit.order_id.as_deref(), Some("PO_1"));
  assert_eq!(profit.state.as_deref(), Some("FINISHED"));
  assert_eq!(profit.finish_amount, Some(100));
  assert_eq!(profit.receivers[0].detail_id.as_deref(), Some("D1"));
  assert_eq!(profit.receivers[0].finish_time.as_deref(), Some("t2"));
  assert_eq!(profit.split_finish_time.as_deref(), Some("t3"));
  assert_eq!(profit.spilt_finish_time.as_deref(), Some("t4"));

  // Profit-sharing dynamic notification.
  let dynamic_plain = r#"{"mchid":"1900000001","transaction_id":"dy_tx_pay","out_order_no":"OUT_PO_1","order_id":"PO_1","receiver":{"amount":50,"type":"PERSONAL_OPENID","account":"o1","result":"SUCCESS","detail_id":"D2"},"success_time":"2024-01-03T12:00:00+08:00"}"#;
  let request = signed_notify(
    "SPLIT.SUCCESS",
    dynamic_plain,
    "dynamicnonce1234",
    "profit_dynamic",
  );
  let notify = client.parse_notify(&request).unwrap();
  let dynamic: DecryptProfitDynamic = client.decrypt_notify_profit_dynamic(&notify).unwrap();
  assert_eq!(dynamic.order_id.as_deref(), Some("PO_1"));
  assert_eq!(dynamic.receiver.as_ref().unwrap().amount, 50);
  assert_eq!(dynamic.success_time.as_deref(), Some("2024-01-03T12:00:00+08:00"));

  // Transfer notification.
  let transfer_plain = r#"{"mch_id":"1900000001","out_bill_no":"BILL_1","transfer_bill_no":"dy_tr_1","state":"SUCCESS","transfer_amount":"100","openid":"o1","create_time":"t1","update_time":"t2"}"#;
  let request = signed_notify("TRANSFER.SUCCESS", transfer_plain, "transfernonce123", "transfer");
  let notify = client.parse_notify(&request).unwrap();
  let transfer: DecryptTransferResult = client.decrypt_notify_transfer(&notify).unwrap();
  assert_eq!(transfer.mch_id.as_deref(), Some(MCH_ID));
  assert_eq!(transfer.out_bill_no.as_deref(), Some("BILL_1"));
  assert_eq!(transfer.transfer_amount.as_deref(), Some("100"));
  assert_eq!(transfer.state.as_deref(), Some("SUCCESS"));

  // Tampered notification is rejected by parse_notify.
  let tampered = signed_notify(
    "TRANSACTION.SUCCESS",
    pay_plain,
    "0123456789abcdef",
    "transaction",
  );
  let body = String::from_utf8(tampered.body.clone())
    .unwrap()
    .replace("TRANSACTION.SUCCESS", "TRANSACTION.FAIL");
  let bad = NotifyRequest::new(tampered.headers.clone(), body.into_bytes());
  assert!(matches!(client.parse_notify(&bad), Err(Error::Signature(_))));
}

#[tokio::test]
async fn standalone_sensitive_encrypt_decrypt_helpers() {
  let ciphertext = rspay_douyin::encrypt_text(MERCHANT_PUBLIC, "张三").unwrap();
  let plaintext = rspay_douyin::decrypt_text(MERCHANT_PRIVATE, &ciphertext).unwrap();
  assert_eq!(plaintext, "张三");
  assert!(rspay_douyin::encrypt_text("not-a-key", "x").is_err());
  assert!(rspay_douyin::decrypt_text(MERCHANT_PRIVATE, "not-base64!").is_err());
}
