//! End-to-end tests for WeChat Pay API v3 ecommerce (电商收付通) APIs.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
use rspay_wechat::{
  EcommerceApplyRequest, EcommerceBalanceWithdrawRequest, EcommerceProfitShareFinishRequest,
  EcommerceProfitShareRequest, EcommerceProfitShareReturnRequest, EcommerceReceiverRequest,
  EcommerceReceiverRequest2, EcommerceRefundRequest, EcommerceSubsidiesCancelRequest,
  EcommerceSubsidiesRequest, EcommerceSubsidiesReturnRequest, EcommerceWithdrawRequest, WechatClient,
  WechatConfig,
};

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
  responses: Arc<Mutex<Vec<(u16, String)>>>,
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
  let (status, response_body) = {
    let mut responses = state.responses.lock().unwrap();
    if responses.len() > 1 {
      responses.remove(0)
    } else {
      responses.first().cloned().unwrap_or((200, "{}".to_string()))
    }
  };
  let timestamp = "1700000000";
  let nonce = "mocknonce";
  let message = format!("{timestamp}\n{nonce}\n{response_body}\n");
  let signature = state
    .platform_signer
    .sign(HashAlgorithm::Sha256, message.as_bytes())
    .unwrap();
  Response::builder()
    .status(StatusCode::from_u16(status).unwrap())
    .header_str("content-type", "application/json")
    .header_str("Wechatpay-Timestamp", timestamp)
    .header_str("Wechatpay-Nonce", nonce)
    .header_str("Wechatpay-Signature", signature)
    .header_str("Wechatpay-Serial", PLATFORM_SERIAL)
    .header_str("Wechatpay-Signature-Type", "WECHATPAY2-SHA256-RSA2048")
    .body(desirable::Body::from(response_body))
    .unwrap()
}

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
  let mut app = Router::new().with_state(state);
  app.fallback(mock_api);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn setup(responses: Vec<(u16, &str)>) -> (MockState, Captured) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let state = MockState {
    captured: captured.clone(),
    merchant_verifier: RsaVerifier::from_pem(MERCHANT_PUBLIC).unwrap(),
    platform_signer: RsaSigner::from_pem(PLATFORM_PRIVATE).unwrap(),
    responses: Arc::new(Mutex::new(
      responses
        .into_iter()
        .map(|(status, body)| (status, body.to_string()))
        .collect(),
    )),
  };
  (state, captured)
}

fn client_for(base_url: &str) -> WechatClient {
  let config = WechatConfig::new(MCH_ID, APP_ID, SERIAL_NO, API_V3_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .base_url(base_url)
    .with_platform_key(PLATFORM_SERIAL, PLATFORM_PUBLIC)
    .unwrap();
  WechatClient::new(config).unwrap()
}

#[tokio::test]
async fn ecommerce_apply_and_status_queries() {
  let status = r#"{"applyment_state":"NEED_SIGN","applyment_state_desc":"待签约","sign_state":"UNSIGNED","sign_url":"https://pay.weixin.qq.com/sign","sub_mchid":"1900000109","account_validation":{"account_name":"测试商户","account_no":"123456","pay_amount":0,"destination_account_number":"6222000000000000","destination_account_name":"测试商户","destination_account_bank":"工商银行","city":"深圳","remark":"","deadline":"2025-01-01"},"audit_detail":[{"param_name":"id_card_name","reject_reason":"证件姓名不匹配"}],"out_request_no":"APPLY_1","applyment_id":1001}"#;
  let (state, captured) = setup(vec![
    (200, r#"{"applyment_id":1001,"out_request_no":"APPLY_1"}"#),
    (200, status),
    (200, status),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let applied = client
    .ecommerce_apply(&EcommerceApplyRequest {
      out_request_no: "APPLY_1".into(),
      organization_type: "2401".into(),
      need_account_info: Some(true),
      merchant_shortname: Some("测试商户".into()),
      business_license_info: Some(
        serde_json::json!({ "license_copy": "media_id_1", "license_number": "91440300MA5XXXXX" }),
      ),
      admin_info: Some(serde_json::json!({ "id_card_info": { "id_card_name": "张三" } })),
      ..EcommerceApplyRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(applied.applyment_id, 1001);
  assert_eq!(applied.out_request_no, "APPLY_1");

  let by_id = client.ecommerce_apply_status_by_id(1001).await.unwrap();
  assert_eq!(by_id.applyment_state, "NEED_SIGN");
  assert_eq!(by_id.sub_mchid, "1900000109");
  assert_eq!(by_id.sign_url, "https://pay.weixin.qq.com/sign");
  assert_eq!(
    by_id
      .account_validation
      .as_ref()
      .unwrap()
      .destination_account_bank,
    "工商银行"
  );
  assert_eq!(by_id.audit_detail.len(), 1);
  assert_eq!(by_id.audit_detail[0].param_name, "id_card_name");

  let by_no = client
    .ecommerce_apply_status_by_out_request_no("APPLY_1")
    .await
    .unwrap();
  assert_eq!(by_no.applyment_id, 1001);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/ecommerce/applyments/");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["out_request_no"], "APPLY_1");
  assert_eq!(sent["organization_type"], "2401");
  assert_eq!(sent["need_account_info"], true);
  assert_eq!(
    sent["business_license_info"]["license_number"],
    "91440300MA5XXXXX"
  );
  assert_eq!(captured[1].method, "GET");
  assert_eq!(captured[1].path, "/v3/ecommerce/applyments/1001");
  assert_eq!(
    captured[2].path,
    "/v3/ecommerce/applyments/out-request-no/APPLY_1"
  );
}

#[tokio::test]
async fn ecommerce_profit_share_full_flow() {
  let share = r#"{"sub_mchid":"1900000109","transaction_id":"4200000001","out_order_no":"PS_1","order_id":"3008450740201411110007820472","status":"PROCESSING","receivers":[{"amount":10,"description":"分账给商户","type":"MERCHANT_ID","receiver_account":"1900000110","receiver_mchid":"1900000110","result":"PENDING","detail_id":"D1","finish_time":"2024-01-01T12:00:00+08:00"}]}"#;
  let returned = r#"{"sub_mchid":"1900000109","order_id":"3008450740201411110007820472","out_order_no":"PS_1","out_return_no":"RET_1","return_no":"50000000382019052709732678859","return_mchid":"1900000110","amount":5,"result":"SUCCESS","finish_time":"2024-01-01T13:00:00+08:00"}"#;
  let (state, captured) = setup(vec![
    (200, share),
    (200, share),
    (200, returned),
    (200, returned),
    (
      200,
      r#"{"sub_mchid":"1900000109","transaction_id":"4200000001","out_order_no":"PS_FINISH","order_id":"3008450740201411110007820473"}"#,
    ),
    (200, r#"{"transaction_id":"4200000001","unsplit_amount":100}"#),
    (200, r#"{"type":"MERCHANT_ID","receiver_account":"1900000110"}"#),
    (200, r#"{"type":"MERCHANT_ID","receiver_account":"1900000110"}"#),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let shared = client
    .ecommerce_profit_share(&EcommerceProfitShareRequest {
      sub_mchid: "1900000109".into(),
      transaction_id: "4200000001".into(),
      out_order_no: "PS_1".into(),
      receivers: vec![EcommerceReceiverRequest {
        receiver_type: "MERCHANT_ID".into(),
        receiver_account: "1900000110".into(),
        description: "分账给商户".into(),
        amount: 10,
      }],
      unfreeze_unsplit: Some(false),
    })
    .await
    .unwrap();
  assert_eq!(shared.status, "PROCESSING");
  assert_eq!(shared.receivers[0].receiver_mchid, "1900000110");
  assert_eq!(shared.receivers[0].result, "PENDING");

  let queried = client
    .ecommerce_profit_share_query("1900000109", "4200000001", "PS_1")
    .await
    .unwrap();
  assert_eq!(queried.order_id, "3008450740201411110007820472");

  let return_resp = client
    .ecommerce_profit_share_return(&EcommerceProfitShareReturnRequest {
      sub_mchid: "1900000109".into(),
      order_id: "3008450740201411110007820472".into(),
      out_order_no: "PS_1".into(),
      out_return_no: "RET_1".into(),
      return_mchid: "1900000110".into(),
      amount: 5,
      description: "分账回退".into(),
    })
    .await
    .unwrap();
  assert_eq!(return_resp.result, "SUCCESS");
  assert_eq!(return_resp.return_no, "50000000382019052709732678859");

  let return_queried = client
    .ecommerce_profit_share_return_query("1900000109", "RET_1", "PS_1")
    .await
    .unwrap();
  assert_eq!(return_queried.amount, 5);

  let finished = client
    .ecommerce_profit_share_finish(&EcommerceProfitShareFinishRequest {
      sub_mchid: "1900000109".into(),
      transaction_id: "4200000001".into(),
      out_order_no: "PS_FINISH".into(),
      description: Some("完结分账".into()),
    })
    .await
    .unwrap();
  assert_eq!(finished.order_id, "3008450740201411110007820473");

  let unsplit = client.ecommerce_unsplit_amount("4200000001").await.unwrap();
  assert_eq!(unsplit.unsplit_amount, 100);

  let receiver = EcommerceReceiverRequest2 {
    sub_mchid: "1900000109".into(),
    receiver_type: "MERCHANT_ID".into(),
    receiver_account: "1900000110".into(),
    receiver_name: None,
    relation_type: Some("PARTNER".into()),
  };
  let added = client.ecommerce_receiver_add(&receiver).await.unwrap();
  assert_eq!(added.receiver_account, "1900000110");
  let deleted = client.ecommerce_receiver_delete(&receiver).await.unwrap();
  assert_eq!(deleted.receiver_type, "MERCHANT_ID");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/v3/ecommerce/profitsharing/orders");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["sub_mchid"], "1900000109");
  assert_eq!(sent["receivers"][0]["receiver_account"], "1900000110");
  assert_eq!(sent["receivers"][0]["amount"], 10);
  assert_eq!(sent["unfreeze_unsplit"], false);
  assert_eq!(
    captured[1].path,
    "/v3/ecommerce/profitsharing/orders?sub_mchid=1900000109&transaction_id=4200000001&out_order_no=PS_1"
  );
  assert_eq!(captured[2].path, "/v3/ecommerce/profitsharing/returnorders");
  let sent: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(sent["out_return_no"], "RET_1");
  assert_eq!(sent["return_mchid"], "1900000110");
  assert_eq!(
    captured[3].path,
    "/v3/ecommerce/profitsharing/returnorders?sub_mchid=1900000109&out_return_no=RET_1&out_order_no=PS_1"
  );
  assert_eq!(captured[4].path, "/v3/ecommerce/profitsharing/finish-order");
  assert_eq!(
    captured[5].path,
    "/v3/ecommerce/profitsharing/orders/4200000001/amounts"
  );
  assert_eq!(captured[6].path, "/v3/ecommerce/profitsharing/receivers/add");
  let sent: serde_json::Value = serde_json::from_str(&captured[6].body).unwrap();
  assert_eq!(sent["relation_type"], "PARTNER");
  assert_eq!(captured[7].path, "/v3/ecommerce/profitsharing/receivers/delete");
}

#[tokio::test]
async fn ecommerce_subsidies_create_return_cancel() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"sub_mchid":"1900000109","transaction_id":"4200000001","subsidy_id":"SUBSIDY_1","description":"补差","amount":100,"result":"SUCCESS","success_time":"2024-01-01T12:00:00+08:00"}"#,
    ),
    (
      200,
      r#"{"sub_mchid":"1900000109","transaction_id":"4200000001","subsidy_refund_id":"SR_1","refund_id":"REFUND_1","out_order_no":"SUB_RET_1","amount":50,"description":"补差回退","result":"SUCCESS","success_time":"2024-01-01T13:00:00+08:00"}"#,
    ),
    (
      200,
      r#"{"sub_mchid":"1900000109","transaction_id":"4200000001","result":"SUCCESS","description":"取消补差"}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .ecommerce_subsidies(&EcommerceSubsidiesRequest {
      sub_mchid: "1900000109".into(),
      transaction_id: "4200000001".into(),
      out_order_no: "SUB_1".into(),
      amount: 100,
      description: "补差".into(),
    })
    .await
    .unwrap();
  assert_eq!(created.subsidy_id, "SUBSIDY_1");
  assert_eq!(created.amount, 100);

  let returned = client
    .ecommerce_subsidies_return(&EcommerceSubsidiesReturnRequest {
      sub_mchid: "1900000109".into(),
      transaction_id: "4200000001".into(),
      out_order_no: "SUB_RET_1".into(),
      amount: 50,
      description: "补差回退".into(),
    })
    .await
    .unwrap();
  assert_eq!(returned.subsidy_refund_id, "SR_1");
  assert_eq!(returned.refund_id, "REFUND_1");

  let cancelled = client
    .ecommerce_subsidies_cancel(&EcommerceSubsidiesCancelRequest {
      sub_mchid: "1900000109".into(),
      transaction_id: "4200000001".into(),
      out_order_no: "SUB_1".into(),
      description: "取消补差".into(),
    })
    .await
    .unwrap();
  assert_eq!(cancelled.result, "SUCCESS");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/v3/ecommerce/subsidies/create");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["out_order_no"], "SUB_1");
  assert_eq!(sent["amount"], 100);
  assert_eq!(captured[1].path, "/v3/ecommerce/subsidies/return");
  assert_eq!(captured[2].path, "/v3/ecommerce/subsidies/cancel");
}

#[tokio::test]
async fn ecommerce_refunds_apply_query_and_advance() {
  let refund = r#"{"refund_id":"REFUND_1","out_refund_no":"OUT_REFUND_1","create_time":"2024-01-01T12:00:00+08:00","refund_account":"AVAILABLE","amount":{"refund":100,"payer_refund":90,"discount_refund":10,"currency":"CNY"},"promotion_detail":[{"promotion_id":"P1","scope":"GLOBAL","type":"COUPON","amount":10,"refund_amount":10}]}"#;
  let refund_query = r#"{"refund_id":"REFUND_1","out_refund_no":"OUT_REFUND_1","transaction_id":"4200000001","out_trade_no":"ORDER_1","channel":"ORIGINAL","user_received_account":"支付用户零钱","success_time":"2024-01-01T12:05:00+08:00","create_time":"2024-01-01T12:00:00+08:00","status":"SUCCESS","funds_account":"AVAILABLE","amount":{"refund":100,"payer_refund":90,"discount_refund":10,"currency":"CNY"}}"#;
  let advance = r#"{"refund_id":"REFUND_1","advance_return_id":"ADV_1","return_amount":50,"payer_mchid":"1900000109","payer_account":"BASIC","payee_mchid":"1900000001","payee_account":"BASIC","result":"SUCCESS","success_time":"2024-01-02T12:00:00+08:00"}"#;
  let (state, captured) = setup(vec![
    (200, refund),
    (200, refund_query),
    (200, refund_query),
    (200, advance),
    (200, advance),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .ecommerce_refund(&EcommerceRefundRequest {
      sub_mchid: "1900000109".into(),
      transaction_id: "4200000001".into(),
      out_refund_no: "OUT_REFUND_1".into(),
      reason: Some("退款".into()),
      notify_url: Some("https://merchant.example.com/refund/notify".into()),
      amount: serde_json::json!({
        "refund": 100,
        "from": [{ "account": "AVAILABLE", "amount": 100 }],
        "currency": "CNY"
      }),
    })
    .await
    .unwrap();
  assert_eq!(created.refund_id, "REFUND_1");
  assert_eq!(created.amount.as_ref().unwrap().refund, 100);
  assert_eq!(created.promotion_detail.len(), 1);

  let by_id = client
    .ecommerce_refund_query_by_id("REFUND_1", "1900000109")
    .await
    .unwrap();
  assert_eq!(by_id.status, "SUCCESS");
  assert_eq!(by_id.out_trade_no, "ORDER_1");
  assert_eq!(by_id.user_received_account, "支付用户零钱");

  let by_no = client
    .ecommerce_refund_query_by_out_refund_no("OUT_REFUND_1", "1900000109")
    .await
    .unwrap();
  assert_eq!(by_no.refund_id, "REFUND_1");

  let advance_resp = client
    .ecommerce_refund_advance("REFUND_1", "1900000109")
    .await
    .unwrap();
  assert_eq!(advance_resp.advance_return_id, "ADV_1");
  assert_eq!(advance_resp.return_amount, 50);

  let advance_query = client
    .ecommerce_refund_advance_query("REFUND_1", "1900000109")
    .await
    .unwrap();
  assert_eq!(advance_query.result, "SUCCESS");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/v3/ecommerce/refunds/apply");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["sub_mchid"], "1900000109");
  assert_eq!(sent["transaction_id"], "4200000001");
  assert_eq!(sent["amount"]["refund"], 100);
  assert_eq!(
    captured[1].path,
    "/v3/ecommerce/refunds/id/REFUND_1?sub_mchid=1900000109"
  );
  assert_eq!(
    captured[2].path,
    "/v3/ecommerce/refunds/out-refund-no/OUT_REFUND_1?sub_mchid=1900000109"
  );
  assert_eq!(captured[3].method, "POST");
  assert_eq!(captured[3].path, "/v3/ecommerce/refunds/REFUND_1/return-advance");
  let sent: serde_json::Value = serde_json::from_str(&captured[3].body).unwrap();
  assert_eq!(sent["sub_mchid"], "1900000109");
  assert_eq!(captured[4].method, "GET");
  assert_eq!(
    captured[4].path,
    "/v3/ecommerce/refunds/REFUND_1/return-advance?sub_mchid=1900000109"
  );
}

#[tokio::test]
async fn ecommerce_balance_income_records_and_withdraw() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"sub_mchid":"1900000109","account_type":"BASIC","available_amount":1000,"pending_amount":50}"#,
    ),
    (
      200,
      r#"{"sub_mchid":"1900000109","account_type":"BASIC","available_amount":900,"pending_amount":0}"#,
    ),
    (200, r#"{"available_amount":5000,"pending_amount":100}"#),
    (200, r#"{"available_amount":4000,"pending_amount":0}"#),
    (
      200,
      r#"{"data":[{"sub_mchid":"1900000109","account_type":"BASIC","income_record_type":"BANK_INCOME","income_record_id":"IR_1","amount":10000,"success_time":"2024-01-01T12:00:00+08:00","bank_name":"工商银行","bank_account_name":"测试公司","bank_account_number":"****1234","recharge_remark":"来账"}],"offset":0,"limit":10,"total_count":1}"#,
    ),
    (
      200,
      r#"{"sub_mchid":"1900000109","withdraw_id":"WD_1","account_type":"BASIC"}"#,
    ),
    (
      200,
      r#"{"sub_mchid":"1900000109","sp_mchid":"1900000001","status":"SUCCESS","withdraw_id":"WD_1","out_request_no":"OUT_WD_1","amount":100,"create_time":"2024-01-01T12:00:00+08:00","update_time":"2024-01-01T12:05:00+08:00","account_type":"BASIC","account_number":"1234","account_bank":"工商银行","bank_name":"工商银行深圳分行"}"#,
    ),
    (
      200,
      r#"{"sub_mchid":"1900000109","sp_mchid":"1900000001","status":"SUCCESS","withdraw_id":"WD_1","out_request_no":"OUT_WD_1","amount":100}"#,
    ),
    (200, r#"{"withdraw_id":"PWD_1","out_request_no":"OUT_PWD_1"}"#),
    (
      200,
      r#"{"status":"CREATE_SUCCESS","withdraw_id":"PWD_1","out_request_no":"OUT_PWD_1","amount":200,"account_type":"BASIC"}"#,
    ),
    (
      200,
      r#"{"status":"CREATE_SUCCESS","withdraw_id":"PWD_1","out_request_no":"OUT_PWD_1","amount":200}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let balance = client
    .ecommerce_balance("1900000109", Some("BASIC"))
    .await
    .unwrap();
  assert_eq!(balance.available_amount, 1000);
  assert_eq!(balance.pending_amount, 50);

  let day_balance = client
    .ecommerce_day_balance("1900000109", "2024-01-01")
    .await
    .unwrap();
  assert_eq!(day_balance.available_amount, 900);

  let merchant_balance = client.merchant_balance("BASIC").await.unwrap();
  assert_eq!(merchant_balance.available_amount, 5000);

  let merchant_day = client.merchant_day_balance("BASIC", "2024-01-01").await.unwrap();
  assert_eq!(merchant_day.available_amount, 4000);

  let records = client
    .ecommerce_income_records("1900000109", "BASIC", Some("BANK_INCOME"), Some(0), Some(10))
    .await
    .unwrap();
  assert_eq!(records.total_count, 1);
  assert_eq!(records.data[0].income_record_id, "IR_1");
  assert_eq!(records.data[0].amount, 10000);

  let withdraw = client
    .ecommerce_balance_withdraw(&EcommerceBalanceWithdrawRequest {
      sub_mchid: "1900000109".into(),
      out_request_no: "OUT_WD_1".into(),
      amount: 100,
      account_type: Some("BASIC".into()),
      remark: Some("提现".into()),
      bank_memo: None,
    })
    .await
    .unwrap();
  assert_eq!(withdraw.withdraw_id, "WD_1");

  let status = client
    .ecommerce_balance_withdraw_query_by_id("WD_1", "1900000109")
    .await
    .unwrap();
  assert_eq!(status.status, "SUCCESS");
  assert_eq!(status.account_number, "1234");

  let status_by_no = client
    .ecommerce_balance_withdraw_query_by_out_request_no("OUT_WD_1", "1900000109")
    .await
    .unwrap();
  assert_eq!(status_by_no.amount, 100);

  let platform = client
    .ecommerce_platform_withdraw(&EcommerceWithdrawRequest {
      out_request_no: "OUT_PWD_1".into(),
      amount: 200,
      account_type: "BASIC".into(),
      remark: Some("平台提现".into()),
      bank_memo: None,
      account_info: None,
    })
    .await
    .unwrap();
  assert_eq!(platform.withdraw_id, "PWD_1");

  let platform_status = client
    .ecommerce_platform_withdraw_query_by_id("PWD_1")
    .await
    .unwrap();
  assert_eq!(platform_status.status, "CREATE_SUCCESS");

  let platform_status_by_no = client
    .ecommerce_platform_withdraw_query_by_out_request_no("OUT_PWD_1")
    .await
    .unwrap();
  assert_eq!(platform_status_by_no.amount, 200);

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].path,
    "/v3/ecommerce/fund/balance/1900000109?account_type=BASIC"
  );
  assert_eq!(
    captured[1].path,
    "/v3/ecommerce/fund/enddaybalance/1900000109?date=2024-01-01"
  );
  assert_eq!(captured[2].path, "/v3/merchant/fund/balance/BASIC");
  assert_eq!(
    captured[3].path,
    "/v3/merchant/fund/dayendbalance/BASIC?date=2024-01-01"
  );
  assert_eq!(
    captured[4].path,
    "/v3/merchantfund/partner/income-records?sub_mchid=1900000109&account_type=BASIC&income_record_type=BANK_INCOME&offset=0&limit=10"
  );
  assert_eq!(captured[5].method, "POST");
  assert_eq!(captured[5].path, "/v3/ecommerce/fund/withdraw");
  let sent: serde_json::Value = serde_json::from_str(&captured[5].body).unwrap();
  assert_eq!(sent["sub_mchid"], "1900000109");
  assert_eq!(sent["amount"], 100);
  assert_eq!(sent["account_type"], "BASIC");
  assert_eq!(
    captured[6].path,
    "/v3/ecommerce/fund/withdraw/WD_1?sub_mchid=1900000109"
  );
  assert_eq!(
    captured[7].path,
    "/v3/ecommerce/fund/withdraw/out-request-no/OUT_WD_1?sub_mchid=1900000109"
  );
  assert_eq!(captured[8].method, "POST");
  assert_eq!(captured[8].path, "/v3/merchant/fund/withdraw");
  let sent: serde_json::Value = serde_json::from_str(&captured[8].body).unwrap();
  assert_eq!(sent["out_request_no"], "OUT_PWD_1");
  assert_eq!(sent["amount"], 200);
  assert_eq!(sent["account_type"], "BASIC");
  assert_eq!(captured[9].path, "/v3/merchant/fund/withdraw/withdraw-id/PWD_1");
  assert_eq!(
    captured[10].path,
    "/v3/merchant/fund/withdraw/out-request-no/OUT_PWD_1"
  );
}

#[tokio::test]
async fn ecommerce_validation() {
  let (state, _captured) = setup(vec![(200, "{}")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(
    client
      .ecommerce_apply(&EcommerceApplyRequest::default())
      .await
      .is_err()
  );
  assert!(client.ecommerce_apply_status_by_id(0).await.is_err());
  assert!(client.ecommerce_apply_status_by_out_request_no("").await.is_err());
  assert!(
    client
      .ecommerce_profit_share(&EcommerceProfitShareRequest::default())
      .await
      .is_err()
  );
  assert!(client.ecommerce_profit_share_query("", "TX", "PS").await.is_err());
  assert!(
    client
      .ecommerce_profit_share_return(&EcommerceProfitShareReturnRequest::default())
      .await
      .is_err()
  );
  assert!(
    client
      .ecommerce_subsidies(&EcommerceSubsidiesRequest {
        sub_mchid: "1900000109".into(),
        transaction_id: "TX".into(),
        out_order_no: "SUB".into(),
        amount: 0,
        description: "x".into(),
      })
      .await
      .is_err()
  );
  assert!(
    client
      .ecommerce_refund(&EcommerceRefundRequest {
        sub_mchid: "1900000109".into(),
        transaction_id: "TX".into(),
        out_refund_no: String::new(),
        ..EcommerceRefundRequest::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .ecommerce_refund_query_by_id("", "1900000109")
      .await
      .is_err()
  );
  assert!(client.ecommerce_refund_advance("R1", "").await.is_err());
  assert!(client.ecommerce_balance("", None).await.is_err());
  assert!(client.ecommerce_day_balance("1900000109", "").await.is_err());
  assert!(client.merchant_balance("").await.is_err());
  assert!(
    client
      .ecommerce_income_records("", "BASIC", None, None, None)
      .await
      .is_err()
  );
  assert!(
    client
      .ecommerce_balance_withdraw(&EcommerceBalanceWithdrawRequest {
        sub_mchid: "1900000109".into(),
        out_request_no: "OUT".into(),
        amount: 0,
        ..EcommerceBalanceWithdrawRequest::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .ecommerce_balance_withdraw_query_by_id("", "1900000109")
      .await
      .is_err()
  );
  assert!(
    client
      .ecommerce_platform_withdraw(&EcommerceWithdrawRequest {
        out_request_no: "OUT".into(),
        amount: 100,
        account_type: String::new(),
        ..EcommerceWithdrawRequest::default()
      })
      .await
      .is_err()
  );
  assert!(client.ecommerce_platform_withdraw_query_by_id("").await.is_err());
  assert!(
    client
      .ecommerce_receiver_add(&EcommerceReceiverRequest2::default())
      .await
      .is_err()
  );
}
