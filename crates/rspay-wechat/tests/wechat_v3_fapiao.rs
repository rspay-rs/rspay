//! End-to-end tests for WeChat Pay API v3 fapiao (电子发票) APIs.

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
  content_type: String,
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
  let content_type = headers
    .get("content-type")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default()
    .to_string();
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
    content_type,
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
async fn invoice_card_template_and_merchant_config() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"card_appid":"wx1234567890abcdef","card_id":"CARD_TEMPLATE_1"}"#,
    ),
    (
      200,
      r#"{"callback_url":"https://merchant.example.com/fapiao/callback","show_fapiao_cell":true}"#,
    ),
    (
      200,
      r#"{"callback_url":"https://merchant.example.com/fapiao/callback","show_fapiao_cell":true}"#,
    ),
    (
      200,
      r#"{"seller_information":{"name":"测试商户","taxpayer_id":"91440300MA5XXXXX","address":"深圳市南山区","telephone":"0755-12345678","bank_name":"招商银行","bank_account":"6222000000000000"},"extra_information":{"payee":"张三","reviewer":"李四","drawer":"王五"}}"#,
    ),
    (
      200,
      r#"{"offset":0,"limit":10,"links":{"next":"","prev":"","self":"/v3/new-tax-control-fapiao/merchant/tax-codes"},"data":[{"goods_name":"服务费","goods_id":1001,"goods_category":"信息技术服务","tax_code":"3040201010000000000","tax_rate":600,"tax_prefer_mark":"NO"}],"total_count":1}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let template = client
    .invoice_card_template_create(serde_json::json!({
      "card_appid": APP_ID,
      "card_template_information": {
        "card_type": "FAPIAO",
        "card_name": "电子发票",
        "card_bottom_color": "#FF0000"
      }
    }))
    .await
    .unwrap();
  assert_eq!(template.card_id, "CARD_TEMPLATE_1");
  assert_eq!(template.card_appid, APP_ID);

  let configured = client
    .invoice_merchant_dev_config(serde_json::json!({
      "callback_url": "https://merchant.example.com/fapiao/callback",
      "show_fapiao_cell": true
    }))
    .await
    .unwrap();
  assert!(configured.show_fapiao_cell);
  assert_eq!(
    configured.callback_url,
    "https://merchant.example.com/fapiao/callback"
  );

  let queried = client.invoice_merchant_dev_config_query().await.unwrap();
  assert_eq!(queried.callback_url, configured.callback_url);

  let base_info = client.invoice_merchant_base_info().await.unwrap();
  assert_eq!(base_info.seller_information.as_ref().unwrap().name, "测试商户");
  assert_eq!(base_info.extra_information.as_ref().unwrap().drawer, "王五");

  let tax_codes = client
    .invoice_merchant_tax_codes(&[("offset", "0"), ("limit", "10")])
    .await
    .unwrap();
  assert_eq!(tax_codes.total_count, 1);
  assert_eq!(tax_codes.data[0].tax_code, "3040201010000000000");
  assert_eq!(tax_codes.data[0].tax_rate, 600);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/new-tax-control-fapiao/card-template");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["card_appid"], APP_ID);
  assert_eq!(sent["card_template_information"]["card_type"], "FAPIAO");
  assert_eq!(captured[1].method, "PATCH");
  assert_eq!(
    captured[1].path,
    "/v3/new-tax-control-fapiao/merchant/development-config"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["show_fapiao_cell"], true);
  assert_eq!(captured[2].method, "GET");
  assert_eq!(
    captured[2].path,
    "/v3/new-tax-control-fapiao/merchant/development-config"
  );
  assert_eq!(
    captured[3].path,
    "/v3/new-tax-control-fapiao/merchant/base-information"
  );
  assert_eq!(
    captured[4].path,
    "/v3/new-tax-control-fapiao/merchant/tax-codes?offset=0&limit=10"
  );
}

#[tokio::test]
async fn invoice_user_title_and_create_query_reverse() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"miniprogram_appid":"wx_mini_appid","miniprogram_path":"pages/fapiao/title","miniprogram_user_name":"gh_abc"}"#,
    ),
    (
      200,
      r#"{"type":"ENTERPRISE","name":"测试公司","taxpayer_id":"91440300MA5XXXXX","address":"深圳市南山区","telephone":"0755-12345678","bank_name":"招商银行","bank_account":"6222000000000000","phone":"13800138000","email":"test@example.com"}"#,
    ),
    (202, ""),
    (
      200,
      r#"{"total_count":1,"fapiao_information":[{"fapiao_id":"FAPIAO_1","status":"ISSUED","blue_fapiao":{"fapiao_code":"044001900111","fapiao_number":"12345678","check_code":"12345","password":"abcdef","fapiao_time":"2024-01-01T12:00:00+08:00"},"card_information":{"card_appid":"wx1234567890abcdef","card_openid":"o_openid_1","card_id":"CARD_TEMPLATE_1","card_code":"CARD_CODE_1","card_status":"CONSUMED"},"total_amount":1000,"tax_amount":60,"amount":940,"seller_information":{"name":"测试商户","taxpayer_id":"91440300MA5XXXXX"},"buyer_information":{"type":"ENTERPRISE","name":"测试公司","taxpayer_id":"91440300MA5XXXXX"},"extra_information":{"payee":"张三","reviewer":"李四","drawer":"王五"},"items":[{"tax_code":"3040201010000000000","goods_name":"服务费","specification":"","unit":"次","quantity":1,"unit_price":940,"amount":940,"tax_amount":60,"total_amount":1000,"tax_rate":600,"tax_prefer_mark":"NO","discount":false}],"remark":"备注"}]}"#,
    ),
    (202, ""),
    (
      200,
      r#"{"fapiao_download_info_list":[{"fapiao_id":"FAPIAO_1","download_url":"https://fapiao.example.com/download","status":"SUCCESS"}]}"#,
    ),
    (200, r#"{"fapiao_media_id":"MEDIA_1"}"#),
    (202, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let title_url = client
    .invoice_user_title_url(&[
      ("fapiao_apply_id", "APPLY_1"),
      ("appid", APP_ID),
      ("openid", "o_openid_1"),
      ("total_amount", "1000"),
      ("source", "WEB"),
    ])
    .await
    .unwrap();
  assert_eq!(title_url.miniprogram_appid, "wx_mini_appid");
  assert_eq!(title_url.miniprogram_path, "pages/fapiao/title");

  let title = client
    .invoice_user_title(&[("fapiao_apply_id", "APPLY_1"), ("scene", "WITH_WECHATPAY")])
    .await
    .unwrap();
  assert_eq!(title.buyer_type, "ENTERPRISE");
  assert_eq!(title.name, "测试公司");

  client
    .invoice_create(serde_json::json!({
      "scene": "WITH_WECHATPAY",
      "fapiao_apply_id": "APPLY_1",
      "buyer_information": { "type": "ENTERPRISE", "name": "测试公司", "taxpayer_id": "91440300MA5XXXXX" },
      "fapiao_information": [{
        "fapiao_id": "FAPIAO_1",
        "total_amount": 1000,
        "tax_amount": 60,
        "amount": 940,
        "items": [{ "tax_code": "3040201010000000000", "goods_name": "服务费", "quantity": 1, "unit_price": 940, "amount": 940, "tax_amount": 60, "total_amount": 1000, "tax_rate": 600 }]
      }]
    }))
    .await
    .unwrap();

  let queried = client
    .invoice_query("APPLY_1", &[("fapiao_id", "FAPIAO_1")])
    .await
    .unwrap();
  assert_eq!(queried.total_count, 1);
  let fapiao = &queried.fapiao_information[0];
  assert_eq!(fapiao.fapiao_id, "FAPIAO_1");
  assert_eq!(fapiao.status, "ISSUED");
  assert_eq!(fapiao.blue_fapiao.as_ref().unwrap().fapiao_number, "12345678");
  assert_eq!(fapiao.card_information.as_ref().unwrap().card_status, "CONSUMED");
  assert_eq!(
    fapiao.buyer_information.as_ref().unwrap().taxpayer_id,
    "91440300MA5XXXXX"
  );
  assert_eq!(fapiao.items[0].tax_rate, 600);
  assert_eq!(fapiao.extra_information.as_ref().unwrap().reviewer, "李四");

  client
    .invoice_reverse("APPLY_1", serde_json::json!({ "reverse_reason": "开票信息有误" }))
    .await
    .unwrap();

  let files = client
    .invoice_file_url("APPLY_1", &[("fapiao_id", "FAPIAO_1")])
    .await
    .unwrap();
  assert_eq!(files.fapiao_download_info_list[0].status, "SUCCESS");

  let uploaded = client
    .invoice_upload_file(
      Some("1900000109"),
      "PDF",
      "SHA1",
      "deadbeef",
      "fapiao.pdf",
      b"%PDF-1.4 TEST",
    )
    .await
    .unwrap();
  assert_eq!(uploaded.fapiao_media_id, "MEDIA_1");

  client
    .invoice_insert_card(
      "APPLY_1",
      serde_json::json!({
        "scene": "WITH_WECHATPAY",
        "buyer_information": { "type": "ENTERPRISE", "name": "测试公司" },
        "fapiao_card_information": {
          "card_appid": APP_ID,
          "card_openid": "o_openid_1",
          "card_id": "CARD_TEMPLATE_1",
          "card_code": "CARD_CODE_1"
        }
      }),
    )
    .await
    .unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].path,
    "/v3/new-tax-control-fapiao/user-title/title-url?fapiao_apply_id=APPLY_1&appid=wx1234567890abcdef&openid=o_openid_1&total_amount=1000&source=WEB"
  );
  assert_eq!(
    captured[1].path,
    "/v3/new-tax-control-fapiao/user-title?fapiao_apply_id=APPLY_1&scene=WITH_WECHATPAY"
  );
  assert_eq!(captured[2].method, "POST");
  assert_eq!(captured[2].path, "/v3/new-tax-control-fapiao/fapiao-applications");
  let sent: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(sent["fapiao_apply_id"], "APPLY_1");
  assert_eq!(sent["buyer_information"]["name"], "测试公司");
  assert_eq!(
    captured[3].path,
    "/v3/new-tax-control-fapiao/fapiao-applications/APPLY_1?fapiao_id=FAPIAO_1"
  );
  assert_eq!(captured[4].method, "POST");
  assert_eq!(
    captured[4].path,
    "/v3/new-tax-control-fapiao/fapiao-applications/APPLY_1/reverse"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[4].body).unwrap();
  assert_eq!(sent["reverse_reason"], "开票信息有误");
  assert_eq!(
    captured[5].path,
    "/v3/new-tax-control-fapiao/fapiao-applications/APPLY_1/fapiao-files?fapiao_id=FAPIAO_1"
  );
  assert_eq!(captured[6].method, "POST");
  assert_eq!(
    captured[6].path,
    "/v3/new-tax-control-fapiao/fapiao-applications/upload-fapiao-file"
  );
  assert!(
    captured[6]
      .content_type
      .starts_with("multipart/form-data; boundary=")
  );
  assert!(captured[6].body.contains("\"file_type\":\"PDF\""));
  assert!(captured[6].body.contains("\"digest_alogrithm\":\"SHA1\""));
  assert!(captured[6].body.contains("\"sub_mchid\":\"1900000109\""));
  assert!(captured[6].body.contains("%PDF-1.4 TEST"));
  assert_eq!(captured[7].method, "POST");
  assert_eq!(
    captured[7].path,
    "/v3/new-tax-control-fapiao/fapiao-applications/APPLY_1/insert-cards"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[7].body).unwrap();
  assert_eq!(sent["fapiao_card_information"]["card_code"], "CARD_CODE_1");
}

#[tokio::test]
async fn invoice_validation() {
  let (state, _captured) = setup(vec![(200, "{}"), (202, "")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(
    client
      .invoice_card_template_create(serde_json::json!({ "card_appid": APP_ID }))
      .await
      .is_err()
  );
  assert!(client.invoice_query("", &[]).await.is_err());
  assert!(
    client
      .invoice_create(serde_json::json!({ "scene": "WITH_WECHATPAY" }))
      .await
      .is_err()
  );
  assert!(client.invoice_reverse("", serde_json::json!({})).await.is_err());
  assert!(
    client
      .invoice_reverse("APPLY_1", serde_json::json!({ "reverse_reason": " " }))
      .await
      .is_err()
  );
  assert!(client.invoice_file_url("", &[]).await.is_err());
  assert!(
    client
      .invoice_upload_file(None, "PDF", "SHA1", "digest", "f.pdf", b"")
      .await
      .is_err()
  );
  assert!(
    client
      .invoice_upload_file(None, "", "SHA1", "digest", "f.pdf", b"x")
      .await
      .is_err()
  );
  assert!(
    client
      .invoice_insert_card("APPLY_1", serde_json::json!({ "scene": "WITH_WECHATPAY" }))
      .await
      .is_err()
  );
}
