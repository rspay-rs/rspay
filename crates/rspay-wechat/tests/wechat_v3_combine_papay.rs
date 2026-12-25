//! End-to-end tests for WeChat Pay API v3 combine transactions, partner
//! (service-provider) transactions and papay scheduled deduction.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
use rspay_wechat::{
  CombineAmount, CombinePayerInfo, CombineSubOrderRequest, CombineTransactionRequest, PapayAmount,
  PapayApplyRequest, PapayDeductSchedule, PapayPreSignRequest, PapayScheduleRequest, PartnerPayer,
  PartnerTransactionRequest, WechatClient, WechatConfig, WxAmount,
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

fn combine_request(scene_payer: bool) -> CombineTransactionRequest {
  CombineTransactionRequest {
    combine_appid: None,
    combine_mchid: None,
    combine_out_trade_no: "COMBINE_001".into(),
    sub_orders: vec![
      CombineSubOrderRequest {
        mchid: "1900000109".into(),
        out_trade_no: "SUB_ORDER_1".into(),
        sub_mchid: None,
        attach: None,
        description: "商品1".into(),
        amount: CombineAmount::cny(100),
        payer: None,
        settle_info: None,
        goods_detail: None,
      },
      CombineSubOrderRequest {
        mchid: "1900000110".into(),
        out_trade_no: "SUB_ORDER_2".into(),
        sub_mchid: Some("1900000111".into()),
        attach: Some("attach".into()),
        description: "商品2".into(),
        amount: CombineAmount::cny(200),
        payer: None,
        settle_info: None,
        goods_detail: None,
      },
    ],
    scene_info: Some(serde_json::json!({ "device_id": "DEVICE_1" })),
    combine_payer_info: if scene_payer {
      Some(CombinePayerInfo {
        openid: Some("o_openid_1".into()),
        sub_openid: None,
      })
    } else {
      None
    },
    time_start: None,
    time_expire: None,
    notify_url: Some("https://merchant.example.com/combine/notify".into()),
    settle_info: None,
  }
}

#[tokio::test]
async fn combine_pay_all_scenes_query_and_close() {
  let (state, captured) = setup(vec![
    (200, r#"{"code_url":"weixin://wxpay/bizpayurl?pr=combine"}"#),
    (200, r#"{"prepay_id":"wx_prepay_combine"}"#),
    (200, r#"{"prepay_id":"wx_prepay_combine_app"}"#),
    (
      200,
      r#"{"h5_url":"https://wx.tenpay.com/cgi-bin/mmpayweb-bin/checkmweb?prepay_id=1"}"#,
    ),
    (
      200,
      r#"{"combine_appid":"wx1234567890abcdef","combine_mchid":"1900000001","combine_out_trade_no":"COMBINE_001","sub_orders":[{"mchid":"1900000109","trade_type":"NATIVE","trade_state":"SUCCESS","transaction_id":"4200000001","out_trade_no":"SUB_ORDER_1","amount":{"total_amount":100,"currency":"CNY","payer_amount":100,"payer_currency":"CNY"}},{"mchid":"1900000110","trade_type":"NATIVE","trade_state":"NOTPAY","out_trade_no":"SUB_ORDER_2"}],"combine_payer_info":{"openid":"o_openid_1"}}"#,
    ),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let native = client.combine_native(&combine_request(false)).await.unwrap();
  assert_eq!(native.code_url, "weixin://wxpay/bizpayurl?pr=combine");

  let jsapi = client.combine_jsapi(&combine_request(true)).await.unwrap();
  assert_eq!(jsapi.prepay_id, "wx_prepay_combine");

  let app = client.combine_app(&combine_request(false)).await.unwrap();
  assert_eq!(app.prepay_id, "wx_prepay_combine_app");

  let h5 = client.combine_h5(&combine_request(false)).await.unwrap();
  assert!(h5.h5_url.contains("prepay_id=1"));

  let query = client.combine_query("COMBINE_001").await.unwrap();
  assert_eq!(query.combine_out_trade_no, "COMBINE_001");
  assert_eq!(query.combine_mchid, MCH_ID);
  assert_eq!(query.sub_orders.len(), 2);
  assert_eq!(query.sub_orders[0].trade_state, "SUCCESS");
  assert_eq!(
    query.sub_orders[0].amount.as_ref().unwrap().payer_amount,
    Some(100)
  );
  assert_eq!(query.sub_orders[1].trade_state, "NOTPAY");
  assert_eq!(
    query.combine_payer_info.as_ref().unwrap().openid.as_deref(),
    Some("o_openid_1")
  );

  client.combine_close("COMBINE_001").await.unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/combine-transactions/native");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["combine_appid"], APP_ID);
  assert_eq!(sent["combine_mchid"], MCH_ID);
  assert_eq!(sent["combine_out_trade_no"], "COMBINE_001");
  assert_eq!(sent["sub_orders"][0]["mchid"], "1900000109");
  assert_eq!(sent["sub_orders"][0]["amount"]["total_amount"], 100);
  assert_eq!(sent["sub_orders"][0]["amount"]["currency"], "CNY");
  assert_eq!(sent["sub_orders"][1]["sub_mchid"], "1900000111");
  assert_eq!(sent["notify_url"], "https://merchant.example.com/combine/notify");
  assert!(sent.get("combine_payer_info").is_none());

  assert_eq!(captured[1].path, "/v3/combine-transactions/jsapi");
  let sent_jsapi: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent_jsapi["combine_payer_info"]["openid"], "o_openid_1");
  assert_eq!(captured[2].path, "/v3/combine-transactions/app");
  assert_eq!(captured[3].path, "/v3/combine-transactions/h5");
  assert_eq!(captured[4].method, "GET");
  assert_eq!(
    captured[4].path,
    "/v3/combine-transactions/out-trade-no/COMBINE_001"
  );
  assert_eq!(captured[5].method, "POST");
  assert_eq!(
    captured[5].path,
    "/v3/combine-transactions/out-trade-no/COMBINE_001/close"
  );
}

#[tokio::test]
async fn combine_validation() {
  let (state, _captured) = setup(vec![(200, "{}")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mut request = combine_request(false);
  request.combine_out_trade_no.clear();
  assert!(client.combine_native(&request).await.is_err());

  let mut request = combine_request(false);
  request.sub_orders.clear();
  assert!(client.combine_native(&request).await.is_err());

  let mut request = combine_request(false);
  request.sub_orders[0].amount.total_amount = 0;
  assert!(client.combine_native(&request).await.is_err());

  // combine_jsapi requires combine_payer_info.
  assert!(client.combine_jsapi(&combine_request(false)).await.is_err());
  assert!(client.combine_query("").await.is_err());
  assert!(client.combine_close(" ").await.is_err());
}

fn partner_request() -> PartnerTransactionRequest {
  PartnerTransactionRequest {
    sp_appid: None,
    sp_mchid: None,
    sub_mchid: "1900000109".into(),
    sub_appid: None,
    description: "服务商测试商品".into(),
    out_trade_no: "PARTNER_001".into(),
    time_expire: Some("2025-01-01T00:00:00+08:00".into()),
    attach: None,
    notify_url: Some("https://merchant.example.com/partner/notify".into()),
    goods_tag: None,
    settle_info: None,
    amount: WxAmount::cny(1),
    payer: Some(PartnerPayer {
      sp_openid: Some("o_sp_openid".into()),
      sub_openid: None,
    }),
    detail: None,
    scene_info: None,
  }
}

#[tokio::test]
async fn partner_pay_query_and_close() {
  let (state, captured) = setup(vec![
    (200, r#"{"code_url":"weixin://wxpay/bizpayurl?pr=partner"}"#),
    (200, r#"{"prepay_id":"wx_prepay_partner"}"#),
    (200, r#"{"prepay_id":"wx_prepay_partner_app"}"#),
    (200, r#"{"h5_url":"https://wx.tenpay.com/partner"}"#),
    (
      200,
      r#"{"sp_appid":"wx1234567890abcdef","sp_mchid":"1900000001","sub_mchid":"1900000109","out_trade_no":"PARTNER_001","transaction_id":"4200000002","trade_type":"JSAPI","trade_state":"SUCCESS","trade_state_desc":"支付成功","payer":{"sp_openid":"o_sp_openid"},"amount":{"total":1,"payer_total":1,"currency":"CNY","payer_currency":"CNY"}}"#,
    ),
    (
      200,
      r#"{"sp_appid":"wx1234567890abcdef","sp_mchid":"1900000001","sub_mchid":"1900000109","out_trade_no":"PARTNER_001","trade_state":"NOTPAY"}"#,
    ),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let native = client.partner_native(&partner_request()).await.unwrap();
  assert_eq!(native.code_url, "weixin://wxpay/bizpayurl?pr=partner");
  let jsapi = client.partner_jsapi(&partner_request()).await.unwrap();
  assert_eq!(jsapi.prepay_id, "wx_prepay_partner");
  let app = client.partner_app(&partner_request()).await.unwrap();
  assert_eq!(app.prepay_id, "wx_prepay_partner_app");
  let h5 = client.partner_h5(&partner_request()).await.unwrap();
  assert_eq!(h5.h5_url, "https://wx.tenpay.com/partner");

  let by_id = client
    .partner_query_by_transaction_id("4200000002", "1900000109")
    .await
    .unwrap();
  assert_eq!(by_id.trade_state, "SUCCESS");
  assert_eq!(by_id.sub_mchid, "1900000109");
  assert_eq!(by_id.amount.as_ref().unwrap().total, 1);
  assert_eq!(
    by_id.payer.as_ref().unwrap().sp_openid.as_deref(),
    Some("o_sp_openid")
  );

  let by_no = client
    .partner_query_by_out_trade_no("PARTNER_001", "1900000109")
    .await
    .unwrap();
  assert_eq!(by_no.trade_state, "NOTPAY");

  client.partner_close("PARTNER_001", "1900000109").await.unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/v3/pay/partner/transactions/native");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["sp_appid"], APP_ID);
  assert_eq!(sent["sp_mchid"], MCH_ID);
  assert_eq!(sent["sub_mchid"], "1900000109");
  assert_eq!(sent["amount"]["total"], 1);
  assert_eq!(captured[1].path, "/v3/pay/partner/transactions/jsapi");
  let sent_jsapi: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent_jsapi["payer"]["sp_openid"], "o_sp_openid");
  assert_eq!(captured[2].path, "/v3/pay/partner/transactions/app");
  assert_eq!(captured[3].path, "/v3/pay/partner/transactions/h5");
  assert_eq!(
    captured[4].path,
    "/v3/pay/partner/transactions/id/4200000002?sp_mchid=1900000001&sub_mchid=1900000109"
  );
  assert_eq!(
    captured[5].path,
    "/v3/pay/partner/transactions/out-trade-no/PARTNER_001?sp_mchid=1900000001&sub_mchid=1900000109"
  );
  assert_eq!(captured[6].method, "POST");
  assert_eq!(
    captured[6].path,
    "/v3/pay/partner/transactions/out-trade-no/PARTNER_001/close"
  );
  let close_body: serde_json::Value = serde_json::from_str(&captured[6].body).unwrap();
  assert_eq!(close_body["sp_mchid"], MCH_ID);
  assert_eq!(close_body["sub_mchid"], "1900000109");
}

#[tokio::test]
async fn partner_validation() {
  let (state, _captured) = setup(vec![(200, "{}")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mut request = partner_request();
  request.sub_mchid.clear();
  assert!(client.partner_native(&request).await.is_err());

  let mut request = partner_request();
  request.payer = None;
  assert!(client.partner_jsapi(&request).await.is_err());

  let mut request = partner_request();
  request.amount.total = 0;
  assert!(client.partner_native(&request).await.is_err());
  assert!(client.partner_query_by_transaction_id("TX", "").await.is_err());
  assert!(client.partner_close("PARTNER_001", "").await.is_err());
}

fn pre_sign_request(openid: Option<&str>) -> PapayPreSignRequest {
  PapayPreSignRequest {
    appid: None,
    openid: openid.map(str::to_string),
    plan_id: 12535,
    out_contract_code: "wxwtdk20200910100000".into(),
    contract_display_account: "微信代扣用户A".into(),
    contract_notify_url: "https://merchant.example.com/papay/notify".into(),
    out_user_code: Some("user_a".into()),
    deduct_schedule: Some(PapayDeductSchedule {
      estimated_deduct_date: "2025-01-01".into(),
      estimated_deduct_amount: PapayAmount {
        total: 100,
        currency: Some("CNY".into()),
      },
      description: "每月会员费".into(),
    }),
    jump_control: None,
  }
}

#[tokio::test]
async fn papay_pre_sign_and_contract_lifecycle() {
  let contract = r#"{"mchid":"1900000001","contract_id":"WXCONTRACT_1","appid":"wx1234567890abcdef","plan_id":12535,"out_contract_code":"wxwtdk20200910100000","contract_display_account":"微信代扣用户A","contract_state":"SIGNED","contract_signed_time":"2025-01-01T12:00:00+08:00","contract_expired_time":"2026-01-01T12:00:00+08:00","openid":"o_openid_1","out_user_code":"user_a","deduct_schedule":{"estimated_deduct_date":"2025-01-01","estimated_deduct_amount":{"total":100,"currency":"CNY"},"schedule_state":"SCHEDULED","scheduled_amount":{"total":100,"currency":"CNY"}}}"#;
  let terminated = r#"{"mchid":"1900000001","contract_id":"WXCONTRACT_1","appid":"wx1234567890abcdef","plan_id":12535,"out_contract_code":"wxwtdk20200910100000","contract_display_account":"微信代扣用户A","contract_state":"TERMINATED","openid":"o_openid_1","contract_terminate_info":{"contract_termination_mode":"MCH_API_TERMINATE","contract_terminated_time":"2025-02-01T12:00:00+08:00","contract_termination_remark":"用户主动解约"}}"#;
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"pre_entrustweb_id":"PRE-1","redirect_appid":"wx_sign_app","redirect_path":"pages/papay/index"}"#,
    ),
    (
      200,
      r#"{"redirect_url":"https://www.xxx.com?pre_entrust_id=wx12334"}"#,
    ),
    (
      200,
      r#"{"pre_entrustweb_id":"PRE-2","miniprogram_username":"gh_abc","miniprogram_path":"pages/papay/index"}"#,
    ),
    (
      200,
      r#"{"redirect_url":"https://wx.tenpay.com/h5entrust?pre_entrust_id=wx12334"}"#,
    ),
    (200, contract),
    (200, terminated),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mini = client
    .papay_pre_sign_mini_program(&pre_sign_request(Some("o_openid_1")))
    .await
    .unwrap();
  assert_eq!(mini.pre_entrustweb_id, "PRE-1");
  assert_eq!(mini.redirect_appid, "wx_sign_app");

  let jsapi = client
    .papay_pre_sign_jsapi(&pre_sign_request(Some("o_openid_1")))
    .await
    .unwrap();
  assert_eq!(jsapi.redirect_url, "https://www.xxx.com?pre_entrust_id=wx12334");

  let app = client.papay_pre_sign_app(&pre_sign_request(None)).await.unwrap();
  assert_eq!(app.pre_entrustweb_id, "PRE-2");
  assert_eq!(app.miniprogram_username, "gh_abc");

  let h5 = client.papay_pre_sign_h5(&pre_sign_request(None)).await.unwrap();
  assert_eq!(
    h5.redirect_url,
    "https://wx.tenpay.com/h5entrust?pre_entrust_id=wx12334"
  );

  let queried = client
    .papay_contract_query(12535, "wxwtdk20200910100000")
    .await
    .unwrap();
  assert_eq!(queried.contract_id, "WXCONTRACT_1");
  assert_eq!(queried.contract_state, "SIGNED");
  assert_eq!(queried.plan_id, 12535);
  assert_eq!(
    queried.deduct_schedule.as_ref().unwrap().schedule_state,
    "SCHEDULED"
  );
  assert_eq!(
    queried
      .deduct_schedule
      .as_ref()
      .unwrap()
      .scheduled_amount
      .as_ref()
      .unwrap()
      .total,
    100
  );

  let terminated = client
    .papay_contract_terminate(12535, "wxwtdk20200910100000", "用户主动解约")
    .await
    .unwrap();
  assert_eq!(terminated.contract_state, "TERMINATED");
  let info = terminated.contract_terminate_info.as_ref().unwrap();
  assert_eq!(info.contract_termination_mode, "MCH_API_TERMINATE");
  assert_eq!(info.contract_termination_remark.as_deref(), Some("用户主动解约"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].path,
    "/v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/mini-program"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["appid"], APP_ID);
  assert_eq!(sent["openid"], "o_openid_1");
  assert_eq!(sent["plan_id"], 12535);
  assert_eq!(sent["out_contract_code"], "wxwtdk20200910100000");
  assert_eq!(sent["out_user_code"], "user_a");
  assert_eq!(sent["deduct_schedule"]["estimated_deduct_date"], "2025-01-01");
  assert_eq!(sent["deduct_schedule"]["estimated_deduct_amount"]["total"], 100);
  assert_eq!(
    sent["deduct_schedule"]["estimated_deduct_amount"]["currency"],
    "CNY"
  );
  assert_eq!(sent["deduct_schedule"]["description"], "每月会员费");

  assert_eq!(
    captured[1].path,
    "/v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/jsapi"
  );
  assert_eq!(
    captured[2].path,
    "/v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/app"
  );
  let sent_app: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert!(sent_app.get("openid").is_none());
  assert_eq!(
    captured[3].path,
    "/v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/h5"
  );
  assert_eq!(captured[4].method, "GET");
  assert_eq!(
    captured[4].path,
    "/v3/papay/sign/contracts/plan-id/12535/out-contract-code/wxwtdk20200910100000"
  );
  assert_eq!(captured[5].method, "POST");
  assert_eq!(
    captured[5].path,
    "/v3/papay/sign/contracts/plan-id/12535/out-contract-code/wxwtdk20200910100000/terminate"
  );
  let terminate_body: serde_json::Value = serde_json::from_str(&captured[5].body).unwrap();
  assert_eq!(terminate_body["contract_termination_remark"], "用户主动解约");
}

#[tokio::test]
async fn papay_schedule_and_apply() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"schedule_state":"SCHEDULED","deduct_start_date":"2025-01-01","deduct_end_date":"2025-01-02","scheduled_amount":{"total":100,"currency":"CNY"}}"#,
    ),
    (
      200,
      r#"{"schedule_state":"PAID","deduct_start_date":"2025-01-01","deduct_end_date":"2025-01-02","scheduled_amount":{"total":100,"currency":"CNY"},"deduct_amount":{"total":100,"currency":"CNY"},"deduct_date":"2025-01-01"}"#,
    ),
    (
      200,
      r#"{"out_trade_no":"PAPAY_ORDER_1","amount":{"total":100,"currency":"CNY"}}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let scheduled = client
    .papay_schedule(
      "WXCONTRACT_1",
      &PapayScheduleRequest {
        appid: None,
        schedule_amount: PapayAmount {
          total: 100,
          currency: Some("CNY".into()),
        },
      },
    )
    .await
    .unwrap();
  assert_eq!(scheduled.schedule_state, "SCHEDULED");
  assert_eq!(scheduled.deduct_start_date.as_deref(), Some("2025-01-01"));

  let queried = client.papay_schedule_query("WXCONTRACT_1").await.unwrap();
  assert_eq!(queried.schedule_state, "PAID");
  assert_eq!(queried.deduct_amount.as_ref().unwrap().total, 100);
  assert_eq!(queried.deduct_date.as_deref(), Some("2025-01-01"));

  let applied = client
    .papay_apply(&PapayApplyRequest {
      appid: None,
      out_trade_no: "PAPAY_ORDER_1".into(),
      description: "每月会员费".into(),
      transaction_notify_url: "https://merchant.example.com/papay/pay-notify".into(),
      contract_id: "WXCONTRACT_1".into(),
      amount: PapayAmount {
        total: 100,
        currency: Some("CNY".into()),
      },
      goods_tag: None,
      attach: Some("attach".into()),
    })
    .await
    .unwrap();
  assert_eq!(applied.out_trade_no, "PAPAY_ORDER_1");
  assert_eq!(applied.amount.as_ref().unwrap().total, 100);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(
    captured[0].path,
    "/v3/papay/pay/schedules/contract-id/WXCONTRACT_1/schedule"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["appid"], APP_ID);
  assert_eq!(sent["schedule_amount"]["total"], 100);
  assert_eq!(captured[1].method, "GET");
  assert_eq!(
    captured[1].path,
    "/v3/papay/pay/schedules/contract-id/WXCONTRACT_1"
  );
  assert_eq!(captured[2].method, "POST");
  assert_eq!(captured[2].path, "/v3/papay/pay/transactions/apply");
  let apply_body: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(apply_body["appid"], APP_ID);
  assert_eq!(apply_body["out_trade_no"], "PAPAY_ORDER_1");
  assert_eq!(apply_body["contract_id"], "WXCONTRACT_1");
  assert_eq!(apply_body["amount"]["total"], 100);
  assert_eq!(
    apply_body["transaction_notify_url"],
    "https://merchant.example.com/papay/pay-notify"
  );
}

#[tokio::test]
async fn papay_validation() {
  let (state, _captured) = setup(vec![(200, "{}")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // JSAPI / mini-program require openid.
  assert!(
    client
      .papay_pre_sign_jsapi(&pre_sign_request(None))
      .await
      .is_err()
  );
  assert!(
    client
      .papay_pre_sign_mini_program(&pre_sign_request(None))
      .await
      .is_err()
  );
  let mut invalid = pre_sign_request(Some("o_openid_1"));
  invalid.plan_id = 0;
  assert!(client.papay_pre_sign_app(&invalid).await.is_err());
  let mut invalid = pre_sign_request(Some("o_openid_1"));
  invalid.contract_notify_url.clear();
  assert!(client.papay_pre_sign_h5(&invalid).await.is_err());

  assert!(client.papay_contract_query(0, "code").await.is_err());
  assert!(client.papay_contract_query(12535, "").await.is_err());
  assert!(client.papay_contract_terminate(12535, "code", " ").await.is_err());
  assert!(
    client
      .papay_schedule(
        "C1",
        &PapayScheduleRequest {
          appid: None,
          schedule_amount: PapayAmount {
            total: 0,
            currency: None
          }
        }
      )
      .await
      .is_err()
  );
  assert!(client.papay_schedule_query("").await.is_err());
  assert!(
    client
      .papay_apply(&PapayApplyRequest {
        out_trade_no: "ORDER".into(),
        description: "desc".into(),
        transaction_notify_url: "https://example.com/notify".into(),
        contract_id: String::new(),
        amount: PapayAmount {
          total: 1,
          currency: None
        },
        ..PapayApplyRequest::default()
      })
      .await
      .is_err()
  );
}
