//! End-to-end tests for the extended WeChat Pay API v3 service APIs.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
use rspay_wechat::{
  AbnormalRefundRequest, BillQuery, QueryOrderResponse, RefundOrderResponse,
  ScoreOrderPartnerCompleteRequest, ScoreOrderPartnerCreateRequest, ScorePostPayment, WechatClient,
  WechatConfig, WithdrawErrBillQuery,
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
  idempotency_key: Option<String>,
  content_type: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  merchant_verifier: RsaVerifier,
  platform_signer: RsaSigner,
  responses: Arc<Mutex<Vec<(u16, String, String)>>>,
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
  let idempotency_key = headers
    .get("idempotency-key")
    .and_then(|v| v.to_str().ok())
    .map(str::to_string);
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
    &signed_path(&path),
    &body_text,
    &authorization,
  );
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path,
    body: body_text,
    idempotency_key,
    content_type,
  });
  let (status, response_body, response_type) = {
    let mut responses = state.responses.lock().unwrap();
    if responses.len() > 1 {
      responses.remove(0)
    } else {
      responses
        .first()
        .cloned()
        .unwrap_or((200, "{}".to_string(), "application/json".to_string()))
    }
  };
  let timestamp = "1700000000";
  let nonce = "mocknonce";
  let signature = state
    .platform_signer
    .sign(
      HashAlgorithm::Sha256,
      &signed_response_bytes(timestamp, nonce, &response_body),
    )
    .unwrap();
  Response::builder()
    .status(StatusCode::from_u16(status).unwrap())
    .header_str("content-type", &response_type)
    .header_str("Wechatpay-Timestamp", timestamp)
    .header_str("Wechatpay-Nonce", nonce)
    .header_str("Wechatpay-Signature", signature)
    .header_str("Wechatpay-Serial", PLATFORM_SERIAL)
    .header_str("Wechatpay-Signature-Type", "WECHATPAY2-SHA256-RSA2048")
    .body(desirable::Body::from(response_body))
    .unwrap()
}

fn signed_response_bytes(timestamp: &str, nonce: &str, body: &str) -> Vec<u8> {
  let mut message = Vec::new();
  message.extend_from_slice(timestamp.as_bytes());
  message.push(b'\n');
  message.extend_from_slice(nonce.as_bytes());
  message.push(b'\n');
  message.extend_from_slice(body.as_bytes());
  message.push(b'\n');
  message
}

/// QQ mini-program H5 requests are sent to `/wxpay/v3/...?query` but signed
/// with the canonical WeChat path `/v3/...` (no query).
fn signed_path(path: &str) -> String {
  if let Some(rest) = path.strip_prefix("/wxpay") {
    rest.split('?').next().unwrap_or(rest).to_string()
  } else {
    path.to_string()
  }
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
        .map(|(status, body)| (status, body.to_string(), "application/json".to_string()))
        .collect(),
    )),
  };
  (state, captured)
}

fn setup_typed(responses: Vec<(u16, &str, &str)>) -> (MockState, Captured) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let state = MockState {
    captured: captured.clone(),
    merchant_verifier: RsaVerifier::from_pem(MERCHANT_PUBLIC).unwrap(),
    platform_signer: RsaSigner::from_pem(PLATFORM_PRIVATE).unwrap(),
    responses: Arc::new(Mutex::new(
      responses
        .into_iter()
        .map(|(status, body, content_type)| (status, body.to_string(), content_type.to_string()))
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
async fn code_pay_and_reverse_with_defaults() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","out_trade_no":"ORDER_1","transaction_id":"TX_1","trade_type":"MICROPAY","trade_state":"SUCCESS","amount":{"total":100,"payer_total":100,"currency":"CNY"}}"#,
    ),
    (
      200,
      r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","out_trade_no":"ORDER_1"}"#,
    ),
    (
      200,
      r#"{"sp_appid":"wx1234567890abcdef","sp_mchid":"1900000001","sub_mchid":"1900000109","out_trade_no":"ORDER_2","transaction_id":"TX_2","trade_state":"SUCCESS"}"#,
    ),
    (
      200,
      r#"{"sp_appid":"wx1234567890abcdef","sp_mchid":"1900000001","sub_mchid":"1900000109","out_trade_no":"ORDER_2"}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let resp = client
    .code_pay(serde_json::json!({
      "out_trade_no": "ORDER_1",
      "description": "付款码",
      "auth_code": "134650123456789012",
      "amount": { "total": 100, "currency": "CNY" }
    }))
    .await
    .unwrap();
  assert_eq!(resp.trade_state, "SUCCESS");
  assert_eq!(resp.transaction_id, "TX_1");

  let reversed = client
    .code_pay_reverse("ORDER_1", serde_json::json!({}))
    .await
    .unwrap();
  assert_eq!(reversed.out_trade_no, "ORDER_1");

  let partner = client
    .partner_code_pay(serde_json::json!({
      "sub_mchid": "1900000109",
      "out_trade_no": "ORDER_2",
      "description": "服务商付款码",
      "auth_code": "134650123456789012",
      "amount": { "total": 100, "currency": "CNY" }
    }))
    .await
    .unwrap();
  assert_eq!(partner.sub_mchid, "1900000109");
  let partner_reversed = client
    .partner_code_pay_reverse("ORDER_2", serde_json::json!({ "sub_mchid": "1900000109" }))
    .await
    .unwrap();
  assert_eq!(partner_reversed.sub_mchid, "1900000109");

  {
    let captured = captured.lock().unwrap();
    let paths: Vec<&str> = captured.iter().map(|r| r.path.as_str()).collect();
    assert_eq!(
      paths,
      vec![
        "/v3/pay/transactions/codepay",
        "/v3/pay/transactions/out-trade-no/ORDER_1/reverse",
        "/v3/pay/partner/transactions/codepay",
        "/v3/pay/partner/transactions/out-trade-no/ORDER_2/reverse",
      ]
    );
    let first: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
    assert_eq!(first["mchid"], MCH_ID);
    assert_eq!(first["appid"], APP_ID);
    let partner_body: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
    assert_eq!(partner_body["sp_mchid"], MCH_ID);
    assert_eq!(partner_body["sp_appid"], APP_ID);
    let reverse_body: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
    assert_eq!(reverse_body["mchid"], MCH_ID);
  }

  // Validation.
  assert!(client.code_pay(serde_json::json!({})).await.is_err());
  assert!(client.code_pay_reverse("", serde_json::json!({})).await.is_err());
  assert!(client.partner_code_pay(serde_json::json!({})).await.is_err());
  assert!(
    client
      .partner_code_pay_reverse("", serde_json::json!({}))
      .await
      .is_err()
  );
}

#[tokio::test]
async fn abnormal_refund_and_validation() {
  let (state, captured) = setup(vec![(
    200,
    r#"{"refund_id":"RF_1","out_refund_no":"REFUND_1","transaction_id":"TX_1","out_trade_no":"ORDER_1","status":"PROCESSING","amount":{"total":100,"refund":100,"currency":"CNY"}}"#,
  )]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let resp = client
    .abnormal_refund(
      "RF_1",
      &AbnormalRefundRequest {
        refund_type: "USER_BANK_CARD".into(),
        bank_type: Some("ICBC".into()),
        bank_account: Some("6222021234567890123".into()),
        real_name: Some("张三".into()),
      },
    )
    .await
    .unwrap();
  assert_eq!(resp.refund_id, "RF_1");
  assert_eq!(resp.status, "PROCESSING");

  let bank_transfer = client
    .abnormal_refund(
      "RF_2",
      &AbnormalRefundRequest {
        refund_type: "BANK_TRANSFER".into(),
        ..AbnormalRefundRequest::default()
      },
    )
    .await
    .unwrap();
  assert_eq!(bank_transfer.refund_id, "RF_1");

  // Validation.
  assert!(
    client
      .abnormal_refund("", &AbnormalRefundRequest::default())
      .await
      .is_err()
  );
  assert!(
    client
      .abnormal_refund(
        "RF_1",
        &AbnormalRefundRequest {
          refund_type: "USER_BANK_CARD".into(),
          ..AbnormalRefundRequest::default()
        },
      )
      .await
      .is_err()
  );
  assert!(
    client
      .abnormal_refund(
        "RF_1",
        &AbnormalRefundRequest {
          refund_type: "USER_BANK_CARD".into(),
          bank_type: Some("ICBC".into()),
          bank_account: Some("6222".into()),
          real_name: None,
        },
      )
      .await
      .is_err()
  );

  {
    let captured = captured.lock().unwrap();
    assert_eq!(
      captured[0].path,
      "/v3/refund/domestic/refunds/RF_1/apply-abnormal-refund"
    );
    let body: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
    assert_eq!(body["type"], "USER_BANK_CARD");
    assert_eq!(body["bank_type"], "ICBC");
    assert_eq!(body["bank_account"], "6222021234567890123");
    assert_eq!(body["real_name"], "张三");
    let body2: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
    assert_eq!(body2["type"], "BANK_TRANSFER");
    assert!(body2.get("bank_type").is_none());
  }
}

#[tokio::test]
async fn partner_score_lifecycle_and_score_pay_params() {
  let order_json = r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","service_id":"SVC_1","out_order_no":"ORDER_PS_1","service_introduction":"共享充电宝","state":"CREATED","order_id":"WX_ORDER_1","package":"prepay_id=wx_pkg","sub_mchid":"1900000109"}"#;
  let (state, captured) = setup(vec![(200, order_json), (200, order_json), (204, ""), (204, "")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .score_order_partner_create(&ScoreOrderPartnerCreateRequest {
      service_id: "SVC_1".into(),
      sub_mchid: "1900000109".into(),
      out_order_no: "ORDER_PS_1".into(),
      service_introduction: "共享充电宝".into(),
      post_payments: vec![ScorePostPayment {
        name: "充电宝".into(),
        amount: 300,
        description: "每小时3元".into(),
        count: 1,
      }],
      ..ScoreOrderPartnerCreateRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(created.order_id, "WX_ORDER_1");
  assert_eq!(created.state, "CREATED");

  let queried = client
    .score_order_partner_query("SVC_1", "1900000109", "ORDER_PS_1", false)
    .await
    .unwrap();
  assert_eq!(queried.out_order_no, "ORDER_PS_1");

  client
    .score_order_partner_cancel("ORDER_PS_1", "SVC_1", "1900000109", "用户取消")
    .await
    .unwrap();

  client
    .score_order_partner_complete(
      "ORDER_PS_1",
      &ScoreOrderPartnerCompleteRequest {
        service_id: "SVC_1".into(),
        sub_mchid: "1900000109".into(),
        total_amount: 300,
        ..ScoreOrderPartnerCompleteRequest::default()
      },
    )
    .await
    .unwrap();

  // score_pay_params signs with HMAC-SHA256 over the documented string.
  let params = client.score_pay_params("prepay_id=wx_pkg").unwrap();
  assert_eq!(params.mch_id, MCH_ID);
  assert_eq!(params.package, "prepay_id=wx_pkg");
  assert_eq!(params.sign_type, "HMAC-SHA256");
  assert_eq!(params.sign.len(), 64);
  assert!(
    params
      .sign
      .chars()
      .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
  );
  let expected = {
    use hmac::{Hmac, KeyInit, Mac};
    use sha2::Sha256;
    let mut mac = Hmac::<Sha256>::new_from_slice(API_V3_KEY.as_bytes()).unwrap();
    mac.update(
      format!(
        "mch_id={MCH_ID}&nonce_str={}&package=prepay_id=wx_pkg&sign_type=HMAC-SHA256&timestamp={}&key={API_V3_KEY}",
        params.nonce_str, params.timestamp
      )
      .as_bytes(),
    );
    hex::encode_upper(mac.finalize().into_bytes())
  };
  assert_eq!(params.sign, expected);
  assert!(client.score_pay_params("").is_err());

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].method, "POST");
    assert_eq!(captured[0].path, "/v3/payscore/partner/serviceorder");
    let body: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
    assert_eq!(body["sub_mchid"], "1900000109");
    assert_eq!(body["post_payments"][0]["amount"], 300);
    assert_eq!(
      captured[1].path,
      "/v3/payscore/partner/serviceorder?service_id=SVC_1&sub_mchid=1900000109&out_order_no=ORDER_PS_1"
    );
    assert_eq!(captured[1].method, "GET");
    assert_eq!(captured[2].method, "POST");
    assert_eq!(
      captured[2].path,
      "/v3/payscore/partner/serviceorder/ORDER_PS_1/cancel"
    );
    assert_eq!(
      captured[3].path,
      "/v3/payscore/partner/serviceorder/ORDER_PS_1/complete"
    );
  }

  // Validation.
  let invalid = ScoreOrderPartnerCreateRequest {
    service_id: "SVC_1".into(),
    ..ScoreOrderPartnerCreateRequest::default()
  };
  assert!(client.score_order_partner_create(&invalid).await.is_err());
  assert!(
    client
      .score_order_partner_query("SVC_1", "1900000109", "", false)
      .await
      .is_err()
  );
  assert!(
    client
      .score_order_partner_cancel("ORDER_PS_1", "SVC_1", "1900000109", "")
      .await
      .is_err()
  );
  assert!(
    client
      .score_order_partner_complete("", &ScoreOrderPartnerCompleteRequest::default())
      .await
      .is_err()
  );
}

#[tokio::test]
async fn discount_card_smart_guide_and_business_circle() {
  let (state, captured) = setup(vec![
    (200, r#"{"prepare_card_token":"TOKEN_1"}"#),
    (204, ""),
    (
      200,
      r#"{"card_id":"CARD_1","card_template_id":"TPL_1","openid":"openid_1","out_card_code":"OUT_1","appid":"wx1234567890abcdef","mchid":"1900000001","time_range":{"begin_time":"2024-01-01T00:00:00+08:00","end_time":"2024-02-01T00:00:00+08:00"},"state":"ONGOING","total_amount":500,"create_time":"2024-01-01T12:00:00+08:00","objectives":[{"objective_id":"OBJ_1","name":"到店3次","count":3,"unit":"次"}],"rewards":[{"reward_id":"RWD_1","name":"立减5元","count_type":"COUNT_LIMIT","count":1,"amount":500}]}"#,
    ),
    (200, r#"{"guide_id":"GUIDE_1"}"#),
    (204, ""),
    (
      200,
      r#"{"data":[{"guide_id":"GUIDE_1","store_id":100,"name":"小王","mobile":"enc","userid":"u1"}],"total_count":1,"limit":10,"offset":0}"#,
    ),
    (204, ""),
    (204, ""),
    (
      200,
      r#"{"openid":"openid_1","authorize_state":"AUTHORIZED","authorize_time":"2024-01-01T12:00:00+08:00"}"#,
    ),
    (200, r#"{"points_commit_status":"COMMITTED"}"#),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let applied = client
    .discount_card_apply(serde_json::json!({
      "out_card_code": "OUT_1",
      "card_template_id": "TPL_1"
    }))
    .await
    .unwrap();
  assert_eq!(applied.prepare_card_token, "TOKEN_1");
  client
    .discount_card_add_user(
      "OUT_1",
      serde_json::json!({
        "card_id": "CARD_1",
        "objective_completion_records": [{ "objective_completion_serial_no": "S1", "objective_id": "OBJ_1" }]
      }),
    )
    .await
    .unwrap();
  let card = client.discount_card_query("OUT_1").await.unwrap();
  assert_eq!(card.card_id, "CARD_1");
  assert_eq!(card.state, "ONGOING");
  assert_eq!(card.objectives[0].count, 3);
  assert_eq!(card.rewards[0].amount, 500);

  let guide = client
    .smart_guide_reg(serde_json::json!({
      "store_id": 100,
      "name": "小王",
      "mobile": "enc"
    }))
    .await
    .unwrap();
  assert_eq!(guide.guide_id, "GUIDE_1");
  client.smart_guide_assign("GUIDE_1", "ORDER_1").await.unwrap();
  let guides = client
    .smart_guide_query(&[("store_id", "100"), ("limit", "10")])
    .await
    .unwrap();
  assert_eq!(guides.total_count, 1);
  assert_eq!(guides.data[0].guide_id, "GUIDE_1");
  client
    .smart_guide_update("GUIDE_1", serde_json::json!({ "name": "小王" }))
    .await
    .unwrap();

  client
    .business_points_sync(serde_json::json!({
      "appid": APP_ID,
      "openid": "openid_1",
      "transaction_id": "TX_1"
    }))
    .await
    .unwrap();
  let auth = client
    .business_auth_points_query("openid_1", &[("appid", APP_ID)])
    .await
    .unwrap();
  assert_eq!(auth.authorize_state, "AUTHORIZED");
  let status = client
    .business_points_status_query("openid_1", &[("appid", APP_ID)])
    .await
    .unwrap();
  assert_eq!(status.points_commit_status, "COMMITTED");
  client
    .business_parking_sync(serde_json::json!({
      "appid": APP_ID,
      "openid": "openid_1",
      "parking_state": "IN"
    }))
    .await
    .unwrap();

  {
    let captured = captured.lock().unwrap();
    let paths: Vec<(&str, &str)> = captured
      .iter()
      .map(|r| (r.method.as_str(), r.path.as_str()))
      .collect();
    assert_eq!(
      paths,
      vec![
        ("POST", "/v3/discount-card/cards"),
        ("POST", "/v3/discount-card/cards/OUT_1/add-user-records"),
        ("GET", "/v3/discount-card/cards/OUT_1"),
        ("POST", "/v3/smartguide/guides"),
        ("POST", "/v3/smartguide/guides/GUIDE_1/assign"),
        ("GET", "/v3/smartguide/guides?store_id=100&limit=10"),
        ("PATCH", "/v3/smartguide/guides/GUIDE_1"),
        ("POST", "/v3/businesscircle/points/notify"),
        (
          "GET",
          "/v3/businesscircle/user-authorizations/openid_1?appid=wx1234567890abcdef"
        ),
        (
          "GET",
          "/v3/businesscircle/users/openid_1/points/commit_status?appid=wx1234567890abcdef"
        ),
        ("POST", "/v3/businesscircle/parkings"),
      ]
    );
  }

  // Validation.
  assert!(client.discount_card_apply(serde_json::json!({})).await.is_err());
  assert!(
    client
      .discount_card_add_user("", serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(client.discount_card_query("").await.is_err());
  assert!(client.smart_guide_reg(serde_json::json!({})).await.is_err());
  assert!(client.smart_guide_assign("", "ORDER").await.is_err());
  assert!(client.smart_guide_assign("GUIDE", "").await.is_err());
  assert!(
    client
      .smart_guide_update("", serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(client.business_auth_points_query("", &[]).await.is_err());
  assert!(client.business_points_status_query("", &[]).await.is_err());
}

#[tokio::test]
async fn vehicle_parking_endpoints() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"plate_number":"粤B12345","plate_color":"BLUE","service_open_time":"2024-01-01T00:00:00+08:00","openid":"openid_1","service_state":"OPEN"}"#,
    ),
    (
      200,
      r#"{"id":"PARK_1","out_parking_no":"OUT_PARK_1","plate_number":"粤B12345","plate_color":"BLUE","start_time":"2024-01-01T10:00:00+08:00","parking_name":"停车场A","free_duration":900,"state":"IN"}"#,
    ),
    (
      200,
      r#"{"appid":"wx1234567890abcdef","sp_mchid":"1900000001","out_trade_no":"ORDER_PK_1","transaction_id":"TX_PK_1","trade_state":"SUCCESS","parking_info":{"parking_id":"PARK_1","plate_number":"粤B12345","charging_duration":3600},"amount":{"total":1000,"currency":"CNY"}}"#,
    ),
    (
      200,
      r#"{"appid":"wx1234567890abcdef","sp_mchid":"1900000001","out_trade_no":"ORDER_PK_1","trade_state":"SUCCESS"}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let service = client
    .vehicle_parking_query(&[("plate_number", "粤B12345"), ("plate_color", "BLUE")])
    .await
    .unwrap();
  assert_eq!(service.service_state, "OPEN");

  let entry = client
    .vehicle_parking_in(serde_json::json!({
      "out_parking_no": "OUT_PARK_1",
      "plate_number": "粤B12345",
      "plate_color": "BLUE",
      "start_time": "2024-01-01T10:00:00+08:00",
      "parking_name": "停车场A"
    }))
    .await
    .unwrap();
  assert_eq!(entry.id, "PARK_1");
  assert_eq!(entry.free_duration, 900);

  let fee = client
    .vehicle_parking_fee(serde_json::json!({
      "appid": APP_ID,
      "sp_mchid": MCH_ID,
      "description": "停车费",
      "out_trade_no": "ORDER_PK_1",
      "amount": { "total": 1000, "currency": "CNY" }
    }))
    .await
    .unwrap();
  assert_eq!(fee.trade_state, "SUCCESS");
  assert_eq!(fee.parking_info.as_ref().unwrap().charging_duration, 3600);

  let order = client
    .vehicle_parking_order("ORDER_PK_1", &[("appid", APP_ID)])
    .await
    .unwrap();
  assert_eq!(order.out_trade_no, "ORDER_PK_1");

  {
    let captured = captured.lock().unwrap();
    let paths: Vec<(&str, &str)> = captured
      .iter()
      .map(|r| (r.method.as_str(), r.path.as_str()))
      .collect();
    assert_eq!(
      paths,
      vec![
        (
          "GET",
          "/v3/vehicle/parking/services/find?plate_number=%E7%B2%A4B12345&plate_color=BLUE"
        ),
        ("POST", "/v3/vehicle/parking/parkings"),
        ("POST", "/v3/vehicle/transactions/parking"),
        (
          "GET",
          "/v3/vehicle/transactions/out-trade-no/ORDER_PK_1?appid=wx1234567890abcdef"
        ),
      ]
    );
  }
  assert!(client.vehicle_parking_order("", &[]).await.is_err());
}

#[tokio::test]
async fn partnerships_violation_and_limitations() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"partner":{"appid":"wxpartner","type":"APPID","merchant_id":"1900000200"},"authorized_data":{"business_type":"FAVOR_STOCK","scenarios":["OFFLINE"],"stock_id":"STOCK_1"},"state":"ESTABLISHED","build_time":"2024-01-01T12:00:00+08:00","create_time":"2024-01-01T12:00:00+08:00","update_time":"2024-01-01T12:00:00+08:00"}"#,
    ),
    (200, r#"{"terminate_time":"2024-02-01T12:00:00+08:00"}"#),
    (
      200,
      r#"{"data":[{"partner":{"appid":"wxpartner","type":"APPID","merchant_id":"1900000200"},"build_time":"2024-01-01T12:00:00+08:00"}],"total_count":1,"offset":0,"limit":10}"#,
    ),
    (200, r#"{"notify_url":"https://merchant.example.com/violation"}"#),
    (200, r#"{"notify_url":"https://merchant.example.com/violation"}"#),
    (200, r#"{"notify_url":"https://merchant.example.com/violation2"}"#),
    (204, ""),
    (
      200,
      r#"{"mchid":"1900000109","limited_functions":["WITHDRAW"],"other_limited_functions":"其他","recovery_specifications":[{"limitation_case_id":"CASE_1","limitation_reason":"RISK","recover_way":"AUTO","limitation_start_date":"2024-01-01T00:00:00+08:00"}]}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let built = client
    .partnerships_build(
      "IDEM_1",
      serde_json::json!({
        "partner": { "appid": "wxpartner", "type": "APPID", "merchant_id": "1900000200" },
        "authorized_data": { "business_type": "FAVOR_STOCK", "stock_id": "STOCK_1" }
      }),
    )
    .await
    .unwrap();
  assert_eq!(built.state, "ESTABLISHED");
  let terminated = client
    .partnerships_terminate(
      "IDEM_2",
      serde_json::json!({
        "partner": { "appid": "wxpartner", "type": "APPID", "merchant_id": "1900000200" },
        "authorized_data": { "business_type": "FAVOR_STOCK", "stock_id": "STOCK_1" }
      }),
    )
    .await
    .unwrap();
  assert_eq!(terminated.terminate_time, "2024-02-01T12:00:00+08:00");
  let list = client
    .partnerships_list(&[("offset", "0"), ("limit", "10")])
    .await
    .unwrap();
  assert_eq!(list.total_count, 1);
  assert_eq!(list.data[0].partner.as_ref().unwrap().appid, "wxpartner");

  let created = client
    .violation_notify_url_create("https://merchant.example.com/violation")
    .await
    .unwrap();
  assert_eq!(created.notify_url, "https://merchant.example.com/violation");
  let queried = client.violation_notify_url_query().await.unwrap();
  assert_eq!(queried.notify_url, "https://merchant.example.com/violation");
  let updated = client
    .violation_notify_url_update("https://merchant.example.com/violation2")
    .await
    .unwrap();
  assert_eq!(updated.notify_url, "https://merchant.example.com/violation2");
  client.violation_notify_url_delete().await.unwrap();

  let limitations = client.merchant_limitations("1900000109").await.unwrap();
  assert_eq!(limitations.limited_functions, vec!["WITHDRAW"]);
  assert_eq!(
    limitations.recovery_specifications[0].limitation_case_id,
    "CASE_1"
  );

  {
    let captured = captured.lock().unwrap();
    let paths: Vec<(&str, &str)> = captured
      .iter()
      .map(|r| (r.method.as_str(), r.path.as_str()))
      .collect();
    assert_eq!(
      paths,
      vec![
        ("POST", "/v3/marketing/partnerships/build"),
        ("POST", "/v3/marketing/partnerships/terminate"),
        ("GET", "/v3/marketing/partnerships?offset=0&limit=10"),
        ("POST", "/v3/merchant-risk-manage/violation-notifications"),
        ("GET", "/v3/merchant-risk-manage/violation-notifications"),
        ("PUT", "/v3/merchant-risk-manage/violation-notifications"),
        ("DELETE", "/v3/merchant-risk-manage/violation-notifications"),
        (
          "GET",
          "/v3/mch-operation-manage/merchant-limitations/sub-mchid/1900000109"
        ),
      ]
    );
    assert_eq!(captured[0].idempotency_key.as_deref(), Some("IDEM_1"));
    assert_eq!(captured[1].idempotency_key.as_deref(), Some("IDEM_2"));
    assert!(captured[2].idempotency_key.is_none());
    let created_body: serde_json::Value = serde_json::from_str(&captured[3].body).unwrap();
    assert_eq!(
      created_body["notify_url"],
      "https://merchant.example.com/violation"
    );
  }

  // Validation.
  assert!(
    client
      .partnerships_build("", serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .partnerships_terminate("", serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(client.violation_notify_url_create("").await.is_err());
  assert!(client.violation_notify_url_update(" ").await.is_err());
  assert!(client.merchant_limitations("").await.is_err());
}

#[tokio::test]
async fn media_upload_download_and_favor_media() {
  let (state, captured) = setup_typed(vec![
    (200, r#"{"media_id":"MEDIA_1"}"#, "application/json"),
    (200, r#"{"media_id":"MEDIA_2"}"#, "application/json"),
    (200, "BINARYIMAGE", "image/png"),
    (
      200,
      r#"{"media_url":"https://media.example.com/favor.png"}"#,
      "application/json",
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let uploaded = client
    .media_upload_image("photo.png", "sha256hex", "image/png", b"PNGDATA")
    .await
    .unwrap();
  assert_eq!(uploaded.media_id, "MEDIA_1");

  let video = client
    .media_upload_video("clip.mp4", "sha256hex", "video/mp4", b"MP4DATA")
    .await
    .unwrap();
  assert_eq!(video.media_id, "MEDIA_2");

  let downloaded = client
    .media_download_image(&format!("{base}/v3/merchant/media/photo?token=abc"))
    .await
    .unwrap();
  assert_eq!(downloaded, b"BINARYIMAGE");

  let favor = client
    .favor_media_upload_image("favor.png", "sha256hex", "image/png", b"FAVORDATA")
    .await
    .unwrap();
  assert_eq!(favor.media_url, "https://media.example.com/favor.png");

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].path, "/v3/merchant/media/upload");
    assert!(
      captured[0]
        .content_type
        .starts_with("multipart/form-data; boundary=")
    );
    assert!(captured[0].body.contains("\"filename\":\"photo.png\""));
    assert!(captured[0].body.contains("PNGDATA"));
    assert_eq!(captured[1].path, "/v3/merchant/media/video_upload");
    assert!(captured[1].body.contains("MP4DATA"));
    assert_eq!(captured[2].method, "GET");
    assert_eq!(captured[2].path, "/v3/merchant/media/photo?token=abc");
    assert_eq!(captured[3].path, "/v3/marketing/favor/media/image-upload");
    assert!(captured[3].body.contains("FAVORDATA"));
  }

  // Validation.
  assert!(
    client
      .media_upload_image("", "sha", "image/png", b"x")
      .await
      .is_err()
  );
  assert!(
    client
      .media_upload_image("a.png", "sha", "image/png", b"")
      .await
      .is_err()
  );
  assert!(
    client
      .media_upload_video("a.mp4", "sha", "video/mp4", b"")
      .await
      .is_err()
  );
  assert!(client.media_download_image("").await.is_err());
  assert!(
    client
      .favor_media_upload_image("", "sha", "image/png", b"x")
      .await
      .is_err()
  );
}

#[tokio::test]
async fn bank_search_palm_and_med_ins() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"total_count":1,"data":[{"bank_alias":"工商银行","bank_alias_code":"ICBC","account_bank":"工商银行","account_bank_code":1002,"need_bank_branch":true}]}"#,
    ),
    (
      200,
      r#"{"total_count":1,"count":1,"offset":0,"data":[{"bank_alias":"工商银行","bank_alias_code":"ICBC"}]}"#,
    ),
    (
      200,
      r#"{"total_count":1,"count":1,"offset":0,"data":[{"bank_alias":"招商银行","bank_alias_code":"CMB"}]}"#,
    ),
    (
      200,
      r#"{"total_count":2,"data":[{"province_name":"广东省","province_code":440000},{"province_name":"北京市","province_code":110000}]}"#,
    ),
    (
      200,
      r#"{"total_count":1,"data":[{"city_name":"深圳市","city_code":440300}]}"#,
    ),
    (
      200,
      r#"{"total_count":1,"count":1,"offset":0,"bank_alias":"工商银行","data":[{"bank_branch_name":"深圳分行","bank_branch_id":"102584000011"}]}"#,
    ),
    (200, r#"{"permission_token":"PALM_TOKEN"}"#),
    (
      200,
      r#"{"organization_id":"ORG_1","openid":"openid_1","state":"AUTHORIZED","authorize_time":"2024-01-01T12:00:00+08:00"}"#,
    ),
    (
      200,
      r#"{"mix_trade_no":"MIX_1","mix_pay_status":"PAYING","self_pay_status":"UNPAID","med_ins_pay_status":"UNPAID"}"#,
    ),
    (
      200,
      r#"{"mix_trade_no":"MIX_1","out_trade_no":"ORDER_MED_1","serial_no":"HOSP_1","mix_pay_status":"SUCCESS","total_fee":10000,"med_ins_gov_fee":7000,"med_ins_self_fee":1000,"wechat_pay_cash_fee":2000,"cash_add_detail":[{"amount":2000,"type":"CASH"}],"appid":"wx1234567890abcdef","openid":"openid_1","med_inst_name":"某医院"}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let bank = client.bank_search_bank("ENC_ACCOUNT").await.unwrap();
  assert_eq!(bank.total_count, 1);
  assert_eq!(bank.data[0]["bank_alias_code"], "ICBC");
  let personal = client.bank_search_personal_list(0, 0).await.unwrap();
  assert_eq!(personal.data.len(), 1);
  let corporate = client.bank_search_corporate_list(5, 10).await.unwrap();
  assert_eq!(corporate.data[0]["bank_alias"], "招商银行");
  let provinces = client.bank_search_province_list().await.unwrap();
  assert_eq!(provinces.data[0].province_name, "广东省");
  assert_eq!(provinces.data[0].province_code, 440_000);
  let cities = client.bank_search_city_list(440_000).await.unwrap();
  assert_eq!(cities.data[0].city_code, 440_300);
  let branches = client
    .bank_search_branch_list("ICBC", 440_300, 0, 0)
    .await
    .unwrap();
  assert_eq!(branches.data[0]["bank_branch_name"], "深圳分行");

  let palm = client
    .palm_service_pre_authorize(serde_json::json!({ "openid": "openid_1" }))
    .await
    .unwrap();
  assert_eq!(palm.permission_token, "PALM_TOKEN");
  let palm_query = client
    .palm_service_openid_query("openid_1", &[("organization_id", "ORG_1")])
    .await
    .unwrap();
  assert_eq!(palm_query.state, "AUTHORIZED");

  let med_order = client
    .med_ins_order(serde_json::json!({
      "out_trade_no": "ORDER_MED_1",
      "mix_trade_no": "MIX_1"
    }))
    .await
    .unwrap();
  assert_eq!(med_order.mix_pay_status, "PAYING");
  let by_mix = client.med_ins_order_query_by_mix_no("MIX_1").await.unwrap();
  assert_eq!(by_mix.total_fee, 10000);
  assert_eq!(by_mix.cash_add_detail[0].amount, 2000);
  let by_out = client.med_ins_order_query_by_out_no("ORDER_MED_1").await.unwrap();
  assert_eq!(by_out.mix_trade_no, "MIX_1");

  {
    let captured = captured.lock().unwrap();
    let paths: Vec<&str> = captured.iter().map(|r| r.path.as_str()).collect();
    assert_eq!(
      paths,
      vec![
        "/v3/capital/capitallhh/banks/search-banks-by-bank-account?account_number=ENC_ACCOUNT",
        "/v3/capital/capitallhh/banks/personal-banking?limit=20&offset=0",
        "/v3/capital/capitallhh/banks/corporate-banking?limit=5&offset=10",
        "/v3/capital/capitallhh/areas/provinces",
        "/v3/capital/capitallhh/areas/provinces/440000/cities",
        "/v3/capital/capitallhh/banks/ICBC/branches?city_code=440300&limit=20&offset=0",
        "/v3/palmservice/authorization/preauthorize",
        "/v3/palmservice/authorization/openid/openid_1?organization_id=ORG_1",
        "/v3/med-ins/orders",
        "/v3/med-ins/orders/mix-trade-no/MIX_1",
        "/v3/med-ins/orders/out-trade-no/ORDER_MED_1",
      ]
    );
  }

  // Validation.
  assert!(client.bank_search_bank("").await.is_err());
  assert!(client.bank_search_city_list(0).await.is_err());
  assert!(client.bank_search_branch_list("", 1, 1, 1).await.is_err());
  assert!(client.palm_service_openid_query("", &[]).await.is_err());
  assert!(client.med_ins_order_query_by_mix_no("").await.is_err());
  assert!(client.med_ins_order_query_by_out_no("").await.is_err());
}

#[tokio::test]
async fn profit_sharing_extras_bills_income_and_withdraw_err_bill() {
  let (state, captured) = setup(vec![
    (200, r#"{"transaction_id":"TX_1","unsplit_amount":500}"#),
    (200, r#"{"sub_mchid":"1900000109","max_ratio":3000}"#),
    (
      200,
      r#"{"download_bill_count":1,"download_bill_list":[{"bill_sequence":1,"hash_type":"SHA1","hash_value":"abc","download_url":"https://api.mch.weixin.qq.com/v3/billdownload/file?token=t1","encrypt_key":"ENC_KEY","nonce":"NONCE123"}]}"#,
    ),
    (
      200,
      r#"{"hash_type":"SHA1","hash_value":"def","download_url":"https://api.mch.weixin.qq.com/v3/billdownload/file?token=t2"}"#,
    ),
    (
      200,
      r#"{"data":[{"mchid":"1900000001","account_type":"BASIC","income_record_type":"BANK_INCOME","income_record_id":"IR_1","amount":10000,"success_time":"2024-01-01T12:00:00+08:00","bank_name":"工商银行","bank_account_name":"测试公司","bank_account_number":"****1234","recharge_remark":"来账"}],"offset":0,"limit":10,"total_count":1}"#,
    ),
    (
      200,
      r#"{"download_url":"https://api.mch.weixin.qq.com/v3/billdownload/file?token=t3","hash_type":"SHA1","hash_value":"ghi"}"#,
    ),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let unsplit = client.profit_sharing_unsplit_amount("TX_1").await.unwrap();
  assert_eq!(unsplit.unsplit_amount, 500);
  let configs = client
    .profit_sharing_merchant_configs("1900000109")
    .await
    .unwrap();
  assert_eq!(configs.max_ratio, 3000);

  let ecommerce_bill = client
    .ecommerce_fund_flow_bill(&BillQuery {
      bill_date: Some("2024-01-01".into()),
      account_type: Some("ALL".into()),
      ..BillQuery::default()
    })
    .await
    .unwrap();
  assert_eq!(ecommerce_bill.download_bill_count, 1);
  let detail = &ecommerce_bill.download_bill_list[0];
  assert_eq!(detail.bill_sequence, 1);
  assert_eq!(detail.encrypt_key, "ENC_KEY");
  assert_eq!(detail.nonce, "NONCE123");
  // The fixture encrypt_key is not a valid RSA-OAEP ciphertext.
  assert!(rspay_wechat::decrypt_ecommerce_bill_detail_key(&client, detail).is_err());

  // A real RSA-OAEP wrapped key decrypts back to the 32-byte AES key.
  let wrapped = RsaVerifier::from_pem(MERCHANT_PUBLIC)
    .unwrap()
    .encrypt_oaep_sha1(&[7u8; 32])
    .unwrap();
  let real_detail = rspay_wechat::EcommerceBillDetail {
    encrypt_key: wrapped,
    nonce: "NONCE123".into(),
    ..rspay_wechat::EcommerceBillDetail::default()
  };
  let decrypted_key = rspay_wechat::decrypt_ecommerce_bill_detail_key(&client, &real_detail).unwrap();
  assert_eq!(decrypted_key, vec![7u8; 32]);

  let sub_bill = client
    .sub_merchant_fund_flow_bill(&BillQuery {
      bill_date: Some("2024-01-01".into()),
      ..BillQuery::default()
    })
    .await
    .unwrap();
  assert!(sub_bill.download_url.contains("token=t2"));

  let income = client
    .merchant_income_records("BASIC", Some("BANK_INCOME"), Some(0), Some(10))
    .await
    .unwrap();
  assert_eq!(income.total_count, 1);
  assert_eq!(income.data[0].income_record_id, "IR_1");
  assert_eq!(income.data[0].mchid, MCH_ID);

  let err_bill = client
    .withdraw_download_err_bill(
      "NO_SUCC",
      &WithdrawErrBillQuery {
        bill_date: Some("2024-01-01".into()),
      },
    )
    .await
    .unwrap();
  assert!(err_bill.download_url.contains("token=t3"));

  client
    .entrust_pay_notify("CONTRACT_1", serde_json::json!({ "deduct_amount": 100 }))
    .await
    .unwrap();

  {
    let captured = captured.lock().unwrap();
    let paths: Vec<&str> = captured.iter().map(|r| r.path.as_str()).collect();
    assert_eq!(
      paths,
      vec![
        "/v3/profitsharing/transactions/TX_1/amounts",
        "/v3/profitsharing/merchant-configs/1900000109",
        "/v3/ecommerce/bill/fundflowbill?bill_date=2024-01-01&account_type=ALL",
        "/v3/bill/sub-merchant-fundflowbill?bill_date=2024-01-01",
        "/v3/merchantfund/merchant/income-records?account_type=BASIC&income_record_type=BANK_INCOME&offset=0&limit=10",
        "/v3/merchant/fund/withdraw/bill-type/NO_SUCC?bill_date=2024-01-01",
        "/v3/papay/contracts/CONTRACT_1/notify",
      ]
    );
  }

  // Validation.
  assert!(client.profit_sharing_unsplit_amount("").await.is_err());
  assert!(client.profit_sharing_merchant_configs("").await.is_err());
  assert!(
    client
      .merchant_income_records("", None, None, None)
      .await
      .is_err()
  );
  assert!(
    client
      .withdraw_download_err_bill("", &WithdrawErrBillQuery::default())
      .await
      .is_err()
  );
  assert!(
    client
      .entrust_pay_notify("", serde_json::json!({}))
      .await
      .is_err()
  );
}

#[tokio::test]
async fn partner_transfer_endpoints() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"out_batch_no":"BATCH_1","batch_id":"WX_BATCH_1","create_time":"2024-01-01T12:00:00+08:00"}"#,
    ),
    (
      200,
      r#"{"transfer_batch":{"sp_mchid":"1900000001","sub_mchid":"1900000109","out_batch_no":"BATCH_1","batch_id":"WX_BATCH_1","batch_status":"FINISHED","total_amount":100,"total_num":1},"transfer_detail_list":[{"detail_id":"DETAIL_1","out_detail_no":"OUT_DETAIL_1","detail_status":"SUCCESS"}]}"#,
    ),
    (
      200,
      r#"{"transfer_batch":{"out_batch_no":"BATCH_1","batch_id":"WX_BATCH_1","batch_status":"FINISHED"},"offset":0,"limit":10}"#,
    ),
    (
      200,
      r#"{"sp_mchid":"1900000001","out_batch_no":"BATCH_1","batch_id":"WX_BATCH_1","appid":"wx1234567890abcdef","out_detail_no":"OUT_DETAIL_1","detail_id":"DETAIL_1","detail_status":"SUCCESS","transfer_amount":100,"transfer_remark":"转账","openid":"openid_1","username":"enc","initiate_time":"2024-01-01T12:00:00+08:00","update_time":"2024-01-01T12:01:00+08:00"}"#,
    ),
    (
      200,
      r#"{"sp_mchid":"1900000001","out_batch_no":"BATCH_1","batch_id":"WX_BATCH_1","out_detail_no":"OUT_DETAIL_1","detail_id":"DETAIL_1","detail_status":"SUCCESS"}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .partner_transfer(serde_json::json!({
      "sp_appid": APP_ID,
      "sp_mchid": MCH_ID,
      "sub_mchid": "1900000109",
      "out_batch_no": "BATCH_1",
      "batch_name": "服务商转账",
      "batch_remark": "测试",
      "total_amount": 100,
      "total_num": 1,
      "transfer_detail_list": [{
        "out_detail_no": "OUT_DETAIL_1",
        "transfer_amount": 100,
        "transfer_remark": "转账",
        "openid": "openid_1"
      }]
    }))
    .await
    .unwrap();
  assert_eq!(created.batch_id, "WX_BATCH_1");

  let queried = client
    .partner_transfer_query("WX_BATCH_1", &[("sub_mchid", "1900000109")])
    .await
    .unwrap();
  assert_eq!(queried.transfer_batch.as_ref().unwrap().batch_status, "FINISHED");
  assert_eq!(queried.transfer_detail_list[0].detail_id, "DETAIL_1");

  let by_out = client
    .partner_transfer_query_by_out_no("BATCH_1", &[("sub_mchid", "1900000109")])
    .await
    .unwrap();
  assert_eq!(by_out.offset, 0);

  let detail = client
    .partner_transfer_detail("WX_BATCH_1", "DETAIL_1")
    .await
    .unwrap();
  assert_eq!(detail.detail_status, "SUCCESS");
  assert_eq!(detail.transfer_amount, 100);
  let detail_out = client
    .partner_transfer_detail_by_out_no("BATCH_1", "OUT_DETAIL_1")
    .await
    .unwrap();
  assert_eq!(detail_out.out_detail_no, "OUT_DETAIL_1");

  {
    let captured = captured.lock().unwrap();
    let paths: Vec<(&str, &str)> = captured
      .iter()
      .map(|r| (r.method.as_str(), r.path.as_str()))
      .collect();
    assert_eq!(
      paths,
      vec![
        ("POST", "/v3/partner-transfer/batches"),
        (
          "GET",
          "/v3/partner-transfer/batches/batch-id/WX_BATCH_1?sub_mchid=1900000109"
        ),
        (
          "GET",
          "/v3/partner-transfer/batches/out-batch-no/BATCH_1?sub_mchid=1900000109"
        ),
        (
          "GET",
          "/v3/partner-transfer/batches/batch-id/WX_BATCH_1/details/detail-id/DETAIL_1"
        ),
        (
          "GET",
          "/v3/partner-transfer/batches/out-batch-no/BATCH_1/details/out-detail-no/OUT_DETAIL_1"
        ),
      ]
    );
  }

  // Validation.
  assert!(client.partner_transfer(serde_json::json!({})).await.is_err());
  assert!(client.partner_transfer_query("", &[]).await.is_err());
  assert!(client.partner_transfer_query_by_out_no("", &[]).await.is_err());
  assert!(client.partner_transfer_detail("", "D").await.is_err());
  assert!(client.partner_transfer_detail_by_out_no("B", "").await.is_err());
}

#[tokio::test]
async fn transfer_elecsign_flow() {
  let (state, captured) = setup_typed(vec![
    (
      200,
      r#"{"state":"ACCEPTED","create_time":"2024-01-01T12:00:00+08:00"}"#,
      "application/json",
    ),
    (
      200,
      r#"{"state":"ACCEPTED","create_time":"2024-01-01T12:00:00+08:00"}"#,
      "application/json",
    ),
    (
      200,
      r#"{"state":"FINISHED","create_time":"2024-01-01T12:00:00+08:00","update_time":"2024-01-01T12:05:00+08:00","hash_type":"SHA1","hash_value":"abc","download_url":"https://api.mch.weixin.qq.com/v3/transferdownload/signfile?token=t1"}"#,
      "application/json",
    ),
    (
      200,
      r#"{"state":"FINISHED","create_time":"2024-01-01T12:00:00+08:00","update_time":"2024-01-01T12:05:00+08:00","hash_type":"SHA1","hash_value":"def","download_url":"https://api.mch.weixin.qq.com/v3/transferdownload/signfile?token=t2"}"#,
      "application/json",
    ),
    (200, "PDFDATA", "application/pdf"),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let merchant_applied = client.transfer_elecsign_merchant("BILL_1").await.unwrap();
  assert_eq!(merchant_applied.state, "ACCEPTED");
  let wx_applied = client.transfer_elecsign("WX_BILL_1").await.unwrap();
  assert_eq!(wx_applied.state, "ACCEPTED");

  let merchant_query = client.transfer_elecsign_merchant_query("BILL_1").await.unwrap();
  assert_eq!(merchant_query.state, "FINISHED");
  assert_eq!(merchant_query.hash_value, "abc");
  assert!(merchant_query.download_url.contains("token=t1"));

  let wx_query = client.transfer_elecsign_query("WX_BILL_1").await.unwrap();
  assert_eq!(wx_query.hash_type, "SHA1");
  assert_eq!(
    wx_query.download_url,
    "https://api.mch.weixin.qq.com/v3/transferdownload/signfile?token=t2"
  );

  let pdf = client
    .transfer_elecsign_download(&format!("{base}/v3/transferdownload/signfile?token=t2"))
    .await
    .unwrap();
  assert_eq!(pdf, b"PDFDATA");

  {
    let captured = captured.lock().unwrap();
    let paths: Vec<(&str, &str)> = captured
      .iter()
      .map(|r| (r.method.as_str(), r.path.as_str()))
      .collect();
    assert_eq!(
      paths,
      vec![
        ("POST", "/v3/fund-app/mch-transfer/elecsign/out-bill-no"),
        ("POST", "/v3/fund-app/mch-transfer/elecsign/transfer-bill-no"),
        ("GET", "/v3/fund-app/mch-transfer/elecsign/out-bill-no/BILL_1"),
        (
          "GET",
          "/v3/fund-app/mch-transfer/elecsign/transfer-bill-no/WX_BILL_1"
        ),
        ("GET", "/v3/transferdownload/signfile?token=t2"),
      ]
    );
    let body: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
    assert_eq!(body["out_bill_no"], "BILL_1");
    let body2: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
    assert_eq!(body2["transfer_bill_no"], "WX_BILL_1");
  }

  // Validation.
  assert!(client.transfer_elecsign_merchant("").await.is_err());
  assert!(client.transfer_elecsign_merchant_query(" ").await.is_err());
  assert!(client.transfer_elecsign("").await.is_err());
  assert!(client.transfer_elecsign_query("").await.is_err());
  assert!(client.transfer_elecsign_download("").await.is_err());
}

#[tokio::test]
async fn qq_h5_transactions_sign_canonical_path() {
  let (state, captured) = setup(vec![
    (200, r#"{"h5_url":"https://wx.qq.com/h5?prepay=1"}"#),
    (200, r#"{"h5_url":"https://wx.qq.com/combine?prepay=2"}"#),
  ]);
  let base = spawn_mock(state).await;
  let config = WechatConfig::new(MCH_ID, APP_ID, SERIAL_NO, API_V3_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .base_url(&base)
    .qq_base_url(&base)
    .with_platform_key(PLATFORM_SERIAL, PLATFORM_PUBLIC)
    .unwrap();
  let client = WechatClient::new(config).unwrap();

  let h5 = client
    .qq_transaction_h5(
      "qq_appid_1",
      "ACCESS_TOKEN_1",
      "https://merchant.example.com/notify",
      serde_json::json!({
        "description": "QQ H5",
        "out_trade_no": "ORDER_QQ_1",
        "amount": { "total": 100, "currency": "CNY" },
        "scene_info": { "payer_client_ip": "127.0.0.1" }
      }),
    )
    .await
    .unwrap();
  assert_eq!(h5.h5_url, "https://wx.qq.com/h5?prepay=1");

  let combine = client
    .combine_qq_transaction_h5(
      "qq_appid_1",
      "ACCESS_TOKEN_1",
      "https://merchant.example.com/notify",
      serde_json::json!({
        "combine_out_trade_no": "COMBINE_QQ_1",
        "sub_orders": [{
          "mchid": MCH_ID,
          "out_trade_no": "SUB_1",
          "amount": { "total_amount": 100, "currency": "CNY" }
        }]
      }),
    )
    .await
    .unwrap();
  assert_eq!(combine.h5_url, "https://wx.qq.com/combine?prepay=2");

  {
    let captured = captured.lock().unwrap();
    let paths: Vec<&str> = captured.iter().map(|r| r.path.as_str()).collect();
    assert_eq!(
      paths,
      vec![
        "/wxpay/v3/pay/transactions/h5?appid=qq_appid_1&access_token=ACCESS_TOKEN_1&real_notify_url=https%3A%2F%2Fmerchant.example.com%2Fnotify",
        "/wxpay/v3/combine-transactions/h5?appid=qq_appid_1&access_token=ACCESS_TOKEN_1&real_notify_url=https%3A%2F%2Fmerchant.example.com%2Fnotify",
      ]
    );
    let body: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
    assert_eq!(body["mchid"], MCH_ID);
    let combine_body: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
    assert_eq!(combine_body["combine_mchid"], MCH_ID);
  }

  // Validation.
  assert!(
    client
      .qq_transaction_h5("", "T", "https://n", serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .qq_transaction_h5("A", "", "https://n", serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .qq_transaction_h5("A", "T", "", serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .combine_qq_transaction_h5("A", "", "https://n", serde_json::json!({}))
      .await
      .is_err()
  );
}

#[tokio::test]
async fn pay_sign_helpers_match_reference() {
  let client = client_for("http://127.0.0.1:1");

  let jsapi = client.pay_sign_of_jsapi(APP_ID, "prepay_1").unwrap();
  assert_eq!(jsapi.app_id, APP_ID);
  assert_eq!(jsapi.package, "prepay_id=prepay_1");
  assert_eq!(jsapi.sign_type, "RSA");
  let message = format!(
    "{APP_ID}\n{}\n{}\nprepay_id=prepay_1\n",
    jsapi.time_stamp, jsapi.nonce_str
  );
  RsaVerifier::from_pem(MERCHANT_PUBLIC)
    .unwrap()
    .verify(HashAlgorithm::Sha256, message.as_bytes(), &jsapi.pay_sign)
    .unwrap();

  let applet = client.pay_sign_of_applet(APP_ID, "prepay_1").unwrap();
  assert_eq!(applet.package, "prepay_id=prepay_1");
  assert_eq!(applet.sign_type, "RSA");

  let app = client.pay_sign_of_app(APP_ID, "prepay_2").unwrap();
  assert_eq!(app.appid, APP_ID);
  assert_eq!(app.partnerid, MCH_ID);
  assert_eq!(app.prepayid, "prepay_2");
  assert_eq!(app.package, "Sign=WXPay");
  let message = format!("{APP_ID}\n{}\n{}\nprepay_2\n", app.timestamp, app.noncestr);
  RsaVerifier::from_pem(MERCHANT_PUBLIC)
    .unwrap()
    .verify(HashAlgorithm::Sha256, message.as_bytes(), &app.sign)
    .unwrap();

  assert!(client.pay_sign_of_jsapi("", "prepay_1").is_err());
  assert!(client.pay_sign_of_jsapi(APP_ID, "").is_err());
  assert!(client.pay_sign_of_app("", "prepay_1").is_err());
  assert!(client.pay_sign_of_app(APP_ID, "").is_err());
  assert!(client.pay_sign_of_applet("", "prepay_1").is_err());
}

#[tokio::test]
async fn typed_direct_transactions_and_refunds() {
  let order_json = r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","out_trade_no":"ORDER_T1","transaction_id":"4200000101","trade_type":"NATIVE","trade_state":"SUCCESS","trade_state_desc":"支付成功","bank_type":"OTHERS","attach":"a","success_time":"2024-01-01T12:00:00+08:00","payer":{"openid":"o1"},"amount":{"total":123,"payer_total":100,"currency":"CNY"},"promotion_detail":[{"coupon_id":"C1"}]}"#;
  let refund_json = r#"{"refund_id":"5000000001","out_refund_no":"REFUND_T1","transaction_id":"4200000101","out_trade_no":"ORDER_T1","channel":"ORIGINAL","user_received_account":"支付用户零钱","success_time":"2024-01-02T12:00:00+08:00","create_time":"2024-01-02T11:59:00+08:00","status":"SUCCESS","funds_account":"AVAILABLE","amount":{"total":123,"refund":23,"from":[{"account":"AVAILABLE","amount":23}],"payer_total":100,"payer_refund":20,"settlement_refund":20,"settlement_total":100,"discount_refund":3,"currency":"CNY","refund_fee":1},"promotion_detail":[{"promotion_id":"P1","scope":"GLOBAL","type":"COUPON","amount":3,"refund_amount":3,"goods_detail":[{"merchant_goods_id":"G1","wechatpay_goods_id":"WG1","goods_name":"goods","unit_price":123,"refund_amount":3,"refund_quantity":1}]}]}"#;
  let (state, captured) = setup(vec![
    (200, r#"{"code_url":"weixin://wxpay/bizpayurl?pr=t1"}"#),
    (200, r#"{"prepay_id":"wx_prepay_t1"}"#),
    (200, r#"{"prepay_id":"wx_prepay_t2"}"#),
    (200, r#"{"h5_url":"https://wx.tenpay.com/t1"}"#),
    (200, order_json),
    (200, order_json),
    (204, ""),
    (200, refund_json),
    (200, refund_json),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // Native / JSAPI / App / H5 prepay fill appid + mchid defaults.
  let native = client
    .native_prepay(serde_json::json!({
      "out_trade_no": "ORDER_T1",
      "description": "测试",
      "notify_url": "https://example.com/notify",
      "amount": {"total": 123, "currency": "CNY"}
    }))
    .await
    .unwrap();
  assert_eq!(native.code_url, "weixin://wxpay/bizpayurl?pr=t1");

  let jsapi = client
    .jsapi_prepay(serde_json::json!({
      "out_trade_no": "ORDER_T1",
      "description": "测试",
      "notify_url": "https://example.com/notify",
      "amount": {"total": 123, "currency": "CNY"},
      "payer": {"openid": "o1"}
    }))
    .await
    .unwrap();
  assert_eq!(jsapi.prepay_id, "wx_prepay_t1");

  let app = client
    .app_prepay(serde_json::json!({
      "out_trade_no": "ORDER_T1",
      "description": "测试",
      "notify_url": "https://example.com/notify",
      "amount": {"total": 123, "currency": "CNY"}
    }))
    .await
    .unwrap();
  assert_eq!(app.prepay_id, "wx_prepay_t2");

  let h5 = client
    .h5_prepay(serde_json::json!({
      "out_trade_no": "ORDER_T1",
      "description": "测试",
      "notify_url": "https://example.com/notify",
      "amount": {"total": 123, "currency": "CNY"},
      "scene_info": {"payer_client_ip": "127.0.0.1", "h5_info": {"type": "Wap"}}
    }))
    .await
    .unwrap();
  assert_eq!(h5.h5_url, "https://wx.tenpay.com/t1");

  // Typed order queries.
  let by_tx: QueryOrderResponse = client.query_order_by_transaction_id("4200000101").await.unwrap();
  assert_eq!(by_tx.out_trade_no, "ORDER_T1");
  assert_eq!(by_tx.transaction_id, "4200000101");
  assert_eq!(by_tx.trade_state, "SUCCESS");
  assert_eq!(by_tx.payer.as_ref().unwrap().openid, "o1");
  assert_eq!(by_tx.amount.as_ref().unwrap().total, 123);
  assert_eq!(by_tx.promotion_detail[0]["coupon_id"], "C1");

  let by_no = client.query_order_by_out_trade_no("ORDER_T1").await.unwrap();
  assert_eq!(by_no.out_trade_no, "ORDER_T1");
  assert_eq!(by_no.bank_type.as_deref(), Some("OTHERS"));

  client.close_order("ORDER_T1").await.unwrap();

  // Typed refund apply + query.
  let refund = client
    .refund_order(serde_json::json!({
      "out_trade_no": "ORDER_T1",
      "out_refund_no": "REFUND_T1",
      "reason": "退款",
      "amount": {"refund": 23, "total": 123, "currency": "CNY"}
    }))
    .await
    .unwrap();
  assert_eq!(refund.refund_id, "5000000001");
  assert_eq!(refund.out_refund_no, "REFUND_T1");
  assert_eq!(refund.status, "SUCCESS");
  let amount = refund.amount.as_ref().unwrap();
  assert_eq!(amount.total, 123);
  assert_eq!(amount.refund, 23);
  assert_eq!(amount.from[0].account, "AVAILABLE");
  assert_eq!(amount.from[0].amount, 23);
  assert_eq!(amount.refund_fee, 1);
  assert_eq!(refund.promotion_detail[0].promotion_id, "P1");
  assert_eq!(refund.promotion_detail[0].promotion_type, "COUPON");
  assert_eq!(refund.promotion_detail[0].refund_amount, 3);
  assert_eq!(refund.promotion_detail[0].goods_detail[0].merchant_goods_id, "G1");
  assert_eq!(
    refund.promotion_detail[0].goods_detail[0]
      .wechatpay_goods_id
      .as_deref(),
    Some("WG1")
  );

  let queried: RefundOrderResponse = client.refund_query("REFUND_T1").await.unwrap();
  assert_eq!(queried.status, "SUCCESS");
  assert_eq!(queried.amount.as_ref().unwrap().payer_refund, 20);

  // Validation.
  assert!(
    client
      .native_prepay(serde_json::json!({"description": "x"}))
      .await
      .is_err()
  );
  assert!(
    client
      .native_prepay(serde_json::json!("not-an-object"))
      .await
      .is_err()
  );
  assert!(
    client
      .jsapi_prepay(serde_json::json!({"out_trade_no": "1", "description": "x", "amount": {"total": 1}}))
      .await
      .is_err()
  );
  assert!(
    client
      .h5_prepay(serde_json::json!({"out_trade_no": "1", "description": "x", "amount": {"total": 1}}))
      .await
      .is_err()
  );
  assert!(client.query_order_by_transaction_id("").await.is_err());
  assert!(client.query_order_by_out_trade_no("").await.is_err());
  assert!(client.close_order("").await.is_err());
  assert!(
    client
      .refund_order(serde_json::json!({"out_refund_no": "R1", "amount": {"refund": 1}}))
      .await
      .is_err()
  );
  assert!(
    client
      .refund_order(serde_json::json!({"out_trade_no": "O1", "amount": {"refund": 1}}))
      .await
      .is_err()
  );
  assert!(
    client
      .refund_order(serde_json::json!({"out_trade_no": "O1", "out_refund_no": "R1"}))
      .await
      .is_err()
  );
  assert!(
    client
      .refund_order(
        serde_json::json!({"transaction_id": "T1", "out_refund_no": "R1", "amount": {"refund": 1}})
      )
      .await
      .is_ok()
  );
  assert!(client.refund_query("").await.is_err());

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].path, "/v3/pay/transactions/native");
    let body: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
    assert_eq!(body["appid"], APP_ID);
    assert_eq!(body["mchid"], MCH_ID);
    assert_eq!(captured[1].path, "/v3/pay/transactions/jsapi");
    assert_eq!(captured[2].path, "/v3/pay/transactions/app");
    assert_eq!(captured[3].path, "/v3/pay/transactions/h5");
    assert_eq!(
      captured[4].path,
      "/v3/pay/transactions/id/4200000101?mchid=1900000001"
    );
    assert_eq!(
      captured[5].path,
      "/v3/pay/transactions/out-trade-no/ORDER_T1?mchid=1900000001"
    );
    assert_eq!(
      captured[6].path,
      "/v3/pay/transactions/out-trade-no/ORDER_T1/close"
    );
    let close_body: serde_json::Value = serde_json::from_str(&captured[6].body).unwrap();
    assert_eq!(close_body["mchid"], MCH_ID);
    assert_eq!(captured[7].method, "POST");
    assert_eq!(captured[7].path, "/v3/refund/domestic/refunds");
    let refund_body: serde_json::Value = serde_json::from_str(&captured[7].body).unwrap();
    assert_eq!(refund_body["out_refund_no"], "REFUND_T1");
    assert_eq!(refund_body["amount"]["refund"], 23);
    assert_eq!(captured[8].method, "GET");
    assert_eq!(captured[8].path, "/v3/refund/domestic/refunds/REFUND_T1");
  }
}

#[tokio::test]
async fn score_pay_sign_aliases_and_standalone_crypto() {
  let client = client_for("http://127.0.0.1:1");
  let params = client.pay_sign_of_app_score("prepay_id=wx_app").unwrap();
  assert_eq!(params.mch_id, MCH_ID);
  assert_eq!(params.package, "prepay_id=wx_app");
  assert_eq!(params.sign_type, "HMAC-SHA256");
  assert_eq!(params.sign.len(), 64);
  assert_eq!(
    client.pay_sign_of_jsapi_score("prepay_id=wx_app").unwrap().mch_id,
    MCH_ID
  );
  assert_eq!(
    client
      .pay_sign_of_applet_score("prepay_id=wx_app")
      .unwrap()
      .mch_id,
    MCH_ID
  );
  assert!(client.pay_sign_of_app_score("").is_err());

  // Explicit mch_id override.
  let custom = client
    .score_pay_params_for("1900000002", "prepay_id=wx_x")
    .unwrap();
  assert_eq!(custom.mch_id, "1900000002");
  assert_eq!(custom.package, "prepay_id=wx_x");
  let defaulted = client.score_pay_params_for("", "prepay_id=wx_y").unwrap();
  assert_eq!(defaulted.mch_id, MCH_ID);

  // Standalone RSA-OAEP encrypt/decrypt helpers (gopay V3EncryptText / V3DecryptText).
  let ciphertext = rspay_wechat::encrypt_text(PLATFORM_PUBLIC, "张三").unwrap();
  let plaintext = rspay_wechat::decrypt_text(PLATFORM_PRIVATE, &ciphertext).unwrap();
  assert_eq!(plaintext, "张三");
  assert!(rspay_wechat::encrypt_text("not-a-key", "x").is_err());
  assert!(rspay_wechat::decrypt_text(PLATFORM_PRIVATE, "not-base64!").is_err());
}
