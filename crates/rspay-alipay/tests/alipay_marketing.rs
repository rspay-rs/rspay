//! End-to-end tests for the Alipay marketing (营销) openapi v2 endpoints: cash
//! campaigns, marketing cards, promotion QR code and voucher consult.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_alipay::{AlipayClient, AlipayConfig};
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
async fn open_app_qrcode_and_voucher_consult() {
  let node = r#"{"code":"10000","msg":"Success","qr_code_url":"https://qr.alipay.com/abc"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let qr = client
    .open_app_qrcode_create(serde_json::json!({
      "url_param": "pages/index/index",
      "query_param": "id=123&name=test",
      "describe": "扫码进入小程序"
    }))
    .await
    .unwrap();
  assert_eq!(qr.qr_code_url.as_deref(), Some("https://qr.alipay.com/abc"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","optimal_total_promo_amount":"10.00","voucher_consult_list":[{"voucher_id":"V1","voucher_name":"满100减10","voucher_type":"ALIPAY_FIX_VOUCHER","promo_type":"FULL_REDUCTION","reduction_amount":"10.00","threshold_amount":"100.00","promo_amount":"10.00","promo_text":"满100减10"}]}"#.to_string();
  let consult = client
    .marketing_campaign_order_voucher_consult(serde_json::json!({
      "user_id": "2088100000000001",
      "order_price": "120.00",
      "order_items": [{ "item_id": "ITEM_1", "price": "120.00", "quantity": 1 }]
    }))
    .await
    .unwrap();
  assert_eq!(consult.optimal_total_promo_amount.as_deref(), Some("10.00"));
  assert_eq!(consult.voucher_consult_list.len(), 1);
  assert_eq!(consult.voucher_consult_list[0].voucher_id, "V1");
  assert_eq!(consult.voucher_consult_list[0].reduction_amount, "10.00");

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.open.app.qrcode.create")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["url_param"], "pages/index/index");
  assert_eq!(biz["describe"], "扫码进入小程序");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.marketing.campaign.order.voucher.consult")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[1].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["order_price"], "120.00");
}

#[tokio::test]
async fn cash_campaign_lifecycle() {
  let node = r#"{"code":"10000","msg":"Success","crowd_no":"CROWD_1","pay_url":"https://example.com/pay","origin_crowd_no":"CROWD_1"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let created = client
    .marketing_campaign_cash_create(serde_json::json!({
      "coupon_name": "现金红包",
      "prize_type": "FIXED",
      "total_money": "100.00",
      "total_num": 100,
      "prize_msg": "恭喜获得现金红包",
      "start_time": "2024-01-01 00:00:00",
      "end_time": "2024-02-01 00:00:00",
      "merchant_link": "https://merchant.example.com"
    }))
    .await
    .unwrap();
  assert_eq!(created.crowd_no.as_deref(), Some("CROWD_1"));
  assert_eq!(created.pay_url.as_deref(), Some("https://example.com/pay"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","trigger_result":"SUCCESS","prize_amount":"1.00","repeat_trigger_flag":"false","coupon_name":"现金红包","prize_msg":"恭喜获得现金红包","biz_no":"BIZ_1","out_biz_no":"OUT_1"}"#.to_string();
  let triggered = client
    .marketing_campaign_cash_trigger(serde_json::json!({
      "user_id": "2088100000000001",
      "crowd_no": "CROWD_1",
      "login_id": "buyer@example.com",
      "order_price": "20.00",
      "out_biz_no": "OUT_1"
    }))
    .await
    .unwrap();
  assert_eq!(triggered.trigger_result.as_deref(), Some("SUCCESS"));
  assert_eq!(triggered.prize_amount.as_deref(), Some("1.00"));
  assert_eq!(triggered.biz_no.as_deref(), Some("BIZ_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success"}"#.to_string();
  let modified = client
    .marketing_campaign_cash_status_modify(serde_json::json!({
      "crowd_no": "CROWD_1",
      "camp_status": "STOPPED"
    }))
    .await
    .unwrap();
  assert_eq!(modified.code, "10000");

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","page_size":"10","page_index":"1","total_size":"1","camp_list":[{"crowd_no":"CROWD_1","origin_crowd_no":"CROWD_1","camp_status":"STOPPED","coupon_name":"现金红包"}]}"#.to_string();
  let listed = client
    .marketing_campaign_cash_list_query(serde_json::json!({
      "camp_status": "ALL",
      "page_size": 10,
      "page_index": 1
    }))
    .await
    .unwrap();
  assert_eq!(listed.camp_list.len(), 1);
  assert_eq!(listed.camp_list[0].crowd_no, "CROWD_1");
  assert_eq!(listed.camp_list[0].camp_status, "STOPPED");

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","crowd_no":"CROWD_1","coupon_name":"现金红包","prize_msg":"恭喜获得现金红包","prize_type":"FIXED","start_time":"2024-01-01 00:00:00","end_time":"2024-02-01 00:00:00","total_amount":100.0,"send_amount":10.0,"total_num":100,"total_count":10,"origin_crowd_no":"CROWD_1","camp_status":"STOPPED"}"#.to_string();
  let detail = client
    .marketing_campaign_cash_detail_query(serde_json::json!({ "crowd_no": "CROWD_1" }))
    .await
    .unwrap();
  assert_eq!(detail.total_amount, Some(100.0));
  assert_eq!(detail.send_amount, Some(10.0));
  assert_eq!(detail.total_count, Some(10));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.marketing.campaign.cash.create")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["coupon_name"], "现金红包");
  assert_eq!(biz["total_money"], "100.00");
  assert_eq!(biz["total_num"], 100);
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.marketing.campaign.cash.trigger")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[1].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["out_biz_no"], "OUT_1");
  assert_eq!(biz["crowd_no"], "CROWD_1");
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.marketing.campaign.cash.status.modify")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[2].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["camp_status"], "STOPPED");
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("alipay.marketing.campaign.cash.list.query")
  );
  assert_eq!(
    captured[4].get("method").map(String::as_str),
    Some("alipay.marketing.campaign.cash.detail.query")
  );
}

#[tokio::test]
async fn marketing_card_template_and_card_flow() {
  let node = r#"{"code":"10000","msg":"Success","template_id":"TEMPLATE_1"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let created = client
    .marketing_card_template_create(serde_json::json!({
      "request_id": "REQ_1",
      "template_style_info": {
        "card_show_name": "会员卡",
        "logo_id": "LOGO_1",
        "background_id": "BG_1",
        "brand_name": "测试品牌"
      },
      "card_type": "MEMBER_CARD"
    }))
    .await
    .unwrap();
  assert_eq!(created.template_id.as_deref(), Some("TEMPLATE_1"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","template_id":"TEMPLATE_1"}"#.to_string();
  let modified = client
    .marketing_card_template_modify(serde_json::json!({
      "request_id": "REQ_2",
      "template_id": "TEMPLATE_1",
      "template_style_info": { "card_show_name": "会员卡 v2" }
    }))
    .await
    .unwrap();
  assert_eq!(modified.template_id.as_deref(), Some("TEMPLATE_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","template_style_info":{"card_show_name":"会员卡","logo_id":"LOGO_1","background_id":"BG_1","brand_name":"测试品牌"},"access_version":"v2","card_level_confs":[{"level":"VIP","level_show_name":"VIP会员"}],"spi_app_id":"SPI_1"}"#.to_string();
  let template = client
    .marketing_card_template_query(serde_json::json!({ "template_id": "TEMPLATE_1" }))
    .await
    .unwrap();
  assert_eq!(
    template.template_style_info.as_ref().unwrap().card_show_name,
    "会员卡"
  );
  assert_eq!(template.card_level_confs[0].level, "VIP");
  assert_eq!(template.spi_app_id.as_deref(), Some("SPI_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","result_code":"SUCCESS"}"#.to_string();
  let updated = client
    .marketing_card_update(serde_json::json!({
      "target_card_no": "CARD_1",
      "target_card_no_type": "BIZ_CARD",
      "occur_time": "2024-01-01 12:00:00",
      "card_info": { "card_ext_info": { "external_card_no": "EXT_1" } }
    }))
    .await
    .unwrap();
  assert_eq!(updated.result_code.as_deref(), Some("SUCCESS"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","card_info":{"biz_card_no":"CARD_1","external_card_no":"EXT_1","open_date":"2024-01-01","valid_date":"2025-01-01","level":"VIP","point":"100","balance":"50.00","template_id":"TEMPLATE_1","front_image_id":"IMG_1"},"schema_url":"alipays://schema","pass_id":"PASS_1"}"#.to_string();
  let card = client
    .marketing_card_query(serde_json::json!({
      "target_card_no": "CARD_1",
      "target_card_no_type": "BIZ_CARD"
    }))
    .await
    .unwrap();
  assert_eq!(card.card_info.as_ref().unwrap().biz_card_no, "CARD_1");
  assert_eq!(card.card_info.as_ref().unwrap().level, "VIP");
  assert_eq!(card.card_info.as_ref().unwrap().balance, "50.00");
  assert_eq!(card.schema_url.as_deref(), Some("alipays://schema"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success"}"#.to_string();
  let deleted = client
    .marketing_card_delete(serde_json::json!({
      "out_serial_no": "SERIAL_1",
      "target_card_no": "CARD_1",
      "target_card_no_type": "BIZ_CARD",
      "reason_code": "INVALID"
    }))
    .await
    .unwrap();
  assert_eq!(deleted.code, "10000");

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.marketing.card.template.create")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["request_id"], "REQ_1");
  assert_eq!(biz["template_style_info"]["card_show_name"], "会员卡");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.marketing.card.template.modify")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.marketing.card.template.query")
  );
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("alipay.marketing.card.update")
  );
  assert_eq!(
    captured[4].get("method").map(String::as_str),
    Some("alipay.marketing.card.query")
  );
  assert_eq!(
    captured[5].get("method").map(String::as_str),
    Some("alipay.marketing.card.delete")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[5].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["reason_code"], "INVALID");
}

#[tokio::test]
async fn marketing_validation() {
  let node = r#"{"code":"10000","msg":"Success"}"#;
  let (state, _captured) = state_for(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  assert!(
    client
      .open_app_qrcode_create(serde_json::json!({ "url_param": "pages/index" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_campaign_cash_create(serde_json::json!({ "coupon_name": "红包" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_campaign_cash_trigger(serde_json::json!({ "user_id": "U1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_campaign_cash_status_modify(serde_json::json!({ "crowd_no": "C1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_campaign_cash_list_query(serde_json::json!({ "camp_status": "ALL" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_template_create(serde_json::json!({ "request_id": "R1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_template_modify(serde_json::json!({ "request_id": "R1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_template_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_update(serde_json::json!({ "target_card_no": "CARD_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_query(serde_json::json!({ "target_card_no": "CARD_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_delete(serde_json::json!({ "out_serial_no": "S1" }))
      .await
      .is_err()
  );
}
