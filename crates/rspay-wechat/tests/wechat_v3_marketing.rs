//! End-to-end tests for WeChat Pay API v3 marketing (营销) APIs: 代金券,
//! 商家券 and 点金计划.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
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
async fn favor_batch_lifecycle() {
  let batch = r#"{"stock_id":"STOCK_1","stock_creator_mchid":"1900000001","stock_name":"满减券","status":"running","create_time":"2024-01-01T12:00:00+08:00","description":"满100减10","stock_use_rule":{"max_coupons":100,"max_amount":100000,"max_amount_by_day":10000,"fixed_normal_coupon":{"coupon_amount":1000,"transaction_minimum":10000},"max_coupons_per_user":1,"coupon_type":"NORMAL","trade_type":["MICROPAY","JSAPI"],"combine_use":false},"available_begin_time":"2024-01-01T00:00:00+08:00","available_end_time":"2024-02-01T00:00:00+08:00","distributed_coupons":10,"no_cash":false,"start_time":"2024-01-01T12:00:00+08:00","singleitem":false,"stock_type":"NORMAL"}"#;
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"stock_id":"STOCK_1","create_time":"2024-01-01T12:00:00+08:00"}"#,
    ),
    (
      200,
      r#"{"stock_id":"STOCK_1","start_time":"2024-01-01T12:00:00+08:00"}"#,
    ),
    (200, r#"{"coupon_id":"COUPON_1"}"#),
    (
      200,
      r#"{"pause_time":"2024-01-02T12:00:00+08:00","stock_id":"STOCK_1"}"#,
    ),
    (
      200,
      r#"{"restart_time":"2024-01-03T12:00:00+08:00","stock_id":"STOCK_1"}"#,
    ),
    (
      200,
      format!(r#"{{"data":[{batch}],"total_count":1,"offset":0,"limit":10}}"#).as_str(),
    ),
    (200, batch),
    (200, batch),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .favor_batch_create(serde_json::json!({
      "stock_name": "满减券",
      "description": "满100减10",
      "stock_use_rule": {
        "max_coupons": 100,
        "max_amount": 100_000,
        "max_amount_by_day": 10000,
        "fixed_normal_coupon": { "coupon_amount": 1000, "transaction_minimum": 10000 },
        "max_coupons_per_user": 1,
        "coupon_type": "NORMAL",
        "trade_type": ["MICROPAY", "JSAPI"],
        "combine_use": false
      },
      "available_begin_time": "2024-01-01T00:00:00+08:00",
      "available_end_time": "2024-02-01T00:00:00+08:00",
      "stock_type": "NORMAL",
      "no_cash": false
    }))
    .await
    .unwrap();
  assert_eq!(created.stock_id, "STOCK_1");

  let started = client.favor_batch_start("STOCK_1", MCH_ID).await.unwrap();
  assert_eq!(started.stock_id, "STOCK_1");

  let granted = client
    .favor_batch_grant(
      "o_openid_1",
      serde_json::json!({
        "stock_id": "STOCK_1",
        "stock_creator_mchid": MCH_ID,
        "out_request_no": "GRANT_1"
      }),
    )
    .await
    .unwrap();
  assert_eq!(granted.coupon_id, "COUPON_1");

  let paused = client.favor_batch_pause("STOCK_1", MCH_ID).await.unwrap();
  assert_eq!(paused.time, "2024-01-02T12:00:00+08:00");
  let restarted = client.favor_batch_restart("STOCK_1", MCH_ID).await.unwrap();
  assert_eq!(restarted.time, "2024-01-03T12:00:00+08:00");

  let listed = client
    .favor_batch_list(&[("offset", "0"), ("limit", "10"), ("status", "running")])
    .await
    .unwrap();
  assert_eq!(listed.total_count, 1);
  assert_eq!(listed.data[0].stock_id, "STOCK_1");
  assert_eq!(
    listed.data[0]
      .stock_use_rule
      .as_ref()
      .unwrap()
      .fixed_normal_coupon
      .as_ref()
      .unwrap()
      .coupon_amount,
    1000
  );
  assert_eq!(
    listed.data[0].stock_use_rule.as_ref().unwrap().trade_type.len(),
    2
  );

  let detail = client.favor_batch_detail("STOCK_1", MCH_ID).await.unwrap();
  assert_eq!(detail.stock_name, "满减券");
  assert_eq!(detail.distributed_coupons, 10);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/marketing/favor/coupon-stocks");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["stock_name"], "满减券");
  assert_eq!(
    sent["stock_use_rule"]["fixed_normal_coupon"]["coupon_amount"],
    1000
  );
  assert_eq!(captured[1].method, "POST");
  assert_eq!(captured[1].path, "/v3/marketing/favor/stocks/STOCK_1/start");
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["stock_creator_mchid"], MCH_ID);
  assert_eq!(captured[2].path, "/v3/marketing/favor/users/o_openid_1/coupons");
  let sent: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(sent["out_request_no"], "GRANT_1");
  assert_eq!(captured[3].path, "/v3/marketing/favor/stocks/STOCK_1/pause");
  assert_eq!(captured[4].path, "/v3/marketing/favor/stocks/STOCK_1/restart");
  assert_eq!(
    captured[5].path,
    "/v3/marketing/favor/stocks?offset=0&limit=10&status=running"
  );
  assert_eq!(
    captured[6].path,
    "/v3/marketing/favor/stocks/STOCK_1?stock_creator_mchid=1900000001"
  );
}

#[tokio::test]
async fn favor_coupon_detail_user_coupons_flows_and_callbacks() {
  let coupon = r#"{"stock_id":"STOCK_1","stock_creator_mchid":"1900000001","coupon_id":"COUPON_1","coupon_name":"满减券","status":"SENDED","description":"满100减10","create_time":"2024-01-01T12:00:00+08:00","coupon_type":"NORMAL","no_cash":false,"available_begin_time":"2024-01-01T00:00:00+08:00","available_end_time":"2024-02-01T00:00:00+08:00","singleitem":false,"normal_coupon_information":{"coupon_amount":1000,"transaction_minimum":10000}}"#;
  let (state, captured) = setup(vec![
    (200, coupon),
    (
      200,
      r#"{"stock_id":"STOCK_1","data":["1900000001","1900000002"],"total_count":2,"offset":0,"limit":10}"#,
    ),
    (
      200,
      r#"{"stock_id":"STOCK_1","data":["ITEM_1","ITEM_2"],"total_count":2,"offset":0,"limit":10}"#,
    ),
    (
      200,
      r#"{"data":[{"stock_creator_mchid":"1900000001","stock_id":"STOCK_1","coupon_id":"COUPON_1","coupon_name":"满减券","coupon_type":"NORMAL","status":"USED","description":"满100减10","create_time":"2024-01-01T12:00:00+08:00","no_cash":false,"available_begin_time":"2024-01-01T00:00:00+08:00","available_end_time":"2024-02-01T00:00:00+08:00","singleitem":false,"consume_information":{"consume_time":"2024-01-05T12:00:00+08:00","consume_mchid":"1900000001","transaction_id":"4200000001"}}],"total_count":1,"offset":0,"limit":10}"#,
    ),
    (
      200,
      r#"{"url":"https://api.mch.weixin.qq.com/bill/use.csv","hash_value":"abc","hash_type":"sha1"}"#,
    ),
    (
      200,
      r#"{"url":"https://api.mch.weixin.qq.com/bill/refund.csv","hash_value":"def","hash_type":"sha1"}"#,
    ),
    (
      200,
      r#"{"mchid":"1900000001","notify_url":"https://merchant.example.com/favor/notify"}"#,
    ),
    (
      200,
      r#"{"update_time":"2024-01-01T12:00:00+08:00","notify_url":"https://merchant.example.com/favor/notify"}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let detail = client
    .favor_detail(APP_ID, "COUPON_1", "o_openid_1")
    .await
    .unwrap();
  assert_eq!(detail.status, "SENDED");
  assert_eq!(
    detail
      .normal_coupon_information
      .as_ref()
      .unwrap()
      .transaction_minimum,
    10000
  );

  let merchants = client.favor_merchants("STOCK_1", MCH_ID, 10, 0).await.unwrap();
  assert_eq!(merchants.data, vec!["1900000001", "1900000002"]);
  let items = client.favor_items("STOCK_1", MCH_ID, 10, 0).await.unwrap();
  assert_eq!(items.data.len(), 2);

  let coupons = client
    .favor_user_coupons(
      "o_openid_1",
      &[("appid", APP_ID), ("offset", "0"), ("limit", "10")],
    )
    .await
    .unwrap();
  assert_eq!(coupons.total_count, 1);
  assert_eq!(coupons.data[0].status, "USED");
  assert_eq!(
    coupons.data[0]
      .consume_information
      .as_ref()
      .unwrap()
      .transaction_id,
    "4200000001"
  );

  let use_flow = client.favor_use_flow("STOCK_1").await.unwrap();
  assert_eq!(use_flow.hash_type, "sha1");
  let refund_flow = client.favor_refund_flow("STOCK_1").await.unwrap();
  assert_eq!(refund_flow.hash_value, "def");

  let callback = client.favor_callback_url(MCH_ID).await.unwrap();
  assert_eq!(callback.notify_url, "https://merchant.example.com/favor/notify");
  let set = client
    .favor_callback_url_set(serde_json::json!({
      "mchid": MCH_ID,
      "notify_url": "https://merchant.example.com/favor/notify"
    }))
    .await
    .unwrap();
  assert_eq!(set.notify_url, "https://merchant.example.com/favor/notify");

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].path,
    "/v3/marketing/favor/users/o_openid_1/coupons/COUPON_1?appid=wx1234567890abcdef"
  );
  assert_eq!(
    captured[1].path,
    "/v3/marketing/favor/stocks/STOCK_1/merchants?stock_creator_mchid=1900000001&limit=10&offset=0"
  );
  assert_eq!(
    captured[2].path,
    "/v3/marketing/favor/stocks/STOCK_1/items?stock_creator_mchid=1900000001&limit=10&offset=0"
  );
  assert_eq!(
    captured[3].path,
    "/v3/marketing/favor/users/o_openid_1/coupons?appid=wx1234567890abcdef&offset=0&limit=10"
  );
  assert_eq!(captured[4].path, "/v3/marketing/favor/stocks/STOCK_1/use-flow");
  assert_eq!(captured[5].path, "/v3/marketing/favor/stocks/STOCK_1/refund-flow");
  assert_eq!(captured[6].path, "/v3/marketing/favor/callbacks?mchid=1900000001");
  assert_eq!(captured[7].method, "POST");
  assert_eq!(captured[7].path, "/v3/marketing/favor/callbacks");
}

#[tokio::test]
async fn busi_favor_batch_use_and_user_coupons() {
  let batch_detail = r##"{"stock_id":"B_STOCK_1","stock_name":"商家券","belong_merchant":"1900000001","comment":"备注","goods_name":"全部商品","stock_type":"NORMAL","stock_state":"ACTIVE","coupon_use_rule":{"coupon_available_time":{"available_begin_time":"2024-01-01T00:00:00+08:00","available_end_time":"2024-02-01T00:00:00+08:00","available_day_after_receive":7},"fixed_normal_coupon":{"discount_amount":1000,"transaction_minimum":10000},"use_method":"OFF_LINE"},"stock_send_rule":{"max_amount":100000,"max_coupons":100,"max_coupons_per_user":1,"max_amount_by_day":10000,"max_coupons_by_day":10,"natural_person_limit":false,"prevent_api_abuse":false,"transferable":false,"shareable":false},"display_pattern_info":{"description":"满100减10","merchant_logo_url":"https://example.com/logo.png","merchant_name":"测试商户","background_color":"#FFFFFF","coupon_image_url":"https://example.com/coupon.png"},"coupon_code_mode":"WECHATPAY_MODE","coupon_code_count":{"total_count":100,"available_count":90},"send_count_information":{"total_send_num":10,"total_send_amount":10000,"today_send_num":2,"today_send_amount":2000}}"##;
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"stock_id":"B_STOCK_1","create_time":"2024-01-01T12:00:00+08:00"}"#,
    ),
    (200, batch_detail),
    (
      200,
      r#"{"stock_id":"B_STOCK_1","openid":"o_openid_1","wechatpay_use_time":"2024-01-05T12:00:00+08:00"}"#,
    ),
    (
      200,
      r#"{"data":[{"belong_merchant":"1900000001","stock_name":"商家券","coupon_state":"SENDED","coupon_code":"CODE_1","stock_id":"B_STOCK_1","available_start_time":"2024-01-01T00:00:00+08:00","expire_time":"2024-02-01T00:00:00+08:00"}],"total_count":1,"offset":0,"limit":10}"#,
    ),
    (
      200,
      r#"{"belong_merchant":"1900000001","stock_name":"商家券","coupon_state":"SENDED","coupon_code":"CODE_1","stock_id":"B_STOCK_1","available_start_time":"2024-01-01T00:00:00+08:00","expire_time":"2024-02-01T00:00:00+08:00"}"#,
    ),
    (
      200,
      r#"{"stock_id":"B_STOCK_1","total_count":2,"success_count":1,"success_codes":["CODE_1"],"success_time":"2024-01-01T12:00:00+08:00","fail_count":1,"fail_codes":[{"coupon_code":"CODE_2","code":"INVALID","message":"code invalid"}],"exist_codes":[],"duplicate_codes":[]}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .busi_favor_batch_create(serde_json::json!({
      "stock_name": "商家券",
      "belong_merchant": MCH_ID,
      "coupon_use_rule": { "use_method": "OFF_LINE" },
      "stock_send_rule": { "max_amount": 100_000, "max_coupons": 100 },
      "coupon_code_mode": "WECHATPAY_MODE"
    }))
    .await
    .unwrap();
  assert_eq!(created.stock_id, "B_STOCK_1");

  let detail = client.busi_favor_batch_detail("B_STOCK_1").await.unwrap();
  assert_eq!(detail.stock_state, "ACTIVE");
  assert_eq!(detail.belong_merchant, MCH_ID);
  assert_eq!(
    detail
      .coupon_use_rule
      .as_ref()
      .unwrap()
      .fixed_normal_coupon
      .as_ref()
      .unwrap()
      .discount_amount,
    1000
  );
  assert_eq!(
    detail
      .coupon_use_rule
      .as_ref()
      .unwrap()
      .coupon_available_time
      .as_ref()
      .unwrap()
      .available_day_after_receive,
    7
  );
  assert_eq!(detail.stock_send_rule.as_ref().unwrap().max_coupons_by_day, 10);
  assert_eq!(
    detail.display_pattern_info.as_ref().unwrap().merchant_name,
    "测试商户"
  );
  assert_eq!(detail.send_count_information.as_ref().unwrap().total_send_num, 10);
  assert_eq!(detail.coupon_code_count.as_ref().unwrap().available_count, 90);

  let used = client
    .busi_favor_use(serde_json::json!({
      "stock_id": "B_STOCK_1",
      "coupon_code": "CODE_1",
      "openid": "o_openid_1"
    }))
    .await
    .unwrap();
  assert_eq!(used.openid, "o_openid_1");

  let coupons = client
    .busi_favor_user_coupons(
      "o_openid_1",
      &[("appid", APP_ID), ("offset", "0"), ("limit", "10")],
    )
    .await
    .unwrap();
  assert_eq!(coupons.total_count, 1);
  assert_eq!(coupons.data[0].coupon_code, "CODE_1");

  let single = client
    .busi_favor_user_coupon_detail("o_openid_1", "CODE_1", APP_ID)
    .await
    .unwrap();
  assert_eq!(single.coupon_state, "SENDED");

  let uploaded = client
    .busi_favor_code_upload(
      "B_STOCK_1",
      serde_json::json!({ "coupon_code_list": ["CODE_1", "CODE_2"] }),
    )
    .await
    .unwrap();
  assert_eq!(uploaded.success_count, 1);
  assert_eq!(uploaded.fail_codes[0].coupon_code, "CODE_2");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/marketing/busifavor/stocks");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["stock_name"], "商家券");
  assert_eq!(sent["coupon_code_mode"], "WECHATPAY_MODE");
  assert_eq!(captured[1].path, "/v3/marketing/busifavor/stocks/B_STOCK_1");
  assert_eq!(captured[2].method, "POST");
  assert_eq!(captured[2].path, "/v3/marketing/busifavor/coupons/use");
  let sent: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(sent["coupon_code"], "CODE_1");
  assert_eq!(
    captured[3].path,
    "/v3/marketing/busifavor/users/o_openid_1/coupons?appid=wx1234567890abcdef&offset=0&limit=10"
  );
  assert_eq!(
    captured[4].path,
    "/v3/marketing/busifavor/users/o_openid_1/coupons/CODE_1/appids/wx1234567890abcdef"
  );
  assert_eq!(
    captured[5].path,
    "/v3/marketing/busifavor/stocks/B_STOCK_1/couponcodes"
  );
}

#[tokio::test]
async fn busi_favor_associate_callbacks_budget_send_return_subsidy() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"update_time":"2024-01-01T12:00:00+08:00","notify_url":"https://merchant.example.com/busifavor/notify","mchid":"1900000001"}"#,
    ),
    (
      200,
      r#"{"notify_url":"https://merchant.example.com/busifavor/notify","mchid":"1900000001"}"#,
    ),
    (200, r#"{"wechatpay_associate_time":"2024-01-01T12:00:00+08:00"}"#),
    (
      200,
      r#"{"wechatpay_disassociate_time":"2024-01-01T13:00:00+08:00"}"#,
    ),
    (200, r#"{"max_coupons":200,"max_coupons_by_day":20}"#),
    (204, ""),
    (200, r#"{"card_code":"CARD_1"}"#),
    (200, r#"{"wechatpay_return_time":"2024-01-02T12:00:00+08:00"}"#),
    (
      200,
      r#"{"wechatpay_deactivate_time":"2024-01-02T13:00:00+08:00"}"#,
    ),
    (
      200,
      r#"{"subsidy_receipt_id":"SUBSIDY_1","stock_id":"B_STOCK_1","coupon_code":"CODE_1","transaction_id":"4200000001","payer_merchant":"1900000001","payee_merchant":"1900000002","amount":1000,"description":"营销补差","status":"SUCCESS","success_time":"2024-01-02T14:00:00+08:00"}"#,
    ),
    (
      200,
      r#"{"subsidy_receipt_id":"SUBSIDY_1","stock_id":"B_STOCK_1","coupon_code":"CODE_1","transaction_id":"4200000001","payer_merchant":"1900000001","payee_merchant":"1900000002","amount":1000,"status":"SUCCESS"}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let set = client
    .busi_favor_callback_url_set(serde_json::json!({
      "mchid": MCH_ID,
      "notify_url": "https://merchant.example.com/busifavor/notify"
    }))
    .await
    .unwrap();
  assert_eq!(set.mchid, MCH_ID);
  let queried = client.busi_favor_callback_url(MCH_ID).await.unwrap();
  assert_eq!(
    queried.notify_url,
    "https://merchant.example.com/busifavor/notify"
  );

  let associated = client
    .busi_favor_associate(serde_json::json!({
      "stock_id": "B_STOCK_1",
      "coupon_code": "CODE_1",
      "out_trade_no": "ORDER_1"
    }))
    .await
    .unwrap();
  assert_eq!(associated.time, "2024-01-01T12:00:00+08:00");
  let disassociated = client
    .busi_favor_disassociate(serde_json::json!({
      "stock_id": "B_STOCK_1",
      "coupon_code": "CODE_1",
      "out_trade_no": "ORDER_1"
    }))
    .await
    .unwrap();
  assert_eq!(disassociated.time, "2024-01-01T13:00:00+08:00");

  let updated = client
    .busi_favor_batch_update(
      "B_STOCK_1",
      serde_json::json!({ "max_coupons": 200, "max_coupons_by_day": 20 }),
    )
    .await
    .unwrap();
  assert_eq!(updated.max_coupons, 200);

  client
    .busi_favor_info_update(
      "B_STOCK_1",
      serde_json::json!({ "goods_name": "全部商品", "comment": "新备注" }),
    )
    .await
    .unwrap();

  let sent = client
    .busi_favor_send(
      "CARD_1",
      serde_json::json!({ "openid": "o_openid_1", "stock_id": "B_STOCK_1" }),
    )
    .await
    .unwrap();
  assert_eq!(sent.card_code, "CARD_1");

  let returned = client
    .busi_favor_return(serde_json::json!({
      "stock_id": "B_STOCK_1",
      "coupon_code": "CODE_1",
      "openid": "o_openid_1"
    }))
    .await
    .unwrap();
  assert_eq!(returned.time, "2024-01-02T12:00:00+08:00");
  let deactivated = client
    .busi_favor_deactivate(serde_json::json!({
      "stock_id": "B_STOCK_1",
      "coupon_code": "CODE_1",
      "openid": "o_openid_1"
    }))
    .await
    .unwrap();
  assert_eq!(deactivated.time, "2024-01-02T13:00:00+08:00");

  let subsidy = client
    .busi_favor_subsidy_pay(serde_json::json!({
      "subsidy_receipt_id": "SUBSIDY_1",
      "stock_id": "B_STOCK_1",
      "coupon_code": "CODE_1",
      "transaction_id": "4200000001",
      "payer_merchant": MCH_ID,
      "payee_merchant": "1900000002",
      "amount": 1000
    }))
    .await
    .unwrap();
  assert_eq!(subsidy.status, "SUCCESS");
  let subsidy_detail = client.busi_favor_subsidy_pay_detail("SUBSIDY_1").await.unwrap();
  assert_eq!(subsidy_detail.amount, 1000);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/v3/marketing/busifavor/callbacks");
  assert_eq!(
    captured[1].path,
    "/v3/marketing/busifavor/callbacks?mchid=1900000001"
  );
  assert_eq!(captured[2].path, "/v3/marketing/busifavor/coupons/associate");
  assert_eq!(captured[3].path, "/v3/marketing/busifavor/coupons/disassociate");
  assert_eq!(captured[4].method, "PATCH");
  assert_eq!(
    captured[4].path,
    "/v3/marketing/busifavor/stocks/B_STOCK_1/budget"
  );
  assert_eq!(captured[5].method, "PATCH");
  assert_eq!(captured[5].path, "/v3/marketing/busifavor/stocks/B_STOCK_1");
  assert_eq!(captured[6].path, "/v3/marketing/busifavor/coupons/CARD_1/send");
  assert_eq!(captured[7].path, "/v3/marketing/busifavor/coupons/return");
  assert_eq!(captured[8].path, "/v3/marketing/busifavor/coupons/deactivate");
  assert_eq!(captured[9].path, "/v3/marketing/busifavor/subsidy/pay-receipts");
  let sent: serde_json::Value = serde_json::from_str(&captured[9].body).unwrap();
  assert_eq!(sent["amount"], 1000);
  assert_eq!(
    captured[10].path,
    "/v3/marketing/busifavor/subsidy/pay-receipts/SUBSIDY_1"
  );
}

#[tokio::test]
async fn gold_plan_management() {
  let (state, captured) = setup(vec![
    (200, r#"{"sub_mchid":"1900000109"}"#),
    (200, r#"{"sub_mchid":"1900000109"}"#),
    (204, ""),
    (204, ""),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let managed = client
    .gold_plan_manage(serde_json::json!({
      "sub_mchid": "1900000109",
      "operation_type": "OPEN"
    }))
    .await
    .unwrap();
  assert_eq!(managed.sub_mchid, "1900000109");

  let bill = client
    .gold_plan_bill_manage(serde_json::json!({
      "sub_mchid": "1900000109",
      "operation_type": "OPEN"
    }))
    .await
    .unwrap();
  assert_eq!(bill.sub_mchid, "1900000109");

  client
    .gold_plan_filter_manage(serde_json::json!({
      "sub_mchid": "1900000109",
      "ad_industry_id": "1001"
    }))
    .await
    .unwrap();
  client
    .gold_plan_open_ad_show(serde_json::json!({
      "sub_mchid": "1900000109",
      "ad_traffic_switch": true
    }))
    .await
    .unwrap();
  client
    .gold_plan_close_ad_show(serde_json::json!({ "sub_mchid": "1900000109" }))
    .await
    .unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/v3/goldplan/merchants/changegoldplanstatus");
  assert_eq!(captured[1].path, "/v3/goldplan/merchants/changecustompagestatus");
  assert_eq!(
    captured[2].path,
    "/v3/goldplan/merchants/set-advertising-industry-filter"
  );
  assert_eq!(captured[3].method, "PATCH");
  assert_eq!(captured[3].path, "/v3/goldplan/merchants/open-advertising-show");
  assert_eq!(captured[4].method, "PATCH");
  assert_eq!(captured[4].path, "/v3/goldplan/merchants/close-advertising-show");
}

#[tokio::test]
async fn marketing_validation() {
  let (state, _captured) = setup(vec![(200, "{}")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(client.favor_batch_create(serde_json::json!({})).await.is_err());
  assert!(client.favor_batch_start("", MCH_ID).await.is_err());
  assert!(
    client
      .favor_batch_grant("o_openid_1", serde_json::json!({ "stock_id": "S" }))
      .await
      .is_err()
  );
  assert!(client.favor_batch_detail("STOCK_1", "").await.is_err());
  assert!(client.favor_detail(APP_ID, "", "o_openid_1").await.is_err());
  assert!(client.favor_callback_url("").await.is_err());
  assert!(
    client
      .busi_favor_batch_create(serde_json::json!({ "stock_name": "x" }))
      .await
      .is_err()
  );
  assert!(client.busi_favor_batch_detail("").await.is_err());
  assert!(
    client
      .busi_favor_use(serde_json::json!({ "stock_id": "S" }))
      .await
      .is_err()
  );
  assert!(
    client
      .busi_favor_user_coupon_detail("o", "code", "")
      .await
      .is_err()
  );
  assert!(
    client
      .busi_favor_code_upload("S", serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(client.busi_favor_subsidy_pay_detail("").await.is_err());
  assert!(
    client
      .gold_plan_manage(serde_json::json!({ "sub_mchid": "S" }))
      .await
      .is_err()
  );
  assert!(
    client
      .gold_plan_open_ad_show(serde_json::json!({}))
      .await
      .is_err()
  );
}
