//! End-to-end tests for the extended Alipay openapi v2 endpoints: barcode
//! payment, customs declaration, fund account/transfer query/refund and fund
//! authorization (预授权).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_alipay::{
  AlipayClient, AlipayConfig, FundAccountQueryBiz, FundAuthOperationCancelBiz,
  FundAuthOperationDetailQueryBiz, FundAuthOrderFreezeBiz, FundAuthOrderUnfreezeBiz,
  FundAuthOrderVoucherCreateBiz, FundTransOrderQueryBiz, FundTransPayeeBindQueryBiz, FundTransRefundBiz,
  TradeCustomsDeclareBiz, TradeOrderInfoSyncBiz, TradeOrderPayBiz, TradePayBiz,
};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};

const APP_PRIVATE: &str = include_str!("fixtures/app_private.pem");
const APP_PUBLIC: &str = include_str!("fixtures/app_public.pem");
const ALIPAY_PRIVATE: &str = include_str!("fixtures/alipay_private.pem");
const ALIPAY_PUBLIC: &str = include_str!("fixtures/alipay_public.pem");

type Captured = Arc<Mutex<Vec<BTreeMap<String, String>>>>;

#[derive(Clone)]
struct MockState {
  captured: Captured,
  verifier: RsaVerifier,
  signer: RsaSigner,
  response_node: Arc<Mutex<String>>,
}

async fn mock_gateway(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let body = req.bytes().await.unwrap();
  let params: BTreeMap<String, String> = form_urlencoded::parse(&body)
    .map(|(k, v)| (k.into_owned(), v.into_owned()))
    .collect();
  state.captured.lock().unwrap().push(params.clone());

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
  let body = format!("{{\"{response_key}\":{node},\"sign\":\"{signature}\"}}");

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

fn state_for(node: &str) -> (MockState, Captured) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let state = MockState {
    captured: captured.clone(),
    verifier: RsaVerifier::from_pem(APP_PUBLIC).unwrap(),
    signer: RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap(),
    response_node: Arc::new(Mutex::new(node.to_string())),
  };
  (state, captured)
}

fn client_for(gateway: &str) -> AlipayClient {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC)
    .unwrap()
    .gateway(gateway);
  AlipayClient::new(config).unwrap()
}

#[tokio::test]
async fn trade_pay_and_order_pay_flow() {
  let node = r#"{"code":"10000","msg":"Success","trade_no":"2024010122001","out_trade_no":"ORDER_PAY_1","buyer_logon_id":"buyer***@example.com","total_amount":"8.00","receipt_amount":"8.00","buyer_pay_amount":"8.00","fund_bill_list":[{"fund_channel":"ALIPAYACCOUNT","amount":"8.00"}],"buyer_user_id":"2088100000000001","buyer_open_id":"open_id_1"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let resp = client
    .trade_pay(&TradePayBiz {
      out_trade_no: "ORDER_PAY_1".into(),
      subject: "条码支付".into(),
      total_amount: "8.00".into(),
      auth_code: Some("28763443825664394".into()),
      product_code: Some("FACE_TO_FACE_PAYMENT".into()),
      scene: Some("bar_code".into()),
      ..TradePayBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.trade_no.as_deref(), Some("2024010122001"));
  assert_eq!(resp.buyer_pay_amount.as_deref(), Some("8.00"));
  assert_eq!(resp.fund_bill_list.len(), 1);
  assert_eq!(resp.fund_bill_list[0].fund_channel, "ALIPAYACCOUNT");
  assert_eq!(resp.buyer_open_id.as_deref(), Some("open_id_1"));

  let order_pay_node = r#"{"code":"10000","msg":"Success","trade_no":"2024010122001","out_trade_no":"ORDER_PAY_1","fulfillment_amount":"8.00","out_request_no":"REQ_1","total_amount":"8.00","gmt_payment":"2024-01-01 12:00:00"}"#;
  *response_node.lock().unwrap() = order_pay_node.to_string();
  let order_pay = client
    .trade_order_pay(&TradeOrderPayBiz {
      trade_no: "2024010122001".into(),
      out_trade_no: Some("ORDER_PAY_1".into()),
      ..TradeOrderPayBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(order_pay.fulfillment_amount.as_deref(), Some("8.00"));

  let sync_node = r#"{"code":"10000","msg":"Success","trade_no":"2024010122001","out_trade_no":"ORDER_PAY_1","buyer_user_id":"2088100000000001"}"#;
  *response_node.lock().unwrap() = sync_node.to_string();
  let synced = client
    .trade_order_info_sync(&TradeOrderInfoSyncBiz {
      out_request_no: "REQ_1".into(),
      trade_no: "2024010122001".into(),
      biz_type: "CREDIT_AUTH".into(),
      order_biz_info: Some(r#"{"credit_agreement_id":"2024010100001"}"#.into()),
      ..TradeOrderInfoSyncBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(synced.trade_no.as_deref(), Some("2024010122001"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.trade.pay")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["out_trade_no"], "ORDER_PAY_1");
  assert_eq!(biz["auth_code"], "28763443825664394");
  assert_eq!(biz["product_code"], "FACE_TO_FACE_PAYMENT");
  assert_eq!(biz["scene"], "bar_code");
  assert_eq!(biz["total_amount"], "8.00");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.trade.order.pay")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[1].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["trade_no"], "2024010122001");
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.trade.orderinfo.sync")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[2].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["biz_type"], "CREDIT_AUTH");
  assert_eq!(biz["out_request_no"], "REQ_1");
}

#[tokio::test]
async fn trade_pay_validation() {
  let node = r#"{"code":"10000","msg":"Success"}"#;
  let (state, _captured) = state_for(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  assert!(
    client
      .trade_pay(&TradePayBiz {
        out_trade_no: String::new(),
        subject: "x".into(),
        total_amount: "1.00".into(),
        auth_code: Some("code".into()),
        ..TradePayBiz::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .trade_pay(&TradePayBiz {
        out_trade_no: "O".into(),
        subject: "x".into(),
        total_amount: "1.00".into(),
        auth_code: None,
        ..TradePayBiz::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .trade_order_pay(&TradeOrderPayBiz {
        trade_no: String::new(),
        ..TradeOrderPayBiz::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .trade_order_info_sync(&TradeOrderInfoSyncBiz {
        out_request_no: "R".into(),
        trade_no: "T".into(),
        biz_type: String::new(),
        order_biz_info: None,
        ..TradeOrderInfoSyncBiz::default()
      })
      .await
      .is_err()
  );
}

#[tokio::test]
async fn trade_customs_declare() {
  let node = r#"{"code":"10000","msg":"Success","trade_no":"2024010122001","alipay_declare_no":"AD2024010100001","pay_code":"PC001","pay_transaction_id":"PT001","total_amount":"8.00","currency":"CNY","ver_dept":"HANGZHOU_ZS","identity_check":"SAME"}"#;
  let (state, captured) = state_for(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let resp = client
    .trade_customs_declare(&TradeCustomsDeclareBiz {
      out_request_no: "CUSTOMS_1".into(),
      trade_no: "2024010122001".into(),
      merchant_customs_code: "MCH_CUSTOMS".into(),
      merchant_customs_name: "测试商户".into(),
      amount: "8.00".into(),
      customs_place: "HANGZHOU_ZS".into(),
      buyer_name: Some("张三".into()),
      ..TradeCustomsDeclareBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.alipay_declare_no.as_deref(), Some("AD2024010100001"));
  assert_eq!(resp.ver_dept.as_deref(), Some("HANGZHOU_ZS"));
  assert_eq!(resp.identity_check.as_deref(), Some("SAME"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.trade.customs.declare")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["out_request_no"], "CUSTOMS_1");
  assert_eq!(biz["merchant_customs_code"], "MCH_CUSTOMS");
  assert_eq!(biz["customs_place"], "HANGZHOU_ZS");
  assert_eq!(biz["buyer_name"], "张三");
}

#[tokio::test]
async fn customs_declare_validation() {
  let node = r#"{"code":"10000","msg":"Success"}"#;
  let (state, _captured) = state_for(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);
  assert!(
    client
      .trade_customs_declare(&TradeCustomsDeclareBiz {
        out_request_no: "CUSTOMS_1".into(),
        trade_no: "T".into(),
        merchant_customs_code: String::new(),
        merchant_customs_name: "name".into(),
        amount: "1.00".into(),
        customs_place: "HANGZHOU_ZS".into(),
        ..TradeCustomsDeclareBiz::default()
      })
      .await
      .is_err()
  );
}

#[tokio::test]
async fn fund_account_query_transfer_order_query_and_refund() {
  let node = r#"{"code":"10000","msg":"Success","available_amount":"100.00","freeze_amount":"0.00"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let account = client
    .fund_account_query(&FundAccountQueryBiz {
      alipay_user_id: "2088100000000001".into(),
      account_type: Some("ACCT_TRANSFER".into()),
      ..FundAccountQueryBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(account.available_amount.as_deref(), Some("100.00"));

  let order_node = r#"{"code":"10000","msg":"Success","order_id":"2024010110007000000000001","out_biz_no":"TRANS_1","status":"SUCCESS","pay_date":"2024-01-01 12:00:00","arrival_time_end":"2024-01-01 12:00:05","order_fee":"0.10"}"#;
  *response_node.lock().unwrap() = order_node.to_string();
  let order = client
    .fund_trans_order_query(&FundTransOrderQueryBiz {
      out_biz_no: Some("TRANS_1".into()),
      order_id: None,
    })
    .await
    .unwrap();
  assert_eq!(order.status.as_deref(), Some("SUCCESS"));
  assert_eq!(order.order_fee.as_deref(), Some("0.10"));

  let refund_node = r#"{"code":"10000","msg":"Success","refund_order_id":"2024010110007000000000002","order_id":"2024010110007000000000001","out_request_no":"REFUND_1","status":"SUCCESS","refund_amount":"2.00","refund_date":"2024-01-02 12:00:00"}"#;
  *response_node.lock().unwrap() = refund_node.to_string();
  let refund = client
    .fund_trans_refund(&FundTransRefundBiz {
      order_id: "2024010110007000000000001".into(),
      out_request_no: "REFUND_1".into(),
      refund_amount: "2.00".into(),
      remark: Some("退回".into()),
      ..FundTransRefundBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(
    refund.refund_order_id.as_deref(),
    Some("2024010110007000000000002")
  );
  assert_eq!(refund.status.as_deref(), Some("SUCCESS"));

  let bind_node = r#"{"code":"10000","msg":"Success","bind":"true"}"#;
  *response_node.lock().unwrap() = bind_node.to_string();
  let bind = client
    .fund_trans_payee_bind_query(&FundTransPayeeBindQueryBiz {
      identity: "2088100000000001".into(),
      identity_type: "ALIPAY_USER_ID".into(),
      ..FundTransPayeeBindQueryBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(bind.bind.as_deref(), Some("true"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.fund.account.query")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["alipay_user_id"], "2088100000000001");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.fund.trans.order.query")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.fund.trans.refund")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[2].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["refund_amount"], "2.00");
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("alipay.fund.trans.payee.bind.query")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[3].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["identity_type"], "ALIPAY_USER_ID");
}

#[tokio::test]
async fn fund_auth_freeze_voucher_unfreeze_query_cancel() {
  let freeze_node = r#"{"code":"10000","msg":"Success","auth_no":"2024010110002000000000001","out_order_no":"AUTH_ORDER_1","operation_id":"OP_1","out_request_no":"REQ_1","amount":"10.00","status":"SUCCESS","payer_user_id":"2088100000000001","payer_logon_id":"buyer***@example.com","gmt_trans":"2024-01-01 12:00:00"}"#;
  let (state, captured) = state_for(freeze_node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let frozen = client
    .fund_auth_order_freeze(&FundAuthOrderFreezeBiz {
      auth_code: "28763443825664394".into(),
      auth_code_type: "bar_code".into(),
      out_order_no: "AUTH_ORDER_1".into(),
      out_request_no: "REQ_1".into(),
      order_title: "预授权冻结".into(),
      amount: "10.00".into(),
      product_code: Some("PRE_AUTH_ONLINE".into()),
      ..FundAuthOrderFreezeBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(frozen.auth_no.as_deref(), Some("2024010110002000000000001"));
  assert_eq!(frozen.status.as_deref(), Some("SUCCESS"));

  let voucher_node = r#"{"code":"10000","msg":"Success","out_order_no":"AUTH_ORDER_2","out_request_no":"REQ_2","code_type":"qr_code","code_value":"https://qr.alipay.com/abc","code_url":"https://qr.alipay.com/abc"}"#;
  *response_node.lock().unwrap() = voucher_node.to_string();
  let voucher = client
    .fund_auth_order_voucher_create(&FundAuthOrderVoucherCreateBiz {
      out_order_no: "AUTH_ORDER_2".into(),
      out_request_no: "REQ_2".into(),
      order_title: "预授权发码".into(),
      amount: "10.00".into(),
      product_code: "PRE_AUTH_ONLINE".into(),
      ..FundAuthOrderVoucherCreateBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(voucher.code_type.as_deref(), Some("qr_code"));
  assert_eq!(voucher.code_url.as_deref(), Some("https://qr.alipay.com/abc"));

  let unfreeze_node = r#"{"code":"10000","msg":"Success","auth_no":"2024010110002000000000001","out_order_no":"AUTH_ORDER_1","operation_id":"OP_2","out_request_no":"REQ_2","amount":"10.00","status":"SUCCESS","gmt_trans":"2024-01-01 12:05:00","credit_amount":"0.00","fund_amount":"10.00"}"#;
  *response_node.lock().unwrap() = unfreeze_node.to_string();
  let unfrozen = client
    .fund_auth_order_unfreeze(&FundAuthOrderUnfreezeBiz {
      auth_no: "2024010110002000000000001".into(),
      out_request_no: "REQ_2".into(),
      amount: "10.00".into(),
      remark: "解冻".into(),
      ..FundAuthOrderUnfreezeBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(unfrozen.operation_id.as_deref(), Some("OP_2"));
  assert_eq!(unfrozen.fund_amount.as_deref(), Some("10.00"));

  let query_node = r#"{"code":"10000","msg":"Success","auth_no":"2024010110002000000000001","out_order_no":"AUTH_ORDER_1","order_status":"AUTHORIZED","total_freeze_amount":"10.00","rest_amount":"10.00","total_pay_amount":"0.00","order_title":"预授权冻结","operation_id":"OP_1","out_request_no":"REQ_1","amount":"10.00","operation_type":"FREEZE","status":"SUCCESS"}"#;
  *response_node.lock().unwrap() = query_node.to_string();
  let detail = client
    .fund_auth_operation_detail_query(&FundAuthOperationDetailQueryBiz {
      auth_no: Some("2024010110002000000000001".into()),
      ..FundAuthOperationDetailQueryBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(detail.order_status.as_deref(), Some("AUTHORIZED"));
  assert_eq!(detail.rest_amount.as_deref(), Some("10.00"));
  assert_eq!(detail.operation_type.as_deref(), Some("FREEZE"));

  let cancel_node = r#"{"code":"10000","msg":"Success","auth_no":"2024010110002000000000001","out_order_no":"AUTH_ORDER_1","operation_id":"OP_1","out_request_no":"REQ_1","action":"close"}"#;
  *response_node.lock().unwrap() = cancel_node.to_string();
  let cancelled = client
    .fund_auth_operation_cancel(&FundAuthOperationCancelBiz {
      auth_no: Some("2024010110002000000000001".into()),
      remark: "撤销".into(),
      ..FundAuthOperationCancelBiz::default()
    })
    .await
    .unwrap();
  assert_eq!(cancelled.action.as_deref(), Some("close"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.fund.auth.order.freeze")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["auth_code"], "28763443825664394");
  assert_eq!(biz["product_code"], "PRE_AUTH_ONLINE");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.fund.auth.order.voucher.create")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.fund.auth.order.unfreeze")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[2].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["auth_no"], "2024010110002000000000001");
  assert_eq!(biz["remark"], "解冻");
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("alipay.fund.auth.operation.detail.query")
  );
  assert_eq!(
    captured[4].get("method").map(String::as_str),
    Some("alipay.fund.auth.operation.cancel")
  );
}

#[tokio::test]
async fn fund_auth_validation() {
  let node = r#"{"code":"10000","msg":"Success"}"#;
  let (state, _captured) = state_for(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  assert!(
    client
      .fund_account_query(&FundAccountQueryBiz {
        alipay_user_id: String::new(),
        account_type: None,
        ..FundAccountQueryBiz::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .fund_trans_order_query(&FundTransOrderQueryBiz {
        out_biz_no: None,
        order_id: None,
      })
      .await
      .is_err()
  );
  assert!(
    client
      .fund_trans_refund(&FundTransRefundBiz {
        order_id: "O".into(),
        out_request_no: String::new(),
        refund_amount: "1.00".into(),
        remark: None,
        ..FundTransRefundBiz::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .fund_auth_order_freeze(&FundAuthOrderFreezeBiz {
        auth_code: String::new(),
        ..FundAuthOrderFreezeBiz::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .fund_auth_order_unfreeze(&FundAuthOrderUnfreezeBiz {
        auth_no: "A".into(),
        out_request_no: "R".into(),
        amount: "1.00".into(),
        remark: String::new(),
        ..FundAuthOrderUnfreezeBiz::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .fund_auth_operation_detail_query(&FundAuthOperationDetailQueryBiz::default())
      .await
      .is_err()
  );
  assert!(
    client
      .fund_auth_operation_cancel(&FundAuthOperationCancelBiz {
        remark: String::new(),
        ..FundAuthOperationCancelBiz::default()
      })
      .await
      .is_err()
  );
}
