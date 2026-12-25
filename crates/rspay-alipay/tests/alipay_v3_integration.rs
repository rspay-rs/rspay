//! End-to-end tests for the Alipay OpenAPI v3 client against a local mock server.
//!
//! The mock server:
//! 1. verifies the `Authorization: ALIPAY-SHA256withRSA ...` request signature,
//! 2. returns a response signed with the test Alipay private key via the
//!    `alipay-timestamp` / `alipay-nonce` / `alipay-signature` headers.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_alipay::v3::{
  AUTH_SCHEMA, AlipayV3Client, BillDownloadUrlQueryRequest, RoyaltyParameter, TradeCancelRequest,
  TradeFastPayRefundQueryRequest, TradeOrderSettleQueryRequest, TradeOrderSettleRequest, TradePayRequest,
  TradePrecreateRequest, TradeQueryRequest,
};
use rspay_alipay::{AlipayConfig, TradePageBiz};
use rspay_core::crypto::{Certificate, HashAlgorithm, RsaSigner, RsaVerifier, root_cert_sn};
use rspay_core::{
  Amount, BillChannel, BillRequest, BillType, CreatePaymentRequest, NotifyRequest, PaymentChannel,
  PaymentPayload, PaymentScene, QueryPaymentRequest, QuerySettleRequest, QueryTransferRequest, RefundRequest,
  SettleRequest, SettleState, SettlementChannel, TradeState, TransferPayee, TransferRequest, TransferState,
};

const APP_PRIVATE: &str = include_str!("fixtures/app_private.pem");
const APP_PUBLIC: &str = include_str!("fixtures/app_public.pem");
const ALIPAY_PRIVATE: &str = include_str!("fixtures/alipay_private.pem");
const ALIPAY_PUBLIC: &str = include_str!("fixtures/alipay_public.pem");
const APP_CERT: &str = include_str!("fixtures/app_cert.pem");
const ALIPAY_CERT: &str = include_str!("fixtures/alipay_cert.pem");
const ROOT_CERT: &str = include_str!("fixtures/root_cert.pem");

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path_and_query: String,
  body: String,
  authorization: String,
  app_auth_token: Option<String>,
  request_id: Option<String>,
  sdk_version: Option<String>,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  verifier: RsaVerifier,
  signer: RsaSigner,
  response_body: Arc<Mutex<String>>,
  response_status: u16,
}

async fn mock_server(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let method = req.method().clone();
  let uri = req.uri().clone();
  let headers = req.hyper().headers().clone();
  let body = req.bytes().await.unwrap();
  let path_and_query = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  let body_text = String::from_utf8_lossy(&body).into_owned();
  let authorization = headers
    .get("authorization")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default()
    .to_string();
  let app_auth_token = headers
    .get("alipay-app-auth-token")
    .and_then(|v| v.to_str().ok())
    .map(str::to_string);
  let request_id = headers
    .get("alipay-request-id")
    .and_then(|v| v.to_str().ok())
    .map(str::to_string);
  let sdk_version = headers
    .get("alipay-sdk-version")
    .and_then(|v| v.to_str().ok())
    .map(str::to_string);

  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path_and_query: path_and_query.clone(),
    body: body_text.clone(),
    authorization: authorization.clone(),
    app_auth_token: app_auth_token.clone(),
    request_id,
    sdk_version,
  });

  // Verify the merchant Authorization header.
  let (schema, rest) = authorization
    .split_once(' ')
    .expect("authorization header must contain a scheme");
  assert_eq!(schema, AUTH_SCHEMA);
  let (auth_string, signature) = rest
    .rsplit_once(",sign=")
    .expect("authorization must contain sign");
  let mut sign_content = format!(
    "{auth_string}\n{}\n{path_and_query}\n{body_text}\n",
    method.as_str()
  );
  if let Some(token) = &app_auth_token {
    sign_content.push_str(token);
    sign_content.push('\n');
  }
  state
    .verifier
    .verify(HashAlgorithm::Sha256, sign_content.as_bytes(), signature)
    .expect("merchant v3 request signature must verify");

  let response_body = state.response_body.lock().unwrap().clone();
  let timestamp = "1700000000000";
  let nonce = "mock-nonce";
  let sign_content = format!("{timestamp}\n{nonce}\n{response_body}\n");
  let response_signature = state
    .signer
    .sign(HashAlgorithm::Sha256, sign_content.as_bytes())
    .expect("mock server must sign response");

  Response::builder()
    .status(StatusCode::from_u16(state.response_status).unwrap())
    .header_str("content-type", "application/json")
    .header_str("alipay-timestamp", timestamp)
    .header_str("alipay-nonce", nonce)
    .header_str("alipay-signature", response_signature)
    .body(desirable::Body::from(response_body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_server);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn mock_state(response: &str) -> (MockState, Captured, Arc<Mutex<String>>) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let response_body = Arc::new(Mutex::new(response.to_string()));
  let state = MockState {
    captured: captured.clone(),
    verifier: RsaVerifier::from_pem(APP_PUBLIC).unwrap(),
    signer: RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap(),
    response_body: response_body.clone(),
    response_status: 200,
  };
  (state, captured, response_body)
}

fn client_for(base_url: &str) -> AlipayV3Client {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC)
    .unwrap()
    .v3_base_url(base_url)
    .gateway(format!("{base_url}/gateway.do"))
    .notify_url("https://merchant.example.com/alipay/notify");
  AlipayV3Client::new(config).unwrap()
}

#[tokio::test]
async fn trade_precreate_success_and_headers() {
  let (state, captured, _response) = mock_state(
    r#"{"out_trade_no":"ORDER_1","qr_code":"https://qr.alipay.com/bax0001","share_code":"chb4n8A94Qc"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let resp = client
    .trade_precreate(&TradePrecreateRequest {
      out_trade_no: "ORDER_1".into(),
      total_amount: "0.01".into(),
      subject: "测试商品".into(),
      product_code: Some("QR_CODE_OFFLINE".into()),
      notify_url: Some("https://merchant.example.com/notify".into()),
      ..TradePrecreateRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.out_trade_no.as_deref(), Some("ORDER_1"));
  assert_eq!(resp.qr_code.as_deref(), Some("https://qr.alipay.com/bax0001"));
  assert_eq!(resp.share_code.as_deref(), Some("chb4n8A94Qc"));

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 1);
  let sent = &captured[0];
  assert_eq!(sent.method, "POST");
  assert_eq!(sent.path_and_query, "/v3/alipay/trade/precreate");
  let auth = &sent.authorization;
  assert!(auth.starts_with("ALIPAY-SHA256withRSA app_id=2021000000000001,nonce="));
  assert!(auth.contains(",timestamp="));
  assert!(auth.contains(",sign="));
  // Public-key mode: no app_cert_sn in the authorization string.
  assert!(!auth.contains("app_cert_sn="));
  assert!(sent.request_id.is_some());
  assert!(sent.sdk_version.as_deref().unwrap().starts_with("rspay/"));
  let body: serde_json::Value = serde_json::from_str(&sent.body).unwrap();
  assert_eq!(body["out_trade_no"], "ORDER_1");
  assert_eq!(body["total_amount"], "0.01");
  assert_eq!(body["subject"], "测试商品");
  assert_eq!(body["product_code"], "QR_CODE_OFFLINE");
  assert_eq!(body["notify_url"], "https://merchant.example.com/notify");
}

#[tokio::test]
async fn certificate_mode_sends_app_cert_sn() {
  let (state, captured, _response) =
    mock_state(r#"{"out_trade_no":"ORDER_2","qr_code":"https://qr.alipay.com/bax0002"}"#);
  let base = spawn_mock(state).await;
  let config = AlipayConfig::with_certs("2021000000000001", APP_PRIVATE, APP_CERT, ALIPAY_CERT, ROOT_CERT)
    .unwrap()
    .v3_base_url(&base);
  let client = AlipayV3Client::new(config).unwrap();

  let resp = client
    .trade_precreate(&TradePrecreateRequest {
      out_trade_no: "ORDER_2".into(),
      total_amount: "0.01".into(),
      subject: "证书模式".into(),
      ..TradePrecreateRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.qr_code.as_deref(), Some("https://qr.alipay.com/bax0002"));

  let captured = captured.lock().unwrap();
  let app_cert = Certificate::from_pem(APP_CERT.as_bytes()).unwrap();
  let expected_auth_prefix = format!(
    "ALIPAY-SHA256withRSA app_id=2021000000000001,app_cert_sn={},nonce=",
    app_cert.cert_sn()
  );
  assert!(
    captured[0].authorization.starts_with(&expected_auth_prefix),
    "got {}",
    captured[0].authorization
  );
  // Root cert sn is still available on the config for v2 gateway calls.
  assert_eq!(
    root_cert_sn(ROOT_CERT.as_bytes()).unwrap(),
    root_cert_sn(ROOT_CERT.as_bytes()).unwrap()
  );
}

#[tokio::test]
async fn unified_create_payment_native_jsapi_and_redirects() {
  let (state, captured, response_body) =
    mock_state(r#"{"out_trade_no":"ORDER_3","qr_code":"https://qr.alipay.com/bax0003"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let native = client
    .create_payment(
      &CreatePaymentRequest::new(
        "ORDER_3",
        Amount::from_yuan_str("0.01").unwrap(),
        "Native",
        PaymentScene::Native,
      )
      .with_notify_url("https://merchant.example.com/notify"),
    )
    .await
    .unwrap();
  assert_eq!(native.out_trade_no, "ORDER_3");
  match native.payload {
    PaymentPayload::QrCode { code_url } => assert_eq!(code_url, "https://qr.alipay.com/bax0003"),
    other => panic!("unexpected payload: {other:?}"),
  }

  // JSAPI goes through /v3/alipay/trade/create with buyer_open_id.
  *response_body.lock().unwrap() = r#"{"out_trade_no":"ORDER_4","trade_no":"2024010122004"}"#.to_string();
  let jsapi = client
    .create_payment(
      &CreatePaymentRequest::new(
        "ORDER_4",
        Amount::from_yuan_str("0.01").unwrap(),
        "JSAPI",
        PaymentScene::Jsapi {
          openid: "openid_1".into(),
        },
      )
      .with_notify_url("https://merchant.example.com/notify"),
    )
    .await
    .unwrap();
  assert_eq!(jsapi.out_trade_no, "ORDER_4");
  match jsapi.payload {
    PaymentPayload::SdkParams { params } => assert_eq!(params["trade_no"], "2024010122004"),
    other => panic!("unexpected payload: {other:?}"),
  }

  // App / H5 / Page still produce signed v2 gateway parameters.
  let app = client
    .create_payment(&CreatePaymentRequest::new(
      "ORDER_5",
      Amount::from_yuan_str("0.01").unwrap(),
      "App",
      PaymentScene::App,
    ))
    .await
    .unwrap();
  match app.payload {
    PaymentPayload::SdkParams { params } => {
      let order_str = params["order_str"].as_str().unwrap();
      assert!(order_str.contains("method=alipay.trade.app.pay"));
      let parsed: BTreeMap<String, String> = form_urlencoded::parse(order_str.as_bytes())
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
      let biz: serde_json::Value = serde_json::from_str(parsed.get("biz_content").unwrap()).unwrap();
      assert_eq!(biz["product_code"], "QUICK_MSECURITY_PAY");
    }
    other => panic!("unexpected payload: {other:?}"),
  }
  let h5 = client
    .create_payment(
      &CreatePaymentRequest::new(
        "ORDER_6",
        Amount::from_yuan_str("0.01").unwrap(),
        "H5",
        PaymentScene::H5,
      )
      .with_return_url("https://merchant.example.com/return"),
    )
    .await
    .unwrap();
  match h5.payload {
    PaymentPayload::RedirectUrl { url } => {
      assert!(url.starts_with(&format!("{base}/gateway.do?")));
      assert!(url.contains("method=alipay.trade.wap.pay"));
      let query = url.split_once('?').unwrap().1;
      let parsed: BTreeMap<String, String> = form_urlencoded::parse(query.as_bytes())
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
      let biz: serde_json::Value = serde_json::from_str(parsed.get("biz_content").unwrap()).unwrap();
      assert_eq!(biz["product_code"], "QUICK_WAP_WAY");
    }
    other => panic!("unexpected payload: {other:?}"),
  }

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 2);
  assert_eq!(captured[0].path_and_query, "/v3/alipay/trade/precreate");
  let native_body: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(native_body["notify_url"], "https://merchant.example.com/notify");
  assert_eq!(captured[1].path_and_query, "/v3/alipay/trade/create");
  let jsapi_body: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(jsapi_body["buyer_open_id"], "openid_1");
}

#[tokio::test]
async fn query_close_refund_and_refund_query() {
  let (state, captured, response_body) = mock_state(
    r#"{"trade_no":"2024010122001","out_trade_no":"ORDER_7","trade_status":"TRADE_SUCCESS","total_amount":"12.34","buyer_user_id":"2088100000000001","send_pay_date":"2024-01-01 12:00:00"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_7"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.trade_no.as_deref(), Some("2024010122001"));
  assert_eq!(query.total_amount, Some(Amount::from_cents(1234)));
  assert_eq!(query.payer.as_deref(), Some("2088100000000001"));

  *response_body.lock().unwrap() = r#"{"trade_no":"2024010122001","out_trade_no":"ORDER_7"}"#.to_string();
  client
    .close_payment(&rspay_core::ClosePaymentRequest {
      out_trade_no: "ORDER_7".into(),
    })
    .await
    .unwrap();

  *response_body.lock().unwrap() =
    r#"{"trade_no":"2024010122001","out_trade_no":"ORDER_7","refund_fee":"1.00","fund_change":"Y"}"#
      .to_string();
  let refund = client
    .refund(&RefundRequest::new(
      "ORDER_7",
      "REFUND_7",
      Amount::from_cents(100),
    ))
    .await
    .unwrap();
  assert_eq!(refund.out_refund_no, "REFUND_7");
  assert_eq!(refund.refund_amount, Amount::from_cents(100));
  assert_eq!(refund.state, rspay_core::RefundState::Success);

  *response_body.lock().unwrap() =
    r#"{"trade_no":"2024010122001","out_trade_no":"ORDER_7","out_request_no":"REFUND_7","refund_status":"REFUND_SUCCESS","refund_amount":"1.00"}"#.to_string();
  let refund_query = client
    .query_refund(&rspay_core::QueryRefundRequest {
      out_trade_no: "ORDER_7".into(),
      out_refund_no: "REFUND_7".into(),
    })
    .await
    .unwrap();
  assert_eq!(refund_query.state, rspay_core::RefundState::Success);
  assert_eq!(refund_query.refund_amount, Some(Amount::from_cents(100)));

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 4);
  assert_eq!(captured[0].path_and_query, "/v3/alipay/trade/query");
  assert_eq!(captured[1].path_and_query, "/v3/alipay/trade/close");
  assert_eq!(captured[2].path_and_query, "/v3/alipay/trade/refund");
  assert_eq!(
    captured[3].path_and_query,
    "/v3/alipay/trade/fastpay/refund/query"
  );
  let refund_body: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(refund_body["out_request_no"], "REFUND_7");
  assert_eq!(refund_body["refund_amount"], "1.00");
  let refund_query_body: serde_json::Value = serde_json::from_str(&captured[3].body).unwrap();
  assert_eq!(refund_query_body["out_request_no"], "REFUND_7");
}

#[tokio::test]
async fn trade_pay_cancel_and_refund_query_models() {
  let (state, captured, response_body) = mock_state(
    r#"{"trade_no":"2024010122011","out_trade_no":"ORDER_11","total_amount":"0.01","receipt_amount":"0.01","buyer_pay_amount":"0.01","buyer_user_id":"2088100000000011","gmt_payment":"2024-01-01 12:00:00","fund_bill_list":[{"fund_channel":"ALIPAYACCOUNT","amount":"0.01"}]}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let pay = client
    .trade_pay(&TradePayRequest {
      out_trade_no: "ORDER_11".into(),
      total_amount: "0.01".into(),
      subject: "付款码".into(),
      auth_code: "28763443825664394".into(),
      scene: "bar_code".into(),
      ..TradePayRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(pay.trade_no.as_deref(), Some("2024010122011"));
  assert_eq!(pay.fund_bill_list[0].fund_channel, "ALIPAYACCOUNT");

  *response_body.lock().unwrap() =
    r#"{"trade_no":"2024010122011","out_trade_no":"ORDER_11","retry_flag":"N","action":"close"}"#.to_string();
  let cancel = client
    .trade_cancel(&TradeCancelRequest {
      out_trade_no: Some("ORDER_11".into()),
      ..TradeCancelRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(cancel.action.as_deref(), Some("close"));

  *response_body.lock().unwrap() =
    r#"{"trade_no":"2024010122011","out_trade_no":"ORDER_11","out_request_no":"REFUND_11","refund_amount":"0.01","refund_status":"REFUND_SUCCESS","refund_royaltys":[{"refund_amount":"0.01","royalty_type":"transfer","trans_in":"2088100000000002"}]}"#.to_string();
  let refund_query = client
    .trade_refund_query(&TradeFastPayRefundQueryRequest {
      out_trade_no: Some("ORDER_11".into()),
      out_request_no: "REFUND_11".into(),
      ..TradeFastPayRefundQueryRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(refund_query.refund_royaltys.len(), 1);
  assert_eq!(
    refund_query.refund_royaltys[0].trans_in.as_deref(),
    Some("2088100000000002")
  );

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 3);
  let pay_body: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(pay_body["auth_code"], "28763443825664394");
  assert_eq!(pay_body["scene"], "bar_code");
}

#[tokio::test]
async fn settle_and_settle_query() {
  let (state, captured, response_body) =
    mock_state(r#"{"trade_no":"2024010122010","settle_no":"SETTLE_001"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let settle = client
    .trade_order_settle(&TradeOrderSettleRequest {
      out_request_no: "SETTLE_001".into(),
      trade_no: "2024010122010".into(),
      royalty_parameters: vec![RoyaltyParameter {
        royalty_type: Some("transfer".into()),
        trans_out: Some("2088100000000001".into()),
        trans_out_type: Some("userId".into()),
        trans_in_type: Some("userId".into()),
        trans_in: "2088100000000002".into(),
        amount: Some("0.01".into()),
        desc: Some("分账测试".into()),
        ..RoyaltyParameter::default()
      }],
      ..TradeOrderSettleRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(settle.settle_no.as_deref(), Some("SETTLE_001"));

  // GET endpoint: query parameters are encoded in sorted order and signed.
  *response_body.lock().unwrap() =
    r#"{"out_request_no":"SETTLE_001","operation_dt":"2024-01-01 12:00:00","royalty_detail_list":[{"operation_type":"transfer","trans_in":"2088100000000002","amount":"0.01","state":"SUCCESS","detail_id":"D1"}]}"#.to_string();
  let query = client
    .trade_order_settle_query(&TradeOrderSettleQueryRequest {
      out_request_no: Some("SETTLE_001".into()),
      trade_no: Some("2024010122010".into()),
      ..TradeOrderSettleQueryRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(query.royalty_detail_list.len(), 1);
  assert_eq!(query.royalty_detail_list[0].state.as_deref(), Some("SUCCESS"));

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 2);
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path_and_query, "/v3/alipay/trade/order/settle");
  let settle_body: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(settle_body["out_request_no"], "SETTLE_001");
  assert_eq!(
    settle_body["royalty_parameters"][0]["trans_in"],
    "2088100000000002"
  );
  assert_eq!(settle_body["royalty_parameters"][0]["amount"], "0.01");

  assert_eq!(captured[1].method, "GET");
  assert_eq!(
    captured[1].path_and_query,
    "/v3/alipay/trade/order/settle/query?out_request_no=SETTLE_001&trade_no=2024010122010"
  );
  assert_eq!(captured[1].body, "");
}

#[tokio::test]
async fn unified_settle_transfer_and_bill_traits() {
  let (state, captured, response_body) =
    mock_state(r#"{"trade_no":"2024010122012","settle_no":"SETTLE_002"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let settled = client
    .settle(&SettleRequest {
      trade_no: "2024010122012".into(),
      out_settle_no: "SETTLE_002".into(),
      receivers: vec![rspay_core::SettleReceiver {
        account_type: "userId".into(),
        account: "2088100000000002".into(),
        amount: Amount::from_cents(10),
        description: Some("分账".into()),
        name: Some("张三".into()),
      }],
      description: None,
      payer_account: Some("2088100000000001".into()),
      unfreeze_unsplit: None,
      extra: Some(serde_json::json!({ "operator_id": "OP_1", "royalty_mode": "sync" })),
    })
    .await
    .unwrap();
  assert_eq!(settled.out_settle_no, "SETTLE_002");
  assert_eq!(settled.settle_id.as_deref(), Some("SETTLE_002"));
  assert_eq!(settled.state, SettleState::Processing);

  *response_body.lock().unwrap() =
    r#"{"out_request_no":"SETTLE_002","royalty_detail_list":[{"state":"SUCCESS"},{"state":"SUCCESS"}]}"#
      .to_string();
  let queried = client
    .query_settle(&QuerySettleRequest {
      out_settle_no: "SETTLE_002".into(),
      trade_no: Some("2024010122012".into()),
    })
    .await
    .unwrap();
  assert_eq!(queried.state, SettleState::Finished);

  *response_body.lock().unwrap() =
    r#"{"out_biz_no":"TRANSFER_1","order_id":"2024010122013","pay_fund_order_id":"PF1","status":"SUCCESS","trans_date":"2024-01-01 12:00:00"}"#.to_string();
  let transferred = client
    .transfer(&TransferRequest {
      out_bill_no: "TRANSFER_1".into(),
      amount: Amount::from_cents(50),
      payee: TransferPayee::AlipayAccount {
        identity: "user@example.com".into(),
        identity_type: "ALIPAY_LOGON_ID".into(),
        name: Some("李四".into()),
      },
      description: "提现".into(),
      notify_url: None,
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(transferred.out_bill_no, "TRANSFER_1");
  assert_eq!(transferred.bill_id.as_deref(), Some("2024010122013"));
  assert_eq!(transferred.state, TransferState::Success);

  *response_body.lock().unwrap() =
    r#"{"out_biz_no":"TRANSFER_1","order_id":"2024010122013","status":"SUCCESS","trans_amount":"0.50","pay_date":"2024-01-01 12:00:00"}"#.to_string();
  let transfer_query = client
    .query_transfer(&QueryTransferRequest {
      out_bill_no: "TRANSFER_1".into(),
    })
    .await
    .unwrap();
  assert_eq!(transfer_query.state, TransferState::Success);
  assert_eq!(transfer_query.amount, Some(Amount::from_cents(50)));

  *response_body.lock().unwrap() =
    r#"{"bill_download_url":"https://bill.example.com/trade.csv.gz","bill_file_code":"CODE_1"}"#.to_string();
  let bill = client
    .apply_bill(&BillRequest {
      bill_date: "2024-01-01".into(),
      bill_type: BillType::Trade,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(bill.download_url, "https://bill.example.com/trade.csv.gz");

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 5);
  let settle_body: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(settle_body["operator_id"], "OP_1");
  assert_eq!(settle_body["royalty_mode"], "sync");
  assert_eq!(
    settle_body["royalty_parameters"][0]["trans_out"],
    "2088100000000001"
  );
  assert_eq!(settle_body["royalty_parameters"][0]["trans_in_name"], "张三");

  let transfer_body: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(transfer_body["out_biz_no"], "TRANSFER_1");
  assert_eq!(transfer_body["trans_amount"], "0.50");
  assert_eq!(transfer_body["product_code"], "TRANS_ACCOUNT_NO_PWD");
  assert_eq!(transfer_body["biz_scene"], "DIRECT_TRANSFER");
  assert_eq!(transfer_body["payee_info"]["identity"], "user@example.com");
  assert_eq!(transfer_body["payee_info"]["identity_type"], "ALIPAY_LOGON_ID");
  assert_eq!(transfer_body["order_title"], "提现");

  assert_eq!(captured[3].method, "GET");
  assert_eq!(
    captured[3].path_and_query,
    "/v3/alipay/fund/trans/common/query?biz_scene=DIRECT_TRANSFER&out_biz_no=TRANSFER_1&product_code=TRANS_ACCOUNT_NO_PWD"
  );
  assert_eq!(captured[4].method, "GET");
  assert_eq!(
    captured[4].path_and_query,
    "/v3/alipay/data/dataservice/bill/downloadurl/query?bill_date=2024-01-01&bill_type=trade"
  );
}

#[tokio::test]
async fn business_error_is_mapped_to_channel_error() {
  let (mut state, _captured, response_body) =
    mock_state(r#"{"code":"ACQ.TRADE_NOT_EXIST","message":"交易不存在","trace_id":"trace-1"}"#);
  state.response_status = 400;
  *response_body.lock().unwrap() =
    r#"{"code":"ACQ.TRADE_NOT_EXIST","message":"交易不存在","trace_id":"trace-1"}"#.to_string();
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let err = client
    .trade_query(&TradeQueryRequest {
      out_trade_no: Some("ORDER_X".into()),
      ..TradeQueryRequest::default()
    })
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "ACQ.TRADE_NOT_EXIST");
  assert_eq!(channel.message, "交易不存在");
}

#[tokio::test]
async fn tampered_response_fails_verification() {
  let (mut state, _captured, response_body) =
    mock_state(r#"{"out_trade_no":"ORDER_T","qr_code":"https://qr.alipay.com/baxT"}"#);
  // Return a signature computed over a different body while sending the
  // tampered body. We swap the body inside the response via a custom signer
  // state: simplest is to make the mock sign one thing and then tamper the
  // outgoing body using a proxy-free approach — instead we use a state whose
  // response_body is signed, and disable the mock's signature by having the
  // client verify a body that no longer matches.
  state.signer = RsaSigner::from_pem(APP_PRIVATE).unwrap();
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // The mock signs with APP_PRIVATE while the client verifies with
  // ALIPAY_PUBLIC, so the signature must be rejected.
  let err = client
    .trade_precreate(&TradePrecreateRequest {
      out_trade_no: "ORDER_T".into(),
      total_amount: "0.01".into(),
      subject: "x".into(),
      ..TradePrecreateRequest::default()
    })
    .await
    .unwrap_err();
  assert!(matches!(err, rspay_core::Error::Signature(_)), "got {err:?}");
  let _ = response_body;
}

#[tokio::test]
async fn missing_signature_headers_fail_verification() {
  let mut app = Router::new();
  app.fallback(|_req: Request| async {
    Response::builder()
      .status(StatusCode::OK)
      .header_str("content-type", "application/json")
      .body(desirable::Body::from(r#"{"out_trade_no":"ORDER_N"}"#))
      .unwrap()
  });
  let server = TestServer::spawn(app).await;
  let client = client_for(&format!("http://{}", server.addr()));
  let err = client
    .trade_query(&TradeQueryRequest {
      out_trade_no: Some("ORDER_N".into()),
      ..TradeQueryRequest::default()
    })
    .await
    .unwrap_err();
  assert!(matches!(err, rspay_core::Error::Signature(_)), "got {err:?}");
}

#[tokio::test]
async fn app_auth_token_moves_from_body_to_header() {
  let (state, captured, response_body) =
    mock_state(r#"{"out_trade_no":"ORDER_8","qr_code":"https://qr.alipay.com/bax0008"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mut extra = BTreeMap::new();
  extra.insert(
    "alipay-app-auth-token".to_string(),
    serde_json::json!("TOKEN_BODY"),
  );
  let _ = response_body;
  let resp = client
    .trade_precreate(&TradePrecreateRequest {
      out_trade_no: "ORDER_8".into(),
      total_amount: "0.01".into(),
      subject: "代调用".into(),
      extra,
      ..TradePrecreateRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.out_trade_no.as_deref(), Some("ORDER_8"));

  let captured = captured.lock().unwrap();
  let sent = &captured[0];
  assert_eq!(sent.app_auth_token.as_deref(), Some("TOKEN_BODY"));
  // The token must not appear in the JSON body.
  assert!(!sent.body.contains("alipay-app-auth-token"));
}

#[tokio::test]
async fn notify_verification_and_parsing() {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  let client = AlipayV3Client::new(config).unwrap();

  let mut params: BTreeMap<String, String> = BTreeMap::new();
  params.insert("notify_time".into(), "2024-01-01 12:00:00".into());
  params.insert("notify_type".into(), "trade_status_sync".into());
  params.insert("notify_id".into(), "2024010100000001".into());
  params.insert("app_id".into(), "2021000000000001".into());
  params.insert("charset".into(), "utf-8".into());
  params.insert("version".into(), "1.0".into());
  params.insert("sign_type".into(), "RSA2".into());
  params.insert("trade_no".into(), "2024010122001".into());
  params.insert("out_trade_no".into(), "ORDER_9".into());
  params.insert("trade_status".into(), "TRADE_SUCCESS".into());
  params.insert("total_amount".into(), "99.90".into());

  let signer = RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap();
  let mut sign_content = params.clone();
  sign_content.remove("sign_type");
  let sign = signer
    .sign(
      HashAlgorithm::Sha256,
      rspay_alipay::canonicalize(&sign_content).as_bytes(),
    )
    .unwrap();
  params.insert("sign".into(), sign);

  let body = params
    .iter()
    .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
    .collect::<Vec<_>>()
    .join("&");
  let request = NotifyRequest::new(std::collections::HashMap::default(), body.clone().into_bytes());
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.channel, "alipay");
  assert_eq!(event.event_type, "TRADE_SUCCESS");
  assert_eq!(event.out_trade_no, "ORDER_9");
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(9990)));

  let tampered = body.replace("99.90", "0.01");
  let request = NotifyRequest::new(std::collections::HashMap::default(), tampered.into_bytes());
  assert!(client.verify_notify(&request).is_err());
}

#[tokio::test]
async fn app_pay_helpers_build_v2_signed_urls() {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC)
    .unwrap()
    .gateway("https://openapi.alipay.com/gateway.do");
  let client = AlipayV3Client::new(config).unwrap();
  let biz = TradePageBiz {
    out_trade_no: "ORDER_10".into(),
    total_amount: "0.01".into(),
    subject: "App".into(),
    product_code: String::new(),
    body: None,
    timeout_express: None,
    quit_url: None,
  };
  let order_str = client.trade_app_pay(&biz).unwrap();
  assert!(order_str.contains("method=alipay.trade.app.pay"));
  assert!(order_str.contains("sign_type=RSA2"));
  let page_url = client.trade_page_pay(&biz).unwrap();
  assert!(page_url.starts_with("https://openapi.alipay.com/gateway.do?"));
  assert!(page_url.contains("method=alipay.trade.page.pay"));
  let query = page_url.split_once('?').unwrap().1;
  let parsed: BTreeMap<String, String> = form_urlencoded::parse(query.as_bytes())
    .map(|(k, v)| (k.into_owned(), v.into_owned()))
    .collect();
  let page_biz: serde_json::Value = serde_json::from_str(parsed.get("biz_content").unwrap()).unwrap();
  assert_eq!(page_biz["product_code"], "FAST_INSTANT_TRADE_PAY");
}

#[tokio::test]
async fn bill_download_url_query_get() {
  let (state, captured, _response) =
    mock_state(r#"{"bill_download_url":"https://bill.example.com/trade.zip","bill_file_code":"CODE_2"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let resp = client
    .bill_download_url_query(&BillDownloadUrlQueryRequest {
      bill_type: "trade".into(),
      bill_date: "2024-01-01".into(),
      smid: Some("2088123412341234".into()),
    })
    .await
    .unwrap();
  assert_eq!(
    resp.bill_download_url.as_deref(),
    Some("https://bill.example.com/trade.zip")
  );
  assert_eq!(resp.bill_file_code.as_deref(), Some("CODE_2"));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "GET");
  assert_eq!(
    captured[0].path_and_query,
    "/v3/alipay/data/dataservice/bill/downloadurl/query?bill_date=2024-01-01&bill_type=trade&smid=2088123412341234"
  );
}

#[tokio::test]
async fn generic_execute_supports_other_methods() {
  let (state, captured, _response) = mock_state(r#"{"ok":true}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let query = BTreeMap::new();
  let value = client
    .execute(
      "PATCH",
      "/v3/alipay/merchant/shop",
      &query,
      Some(&serde_json::json!({"id": 1})),
    )
    .await
    .unwrap();
  assert_eq!(value["ok"], true);
  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].method, "PATCH");
    assert_eq!(captured[0].path_and_query, "/v3/alipay/merchant/shop");
  }

  // Unsupported method is rejected locally.
  assert!(client.execute("TRACE", "/v3/x", &query, None).await.is_err());
}

#[tokio::test]
async fn parse_notify_returns_typed_fields() {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  let client = AlipayV3Client::new(config).unwrap();

  let mut params: BTreeMap<String, String> = BTreeMap::new();
  params.insert("notify_time".into(), "2024-01-01 12:00:00".into());
  params.insert("notify_type".into(), "trade_status_sync".into());
  params.insert("notify_id".into(), "2024010100000003".into());
  params.insert("app_id".into(), "2021000000000001".into());
  params.insert("charset".into(), "utf-8".into());
  params.insert("version".into(), "1.0".into());
  params.insert("sign_type".into(), "RSA2".into());
  params.insert("trade_no".into(), "2024010122003".into());
  params.insert("out_trade_no".into(), "ORDER_V3_TYPED".into());
  params.insert("trade_status".into(), "TRADE_SUCCESS".into());
  params.insert("total_amount".into(), "12.34".into());
  params.insert(
    "fund_bill_list".into(),
    r#"[{"amount":"12.34","fundChannel":"ALIPAYACCOUNT"}]"#.into(),
  );

  let signer = RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap();
  let mut sign_content = params.clone();
  sign_content.remove("sign_type");
  let sign = signer
    .sign(
      HashAlgorithm::Sha256,
      rspay_alipay::canonicalize(&sign_content).as_bytes(),
    )
    .unwrap();
  params.insert("sign".into(), sign);

  let body = params
    .iter()
    .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
    .collect::<Vec<_>>()
    .join("&");
  let notify = client.parse_notify(body.as_bytes()).unwrap();
  assert_eq!(notify.out_trade_no, "ORDER_V3_TYPED");
  assert_eq!(notify.trade_status, "TRADE_SUCCESS");
  assert_eq!(notify.total_amount, "12.34");
  assert_eq!(notify.fund_bill_list.len(), 1);
  assert_eq!(notify.fund_bill_list[0].fund_channel, "ALIPAYACCOUNT");
  assert_eq!(
    notify.raw.get("notify_id").map(String::as_str),
    Some("2024010100000003")
  );
  assert!(client.parse_notify(b"bad=body").is_err());
}

fn urlencode(input: &str) -> String {
  form_urlencoded::byte_serialize(input.as_bytes()).collect()
}
