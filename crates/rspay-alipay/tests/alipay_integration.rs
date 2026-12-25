//! End-to-end tests for `rspay-alipay` against a local mock gateway.
//!
//! The mock gateway:
//! 1. verifies the merchant request signature with the test app public key,
//! 2. returns a response signed with the test Alipay private key.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_alipay::{
  AlipayClient, AlipayConfig, FundTransCommonQueryBiz, FundTransUniTransferBiz, PayeeInfo, RoyaltyParameter,
  TradeCancelBiz, TradeOrderSettleBiz, TradeOrderSettleQueryBiz, TradePageRefundBiz, TradePrecreateBiz,
  TradeQueryBiz,
};
use rspay_core::crypto::{Certificate, HashAlgorithm, RsaSigner, RsaVerifier, root_cert_sn};
use rspay_core::{
  Amount, BillChannel, BillRequest, BillType, CreatePaymentRequest, NotifyRequest, PaymentChannel,
  PaymentPayload, PaymentScene, QueryTransferRequest, RefundRequest, SettleRequest, SettleState,
  SettlementChannel, TradeState, TransferPayee, TransferRequest, TransferState,
};

const APP_PRIVATE: &str = include_str!("fixtures/app_private.pem");
const APP_PUBLIC: &str = include_str!("fixtures/app_public.pem");
const ALIPAY_PRIVATE: &str = include_str!("fixtures/alipay_private.pem");
const ALIPAY_PUBLIC: &str = include_str!("fixtures/alipay_public.pem");
const APP_CERT: &str = include_str!("fixtures/app_cert.pem");
const ALIPAY_CERT: &str = include_str!("fixtures/alipay_cert.pem");
const ROOT_CERT: &str = include_str!("fixtures/root_cert.pem");

type Captured = Arc<Mutex<Vec<BTreeMap<String, String>>>>;

#[derive(Clone)]
struct MockState {
  captured: Captured,
  verifier: RsaVerifier,
  signer: RsaSigner,
  cert_mode: bool,
  /// The exact JSON text returned for the business node.
  response_node: Arc<Mutex<String>>,
}

async fn mock_gateway(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let body = req.bytes().await.unwrap();
  let params: BTreeMap<String, String> = form_urlencoded::parse(&body)
    .map(|(k, v)| (k.into_owned(), v.into_owned()))
    .collect();
  state.captured.lock().unwrap().push(params.clone());

  // Verify merchant request signature (sign excluded; sign_type included).
  let sign = params.get("sign").cloned().unwrap_or_default();
  let mut verify_map = params.clone();
  verify_map.remove("sign");
  let canonical = rspay_alipay::canonicalize(&verify_map);
  state
    .verifier
    .verify(HashAlgorithm::Sha256, canonical.as_bytes(), &sign)
    .expect("merchant request signature must verify");

  let node = state.response_node.lock().unwrap().clone();
  let signature = state
    .signer
    .sign(HashAlgorithm::Sha256, node.as_bytes())
    .expect("mock gateway must sign response");

  let method = params.get("method").map(String::as_str).unwrap_or_default();
  let response_key = format!("{}_response", method.replace('.', "_"));
  let cert_field = if state.cert_mode {
    let cert = Certificate::from_pem(ALIPAY_CERT.as_bytes()).unwrap();
    format!(",\"alipay_cert_sn\":\"{}\"", cert.cert_sn())
  } else {
    String::new()
  };
  let body = format!("{{\"{response_key}\":{node}{cert_field},\"sign\":\"{signature}\"}}");

  Response::builder()
    .status(StatusCode::OK)
    .header_str("content-type", "application/json")
    .body(desirable::Body::from(body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_gateway);
  let server = TestServer::spawn(app).await;
  format!("http://{}/gateway.do", server.addr())
}

fn public_key_mode_state(node: &str) -> (MockState, Captured) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let state = MockState {
    captured: captured.clone(),
    verifier: RsaVerifier::from_pem(APP_PUBLIC).unwrap(),
    signer: RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap(),
    cert_mode: false,
    response_node: Arc::new(Mutex::new(node.to_string())),
  };
  (state, captured)
}

fn client_for(gateway: &str) -> AlipayClient {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC)
    .unwrap()
    .gateway(gateway)
    .notify_url("https://merchant.example.com/alipay/notify");
  AlipayClient::new(config).unwrap()
}

#[tokio::test]
async fn native_payment_success() {
  let node =
    r#"{"code":"10000","msg":"Success","out_trade_no":"ORDER_1","qr_code":"https://qr.alipay.com/bax0001"}"#;
  let (state, captured) = public_key_mode_state(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_yuan_str("0.01").unwrap(),
    "测试商品",
    PaymentScene::Native,
  )
  .with_notify_url("https://merchant.example.com/notify");
  let resp = client.create_payment(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_1");
  match resp.payload {
    PaymentPayload::QrCode { code_url } => assert_eq!(code_url, "https://qr.alipay.com/bax0001"),
    other => panic!("unexpected payload: {other:?}"),
  }

  let captured = captured.lock().unwrap();
  let sent = &captured[0];
  assert_eq!(
    sent.get("method").map(String::as_str),
    Some("alipay.trade.precreate")
  );
  assert_eq!(sent.get("app_id").map(String::as_str), Some("2021000000000001"));
  assert_eq!(sent.get("sign_type").map(String::as_str), Some("RSA2"));
  assert_eq!(sent.get("charset").map(String::as_str), Some("utf-8"));
  assert_eq!(sent.get("version").map(String::as_str), Some("1.0"));
  assert_eq!(
    sent.get("notify_url").map(String::as_str),
    Some("https://merchant.example.com/notify")
  );
  let biz: serde_json::Value = serde_json::from_str(sent.get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["out_trade_no"], "ORDER_1");
  assert_eq!(biz["total_amount"], "0.01");
  assert_eq!(biz["subject"], "测试商品");
}

#[tokio::test]
async fn query_and_refund_map_to_unified_types() {
  // First call: query
  let query_node = r#"{"code":"10000","msg":"Success","trade_no":"2024010122001","out_trade_no":"ORDER_2","trade_status":"TRADE_SUCCESS","total_amount":"12.34","buyer_user_id":"2088100000000001","send_pay_date":"2024-01-01 12:00:00"}"#;
  let (state, captured) = public_key_mode_state(query_node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let query = client
    .query_payment(&rspay_core::QueryPaymentRequest::by_out_trade_no("ORDER_2"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.trade_no.as_deref(), Some("2024010122001"));
  assert_eq!(query.total_amount, Some(Amount::from_cents(1234)));
  assert_eq!(query.payer.as_deref(), Some("2088100000000001"));

  // Second call: refund
  let refund_node = r#"{"code":"10000","msg":"Success","trade_no":"2024010122001","out_trade_no":"ORDER_2","refund_fee":"1.00","fund_change":"Y"}"#;
  *response_node.lock().unwrap() = refund_node.to_string();
  let refund = client
    .refund(&RefundRequest::new(
      "ORDER_2",
      "REFUND_1",
      Amount::from_cents(100),
    ))
    .await
    .unwrap();
  assert_eq!(refund.out_refund_no, "REFUND_1");
  assert_eq!(refund.refund_amount, Amount::from_cents(100));
  assert_eq!(refund.state, rspay_core::RefundState::Success);

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 2);
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.trade.refund")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[1].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["out_request_no"], "REFUND_1");
  assert_eq!(biz["refund_amount"], "1.00");
}

#[tokio::test]
async fn business_error_is_mapped_to_channel_error() {
  let node = r#"{"code":"40002","msg":"Invalid Arguments","sub_code":"isv.invalid-parameter","sub_msg":"total_amount invalid"}"#;
  let (state, _captured) = public_key_mode_state(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let err = client
    .trade_query(&TradeQueryBiz {
      out_trade_no: Some("ORDER_X".into()),
      trade_no: None,
    })
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "40002");
  assert_eq!(channel.sub_code.as_deref(), Some("isv.invalid-parameter"));
  assert_eq!(channel.sub_msg.as_deref(), Some("total_amount invalid"));
}

#[tokio::test]
async fn tampered_sync_response_fails_verification() {
  let node =
    r#"{"code":"10000","msg":"Success","out_trade_no":"ORDER_3","qr_code":"https://qr.alipay.com/bax0003"}"#;
  let (state, _captured) = public_key_mode_state(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  // Sign with the wrong key: the gateway response must be rejected.
  // We build the state with a different signer and no verification bypass.
  let wrong_signer = RsaSigner::from_pem(APP_PRIVATE).unwrap();
  let node =
    r#"{"code":"10000","msg":"Success","out_trade_no":"ORDER_3","qr_code":"https://qr.alipay.com/bax0003"}"#;
  let bad_sig = wrong_signer.sign(HashAlgorithm::Sha256, node.as_bytes()).unwrap();
  let body = format!(r#"{{"alipay_trade_precreate_response":{node},"sign":"{bad_sig}"}}"#);

  let bad_state = MockState {
    captured: Arc::new(Mutex::new(Vec::new())),
    verifier: RsaVerifier::from_pem(APP_PUBLIC).unwrap(),
    signer: RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap(),
    cert_mode: false,
    response_node: Arc::new(Mutex::new(node.to_string())),
  };
  let _ = bad_state;
  // Directly exercise parse via an HTTP server returning the tampered body.
  let mut app = Router::new();
  app.fallback(move |_req: Request| {
    let body = body.clone();
    async move {
      Response::builder()
        .status(StatusCode::OK)
        .body(desirable::Body::from(body))
        .unwrap()
    }
  });
  let server = TestServer::spawn(app).await;
  let bad_client = client_for(&format!("http://{}/gateway.do", server.addr()));
  let err = bad_client
    .trade_precreate(&TradePrecreateBiz {
      out_trade_no: "ORDER_3".into(),
      total_amount: "0.01".into(),
      subject: "x".into(),
      body: None,
      timeout_express: None,
    })
    .await
    .unwrap_err();
  assert!(matches!(err, rspay_core::Error::Signature(_)), "got {err:?}");
  let _ = client;
}

#[tokio::test]
async fn certificate_mode_sends_cert_sn_and_verifies_response() {
  let node =
    r#"{"code":"10000","msg":"Success","out_trade_no":"ORDER_4","qr_code":"https://qr.alipay.com/bax0004"}"#;
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let state = MockState {
    captured: captured.clone(),
    verifier: RsaVerifier::from_pem(APP_PUBLIC).unwrap(),
    signer: RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap(),
    cert_mode: true,
    response_node: Arc::new(Mutex::new(node.to_string())),
  };
  let gateway = spawn_mock(state).await;
  let config = AlipayConfig::with_certs("2021000000000001", APP_PRIVATE, APP_CERT, ALIPAY_CERT, ROOT_CERT)
    .unwrap()
    .gateway(gateway);
  let client = AlipayClient::new(config).unwrap();

  let resp = client
    .trade_precreate(&TradePrecreateBiz {
      out_trade_no: "ORDER_4".into(),
      total_amount: "0.01".into(),
      subject: "x".into(),
      body: None,
      timeout_express: None,
    })
    .await
    .unwrap();
  assert_eq!(resp.qr_code.as_deref(), Some("https://qr.alipay.com/bax0004"));

  let captured = captured.lock().unwrap();
  let app_cert = Certificate::from_pem(APP_CERT.as_bytes()).unwrap();
  let alipay_cert = Certificate::from_pem(ALIPAY_CERT.as_bytes()).unwrap();
  let root_sn = root_cert_sn(ROOT_CERT.as_bytes()).unwrap();
  assert_eq!(
    captured[0].get("app_cert_sn").map(String::as_str),
    Some(app_cert.cert_sn().as_str())
  );
  assert_eq!(
    captured[0].get("alipay_root_cert_sn").map(String::as_str),
    Some(root_sn.as_str())
  );
  assert_eq!(alipay_cert.cert_sn().len(), 32);
}

#[tokio::test]
async fn notify_verification_and_parsing() {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  let client = AlipayClient::new(config).unwrap();

  let mut params: BTreeMap<String, String> = BTreeMap::new();
  params.insert("notify_time".into(), "2024-01-01 12:00:00".into());
  params.insert("notify_type".into(), "trade_status_sync".into());
  params.insert("notify_id".into(), "2024010100000001".into());
  params.insert("app_id".into(), "2021000000000001".into());
  params.insert("charset".into(), "utf-8".into());
  params.insert("version".into(), "1.0".into());
  params.insert("sign_type".into(), "RSA2".into());
  params.insert("trade_no".into(), "2024010122001".into());
  params.insert("out_trade_no".into(), "ORDER_5".into());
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
  assert_eq!(event.out_trade_no, "ORDER_5");
  assert_eq!(event.trade_no.as_deref(), Some("2024010122001"));
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(9990)));
  assert_eq!(event.notify_id.as_deref(), Some("2024010100000001"));

  // Tampering with the amount must invalidate the signature.
  let tampered = body.replace("99.90", "0.01");
  let request = NotifyRequest::new(std::collections::HashMap::default(), tampered.into_bytes());
  assert!(client.verify_notify(&request).is_err());
}

#[tokio::test]
async fn redirect_payments_build_signed_urls() {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC)
    .unwrap()
    .gateway("https://openapi.alipay.com/gateway.do");
  let client = AlipayClient::new(config).unwrap();

  let request = CreatePaymentRequest::new("ORDER_6", Amount::from_cents(1), "H5 商品", PaymentScene::H5)
    .with_return_url("https://merchant.example.com/return");
  let resp = client.create_payment(&request).await.unwrap();
  match resp.payload {
    PaymentPayload::RedirectUrl { url } => {
      assert!(url.starts_with("https://openapi.alipay.com/gateway.do?"));
      let query = url.split_once('?').unwrap().1;
      let params: BTreeMap<String, String> = form_urlencoded::parse(query.as_bytes())
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
      assert_eq!(
        params.get("method").map(String::as_str),
        Some("alipay.trade.wap.pay")
      );
      assert_eq!(
        params.get("return_url").map(String::as_str),
        Some("https://merchant.example.com/return")
      );
      let biz: serde_json::Value = serde_json::from_str(params.get("biz_content").unwrap()).unwrap();
      assert_eq!(biz["product_code"], "QUICK_WAP_WAY");
      // Verify signature over the decoded params.
      let sign = params.get("sign").unwrap().clone();
      let mut verify_map = params.clone();
      verify_map.remove("sign");
      let verifier = RsaVerifier::from_pem(APP_PUBLIC).unwrap();
      verifier
        .verify(
          HashAlgorithm::Sha256,
          rspay_alipay::canonicalize(&verify_map).as_bytes(),
          &sign,
        )
        .unwrap();
    }
    other => panic!("unexpected payload: {other:?}"),
  }
}

#[tokio::test]
async fn trade_cancel_and_page_refund() {
  let cancel_node = r#"{"code":"10000","msg":"Success","trade_no":"2024010122009","out_trade_no":"ORDER_9","retry_flag":"N"}"#;
  let (state, captured) = public_key_mode_state(cancel_node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let cancel = client
    .trade_cancel(&TradeCancelBiz {
      out_trade_no: "ORDER_9".into(),
    })
    .await
    .unwrap();
  assert_eq!(cancel.trade_no.as_deref(), Some("2024010122009"));
  assert_eq!(cancel.retry_flag.as_deref(), Some("N"));

  let page_refund_node = r#"{"code":"10000","msg":"Success","trade_no":"2024010122009","out_trade_no":"ORDER_9","out_request_no":"REFUND_9","refund_amount":"2.50"}"#;
  *response_node.lock().unwrap() = page_refund_node.to_string();
  let refund = client
    .trade_page_refund(&TradePageRefundBiz {
      out_trade_no: "ORDER_9".into(),
      out_request_no: "REFUND_9".into(),
      refund_amount: "2.50".into(),
      refund_reason: Some("用户申请".into()),
      out_trade_no_type: None,
    })
    .await
    .unwrap();
  assert_eq!(refund.out_request_no.as_deref(), Some("REFUND_9"));
  assert_eq!(refund.refund_amount.as_deref(), Some("2.50"));

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 2);
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.trade.cancel")
  );
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.trade.page.refund")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[1].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["out_request_no"], "REFUND_9");
  assert_eq!(biz["refund_amount"], "2.50");
  assert_eq!(biz["refund_reason"], "用户申请");
}

#[tokio::test]
async fn order_settle_and_query() {
  let settle_node = r#"{"code":"10000","msg":"Success","trade_no":"2024010122010","settle_no":"SETTLE_001"}"#;
  let (state, captured) = public_key_mode_state(settle_node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let settle = client
    .trade_order_settle(&TradeOrderSettleBiz {
      out_request_no: "SETTLE_001".into(),
      trade_no: "2024010122010".into(),
      royalty_parameters: vec![RoyaltyParameter {
        royalty_type: Some("transfer".into()),
        trans_out: "2088100000000001".into(),
        trans_out_type: Some("userId".into()),
        trans_in_type: Some("userId".into()),
        trans_in: "2088100000000002".into(),
        amount: Some("0.01".into()),
        desc: Some("分账测试".into()),
      }],
      operator_id: None,
      extend_info: None,
    })
    .await
    .unwrap();
  assert_eq!(settle.settle_no.as_deref(), Some("SETTLE_001"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","out_request_no":"SETTLE_001","operation_dt":"2024-01-01 12:00:00","royalty_detail_list":[{"operation_type":"transfer","trans_out":"2088100000000001","trans_in":"2088100000000002","amount":"0.01","state":"SUCCESS","detail_id":"D1"}]}"#.to_string();
  let query = client
    .trade_order_settle_query(&TradeOrderSettleQueryBiz {
      out_request_no: "SETTLE_001".into(),
      trade_no: Some("2024010122010".into()),
    })
    .await
    .unwrap();
  assert_eq!(query.royalty_detail_list.len(), 1);
  assert_eq!(query.royalty_detail_list[0].state.as_deref(), Some("SUCCESS"));
  assert_eq!(query.royalty_detail_list[0].amount.as_deref(), Some("0.01"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.trade.order.settle")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["out_request_no"], "SETTLE_001");
  assert_eq!(biz["royalty_parameters"][0]["trans_in"], "2088100000000002");
  assert_eq!(biz["royalty_parameters"][0]["amount"], "0.01");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.trade.order.settle.query")
  );
}

#[tokio::test]
async fn uni_transfer_and_common_query() {
  let transfer_node = r#"{"code":"10000","msg":"Success","out_biz_no":"BIZ_001","order_id":"2024010100001","pay_fund_order_id":"PF_001","status":"SUCCESS","trans_date":"2024-01-01 12:00:00"}"#;
  let (state, captured) = public_key_mode_state(transfer_node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let resp = client
    .fund_trans_uni_transfer(&FundTransUniTransferBiz {
      out_biz_no: "BIZ_001".into(),
      trans_amount: "1.00".into(),
      product_code: "TRANS_ACCOUNT_NO_PWD".into(),
      biz_scene: Some("DIRECT_TRANSFER".into()),
      payee_info: PayeeInfo {
        identity: "user@example.com".into(),
        identity_type: "ALIPAY_LOGON_ID".into(),
        name: Some("张三".into()),
      },
      order_title: Some("提现".into()),
      remark: None,
      business_params: None,
    })
    .await
    .unwrap();
  assert_eq!(resp.status.as_deref(), Some("SUCCESS"));
  assert_eq!(resp.order_id.as_deref(), Some("2024010100001"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","order_id":"2024010100001","out_biz_no":"BIZ_001","status":"SUCCESS","pay_fund_order_id":"PF_001","trans_amount":"1.00","pay_date":"2024-01-01 12:00:00"}"#.to_string();
  let query = client
    .fund_trans_common_query(&FundTransCommonQueryBiz {
      product_code: "TRANS_ACCOUNT_NO_PWD".into(),
      biz_scene: Some("DIRECT_TRANSFER".into()),
      order_id: Some("2024010100001".into()),
      out_biz_no: None,
    })
    .await
    .unwrap();
  assert_eq!(query.status.as_deref(), Some("SUCCESS"));
  assert_eq!(query.trans_amount.as_deref(), Some("1.00"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.fund.trans.uni.transfer")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["out_biz_no"], "BIZ_001");
  assert_eq!(biz["trans_amount"], "1.00");
  assert_eq!(biz["payee_info"]["identity"], "user@example.com");
  assert_eq!(biz["payee_info"]["identity_type"], "ALIPAY_LOGON_ID");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.fund.trans.common.query")
  );
}

#[tokio::test]
async fn unified_settlement_transfer_and_bill_channels() {
  // Settlement via the unified trait.
  let settle_node = r#"{"code":"10000","msg":"Success","trade_no":"2024010122011","settle_no":"SETTLE_U1"}"#;
  let (state, captured) = public_key_mode_state(settle_node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let settled = client
    .settle(&SettleRequest {
      trade_no: "2024010122011".into(),
      out_settle_no: "SETTLE_U1".into(),
      receivers: vec![rspay_core::SettleReceiver {
        account_type: "userId".into(),
        account: "2088100000000002".into(),
        amount: Amount::from_cents(1),
        description: Some("分账".into()),
        name: None,
      }],
      description: None,
      payer_account: Some("2088100000000001".into()),
      unfreeze_unsplit: None,
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(settled.out_settle_no, "SETTLE_U1");
  assert_eq!(settled.settle_id.as_deref(), Some("SETTLE_U1"));
  assert_eq!(settled.state, SettleState::Processing);

  // Settle query.
  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","out_request_no":"SETTLE_U1","operation_dt":"2024-01-01 12:00:00","royalty_detail_list":[{"operation_type":"transfer","state":"SUCCESS","amount":"0.01"}]}"#.to_string();
  let query = client
    .query_settle(&rspay_core::QuerySettleRequest {
      out_settle_no: "SETTLE_U1".into(),
      trade_no: Some("2024010122011".into()),
    })
    .await
    .unwrap();
  assert_eq!(query.state, SettleState::Finished);

  // Transfer via the unified trait.
  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","out_biz_no":"BIZ_U1","order_id":"ORD_U1","status":"SUCCESS"}"#
      .to_string();
  let transfer = client
    .transfer(&TransferRequest {
      out_bill_no: "BIZ_U1".into(),
      amount: Amount::from_cents(100),
      payee: TransferPayee::AlipayAccount {
        identity: "user@example.com".into(),
        identity_type: "ALIPAY_LOGON_ID".into(),
        name: Some("张三".into()),
      },
      description: "提现".into(),
      notify_url: None,
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(transfer.state, TransferState::Success);
  assert_eq!(transfer.bill_id.as_deref(), Some("ORD_U1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","order_id":"ORD_U1","out_biz_no":"BIZ_U1","status":"SUCCESS","trans_amount":"1.00"}"#.to_string();
  let transfer_query = client
    .query_transfer(&QueryTransferRequest {
      out_bill_no: "BIZ_U1".into(),
    })
    .await
    .unwrap();
  assert_eq!(transfer_query.state, TransferState::Success);
  assert_eq!(transfer_query.amount, Some(Amount::from_cents(100)));

  // Bill application.
  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","bill_download_url":"https://bill.alipay.com/download/2024-01-01.csv.gz"}"#.to_string();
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
    "https://bill.alipay.com/download/2024-01-01.csv.gz"
  );

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.trade.order.settle")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["royalty_parameters"][0]["trans_out"], "2088100000000001");
  assert_eq!(biz["royalty_parameters"][0]["trans_in_type"], "userId");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.trade.order.settle.query")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.fund.trans.uni.transfer")
  );
  assert_eq!(
    captured[4].get("method").map(String::as_str),
    Some("alipay.data.dataservice.bill.downloadurl.query")
  );
}

#[tokio::test]
async fn parse_notify_returns_typed_fields_and_expanded_lists() {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  let client = AlipayClient::new(config).unwrap();

  let fund_bill_list =
    r#"[{"amount":"88.00","fundChannel":"ALIPAYACCOUNT"},{"amount":"11.90","fundChannel":"BANKCARD"}]"#;
  let voucher_detail_list = r#"[{"voucherId":"V1","templateId":"T1","name":"voucher","type":"ALIPAY_CASH","amount":"5.00","merchantContribute":"3.00","otherContribute":"2.00","otherContributeDetail":[{"contributeType":"POINT","contributeAmount":"2.00"}],"memo":"memo","id":"V1","purchase_buyer_contribute":"1.00","purchase_merchant_contribute":"1.00","purchase_ant_contribute":"0.00"}]"#;
  let mut params: BTreeMap<String, String> = BTreeMap::new();
  params.insert("notify_time".into(), "2024-01-01 12:00:00".into());
  params.insert("notify_type".into(), "trade_status_sync".into());
  params.insert("notify_id".into(), "2024010100000002".into());
  params.insert("app_id".into(), "2021000000000001".into());
  params.insert("charset".into(), "utf-8".into());
  params.insert("version".into(), "1.0".into());
  params.insert("sign_type".into(), "RSA2".into());
  params.insert("auth_app_id".into(), "2021000000000002".into());
  params.insert("trade_no".into(), "2024010122002".into());
  params.insert("out_trade_no".into(), "ORDER_TYPED".into());
  params.insert("buyer_id".into(), "2088102146225135".into());
  params.insert("buyer_logon_id".into(), "buyer***@example.com".into());
  params.insert("seller_id".into(), "2088102146225136".into());
  params.insert("trade_status".into(), "TRADE_SUCCESS".into());
  params.insert("total_amount".into(), "99.90".into());
  params.insert("receipt_amount".into(), "99.90".into());
  params.insert("buyer_pay_amount".into(), "94.90".into());
  params.insert("point_amount".into(), "0.00".into());
  params.insert("invoice_amount".into(), "0.00".into());
  params.insert("gmt_create".into(), "2024-01-01 11:59:00".into());
  params.insert("gmt_payment".into(), "2024-01-01 12:00:00".into());
  params.insert("subject".into(), "demo".into());
  params.insert("passback_params".into(), "passback".into());
  params.insert("fund_bill_list".into(), fund_bill_list.into());
  params.insert("voucher_detail_list".into(), voucher_detail_list.into());
  params.insert("custom_field".into(), "custom".into());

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
  assert_eq!(notify.notify_id, "2024010100000002");
  assert_eq!(notify.auth_app_id, "2021000000000002");
  assert_eq!(notify.out_trade_no, "ORDER_TYPED");
  assert_eq!(notify.trade_no, "2024010122002");
  assert_eq!(notify.trade_status, "TRADE_SUCCESS");
  assert_eq!(notify.total_amount, "99.90");
  assert_eq!(notify.buyer_logon_id, "buyer***@example.com");
  assert_eq!(notify.fund_bill_list.len(), 2);
  assert_eq!(notify.fund_bill_list[0].fund_channel, "ALIPAYACCOUNT");
  assert_eq!(notify.fund_bill_list[0].amount, "88.00");
  assert_eq!(notify.fund_bill_list[1].fund_channel, "BANKCARD");
  assert_eq!(notify.voucher_detail_list.len(), 1);
  let voucher = &notify.voucher_detail_list[0];
  assert_eq!(voucher.voucher_id, "V1");
  assert_eq!(voucher.template_id, "T1");
  assert_eq!(voucher.voucher_type, "ALIPAY_CASH");
  assert_eq!(voucher.merchant_contribute, "3.00");
  assert_eq!(voucher.other_contribute_detail.len(), 1);
  assert_eq!(voucher.other_contribute_detail[0].contribute_type, "POINT");
  assert_eq!(notify.raw.get("custom_field").map(String::as_str), Some("custom"));

  // Tampered body fails signature verification.
  let tampered = body.replace("99.90", "0.01");
  assert!(client.parse_notify(tampered.as_bytes()).is_err());
}

fn urlencode(value: &str) -> String {
  let mut out = String::new();
  for byte in value.bytes() {
    if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'*') {
      out.push(byte as char);
    } else if byte == b' ' {
      out.push('+');
    } else {
      use std::fmt::Write as _;
      let _ = write!(out, "%{byte:02X}");
    }
  }
  out
}
