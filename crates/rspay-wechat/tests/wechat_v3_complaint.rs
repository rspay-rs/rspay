//! End-to-end tests for WeChat Pay API v3 consumer complaint (消费者投诉) APIs.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
use rspay_wechat::{
  ComplaintCompleteRequest, ComplaintImmediateServiceRequest, ComplaintResponseRequest,
  ComplaintUpdateRefundProgressRequest, WechatClient, WechatConfig,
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
  let body_text = if content_type.starts_with("multipart/form-data") {
    // For multipart requests, verify the signature over the raw bytes as UTF-8
    // (the test image is ASCII).
    String::from_utf8_lossy(&body).into_owned()
  } else {
    String::from_utf8_lossy(&body).into_owned()
  };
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
  let message = format!("{timestamp}\n{nonce}\n{response_body}\n");
  let signature = state
    .platform_signer
    .sign(HashAlgorithm::Sha256, message.as_bytes())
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

fn client_for(base_url: &str) -> WechatClient {
  let config = WechatConfig::new(MCH_ID, APP_ID, SERIAL_NO, API_V3_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .base_url(base_url)
    .with_platform_key(PLATFORM_SERIAL, PLATFORM_PUBLIC)
    .unwrap();
  WechatClient::new(config).unwrap()
}

#[tokio::test]
async fn complaint_notify_url_lifecycle() {
  let response = r#"{"mchid":"1900000001","url":"https://merchant.example.com/complaint/notify"}"#;
  let updated_response = r#"{"mchid":"1900000001","url":"https://merchant.example.com/complaint/notify2"}"#;
  let (state, captured) = setup(vec![
    (200, response),
    (200, response),
    (200, updated_response),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .complaint_notify_url_create("https://merchant.example.com/complaint/notify")
    .await
    .unwrap();
  assert_eq!(created.url, "https://merchant.example.com/complaint/notify");
  assert_eq!(created.mchid, MCH_ID);

  let queried = client.complaint_notify_url_query().await.unwrap();
  assert_eq!(queried.url, created.url);

  let updated = client
    .complaint_notify_url_update("https://merchant.example.com/complaint/notify2")
    .await
    .unwrap();
  assert_eq!(updated.url, "https://merchant.example.com/complaint/notify2");

  client.complaint_notify_url_delete().await.unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/merchant-service/complaint-notifications");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["url"], "https://merchant.example.com/complaint/notify");
  assert_eq!(captured[1].method, "GET");
  assert_eq!(captured[2].method, "PUT");
  assert_eq!(captured[3].method, "DELETE");
}

#[tokio::test]
async fn complaint_list_detail_and_negotiation_history() {
  let list = r#"{"data":[{"complaint_id":"COMPLAINT_1","complaint_time":"2024-01-01T12:00:00.120+08:00","complaint_detail":"商品未收到","complaint_state":"PENDING","payer_phone":"encrypted","complaint_order_info":[{"transaction_id":"4200000001","out_trade_no":"ORDER_1","amount":100}],"complaint_full_refunded":false,"incoming_user_response":true,"user_complaint_times":1,"complaint_media_list":[{"media_type":"IMAGE","media_url":["https://example.com/a.jpg"]}],"problem_description":"未收到货","problem_type":"DELIVERY","apply_refund_amount":100,"user_tag_list":["tag1"],"in_platform_service":false,"need_immediate_service":true}],"limit":10,"offset":0,"total_count":1}"#;
  let detail = r#"{"complaint_id":"COMPLAINT_1","complaint_time":"2024-01-01T12:00:00.120+08:00","complaint_detail":"商品未收到","complainted_mchid":"1900000001","complaint_state":"PENDING","payer_openid":"o_openid_1","complaint_order_info":[{"transaction_id":"4200000001","out_trade_no":"ORDER_1","amount":100}],"service_order_info":[{"order_id":"SERVICE_ORDER_1","out_order_no":"OUT_SERVICE_1","state":"DONE"}],"complaint_full_refunded":false,"incoming_user_response":true,"user_complaint_times":1,"problem_description":"未收到货","problem_type":"DELIVERY","apply_refund_amount":100,"user_tag_list":["tag1"],"additional_info":{"type":"SHARE_POWER_TYPE","share_power_info":{"return_time":"2024-01-01T13:00:00+08:00","return_address_info":{"is_returned_to_same_machine":true}}}}"#;
  let history = r#"{"data":[{"log_id":"LOG_1","operator":"商户","operate_time":"2024-01-01T12:30:00+08:00","operate_type":"USER_CREATE_COMPLAINT","operate_details":"用户发起投诉","image_list":["https://example.com/b.jpg"]}],"limit":10,"offset":0,"total_count":1}"#;
  let (state, captured) = setup(vec![(200, list), (200, detail), (200, history)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let complaints = client
    .complaint_list(&[
      ("limit", "10"),
      ("offset", "0"),
      ("begin_date", "2024-01-01"),
      ("end_date", "2024-01-31"),
    ])
    .await
    .unwrap();
  assert_eq!(complaints.total_count, 1);
  assert_eq!(complaints.data.len(), 1);
  let item = &complaints.data[0];
  assert_eq!(item.complaint_id, "COMPLAINT_1");
  assert_eq!(item.complaint_state, "PENDING");
  assert_eq!(item.complaint_order_info[0].out_trade_no, "ORDER_1");
  assert_eq!(
    item.complaint_media_list[0].media_url,
    vec!["https://example.com/a.jpg"]
  );
  assert!(item.need_immediate_service);
  assert!(item.incoming_user_response);

  let detail = client.complaint_detail("COMPLAINT_1").await.unwrap();
  assert_eq!(detail.complained_mchid, MCH_ID);
  assert_eq!(detail.payer_openid, "o_openid_1");
  assert_eq!(detail.service_order_info[0].state, "DONE");
  assert!(
    detail
      .additional_info
      .as_ref()
      .unwrap()
      .share_power_info
      .as_ref()
      .unwrap()
      .return_address_info
      .as_ref()
      .unwrap()
      .is_returned_to_same_machine
  );

  let history = client
    .complaint_negotiation_history("COMPLAINT_1", &[("limit", "10"), ("offset", "0")])
    .await
    .unwrap();
  assert_eq!(history.total_count, 1);
  assert_eq!(history.data[0].log_id, "LOG_1");
  assert_eq!(history.data[0].operate_type, "USER_CREATE_COMPLAINT");

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].path,
    "/v3/merchant-service/complaints-v2?limit=10&offset=0&begin_date=2024-01-01&end_date=2024-01-31"
  );
  assert_eq!(captured[1].path, "/v3/merchant-service/complaints-v2/COMPLAINT_1");
  assert_eq!(
    captured[2].path,
    "/v3/merchant-service/complaints-v2/COMPLAINT_1/negotiation-historys?limit=10&offset=0"
  );
}

#[tokio::test]
async fn complaint_response_complete_refund_and_immediate_service() {
  let (state, captured) = setup(vec![
    (204, ""),
    (204, ""),
    (204, ""),
    (204, ""),
    (200, r#"{"log_id":"LOG_2"}"#),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  client
    .complaint_response(
      "COMPLAINT_1",
      &ComplaintResponseRequest {
        complained_mchid: MCH_ID.into(),
        response_content: "已为您安排补发".into(),
        response_images: vec!["MEDIA_1".into()],
        customer_pending: false,
        response_type: None,
        ..ComplaintResponseRequest::default()
      },
    )
    .await
    .unwrap();

  client
    .complaint_complete(
      "COMPLAINT_1",
      &ComplaintCompleteRequest {
        complained_mchid: MCH_ID.into(),
        complete_type: Some("REFUND".into()),
        ..ComplaintCompleteRequest::default()
      },
    )
    .await
    .unwrap();

  client
    .complaint_update_refund_progress(
      "COMPLAINT_1",
      &ComplaintUpdateRefundProgressRequest {
        action: "APPROVE".into(),
        reject_reason: None,
        refund_amount: Some(100),
        launch_refund_reason: Some("用户投诉退款".into()),
        ..ComplaintUpdateRefundProgressRequest::default()
      },
    )
    .await
    .unwrap();

  client
    .complaint_update_refund_progress(
      "COMPLAINT_1",
      &ComplaintUpdateRefundProgressRequest {
        action: "REJECT".into(),
        reject_reason: Some("不符合退款条件".into()),
        refund_amount: None,
        launch_refund_reason: None,
        ..ComplaintUpdateRefundProgressRequest::default()
      },
    )
    .await
    .unwrap();

  let immediate = client
    .complaint_response_immediate_service(
      "COMPLAINT_1",
      &ComplaintImmediateServiceRequest {
        complained_mchid: MCH_ID.into(),
        message: serde_json::json!({
          "blocks": [{ "type": "TEXT", "text": { "content": "您好，已为您处理" } }]
        }),
        message_sender_identity: "MCH".into(),
        idempotent_id: "IDEMPOTENT_1".into(),
        ..ComplaintImmediateServiceRequest::default()
      },
    )
    .await
    .unwrap();
  assert_eq!(immediate.log_id, "LOG_2");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(
    captured[0].path,
    "/v3/merchant-service/complaints-v2/COMPLAINT_1/response"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["complainted_mchid"], MCH_ID);
  assert_eq!(sent["response_content"], "已为您安排补发");
  assert_eq!(sent["response_images"][0], "MEDIA_1");

  assert_eq!(
    captured[1].path,
    "/v3/merchant-service/complaints-v2/COMPLAINT_1/complete"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["complete_type"], "REFUND");

  assert_eq!(
    captured[2].path,
    "/v3/merchant-service/complaints-v2/COMPLAINT_1/update-refund-progress"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(sent["action"], "APPROVE");
  assert_eq!(sent["refund_amount"], 100);
  assert_eq!(sent["launch_refund_reason"], "用户投诉退款");

  let sent: serde_json::Value = serde_json::from_str(&captured[3].body).unwrap();
  assert_eq!(sent["action"], "REJECT");
  assert_eq!(sent["reject_reason"], "不符合退款条件");

  assert_eq!(
    captured[4].path,
    "/v3/merchant-service/complaints-v2/COMPLAINT_1/response-immediate-service"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[4].body).unwrap();
  assert_eq!(sent["idempotent_id"], "IDEMPOTENT_1");
  assert_eq!(sent["message"]["blocks"][0]["type"], "TEXT");
  assert_eq!(sent["message_sender_identity"], "MCH");
}

#[tokio::test]
async fn complaint_image_upload_and_download() {
  let image_bytes = b"PNGDATA";
  let (state, captured) = setup(vec![(200, r#"{"media_id":"MEDIA_1"}"#), (200, "PNGDATA")]);
  {
    let mut responses = state.responses.lock().unwrap();
    responses[1].2 = "image/png".to_string();
  }
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let uploaded = client
    .complaint_upload_image("evidence.png", "deadbeef", "image/png", image_bytes)
    .await
    .unwrap();
  assert_eq!(uploaded.media_id, "MEDIA_1");

  let downloaded = client.complaint_image("MEDIA_1").await.unwrap();
  assert_eq!(downloaded, image_bytes);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/merchant-service/images/upload");
  assert!(
    captured[0]
      .content_type
      .starts_with("multipart/form-data; boundary=")
  );
  assert!(captured[0].body.contains("name=\"meta\""));
  assert!(captured[0].body.contains("\"filename\":\"evidence.png\""));
  assert!(
    captured[0]
      .body
      .contains("name=\"file\"; filename=\"evidence.png\"")
  );
  assert!(captured[0].body.contains("PNGDATA"));
  assert_eq!(captured[1].method, "GET");
  assert_eq!(captured[1].path, "/v3/merchant-service/images/MEDIA_1");
}

#[tokio::test]
async fn complaint_validation() {
  let (state, _captured) = setup(vec![(200, "{}")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(client.complaint_notify_url_create("").await.is_err());
  assert!(client.complaint_notify_url_update(" ").await.is_err());
  assert!(client.complaint_detail("").await.is_err());
  assert!(client.complaint_negotiation_history("", &[]).await.is_err());
  assert!(
    client
      .complaint_response(
        "C1",
        &ComplaintResponseRequest {
          complained_mchid: String::new(),
          response_content: "x".into(),
          ..ComplaintResponseRequest::default()
        }
      )
      .await
      .is_err()
  );
  assert!(
    client
      .complaint_response(
        "C1",
        &ComplaintResponseRequest {
          complained_mchid: MCH_ID.into(),
          response_content: String::new(),
          ..ComplaintResponseRequest::default()
        }
      )
      .await
      .is_err()
  );
  assert!(
    client
      .complaint_complete(
        "C1",
        &ComplaintCompleteRequest {
          complained_mchid: String::new(),
          complete_type: None,
          ..ComplaintCompleteRequest::default()
        }
      )
      .await
      .is_err()
  );
  assert!(
    client
      .complaint_update_refund_progress(
        "C1",
        &ComplaintUpdateRefundProgressRequest {
          action: "APPROVE".into(),
          refund_amount: None,
          ..ComplaintUpdateRefundProgressRequest::default()
        }
      )
      .await
      .is_err()
  );
  assert!(
    client
      .complaint_update_refund_progress(
        "C1",
        &ComplaintUpdateRefundProgressRequest {
          action: "REJECT".into(),
          reject_reason: None,
          ..ComplaintUpdateRefundProgressRequest::default()
        }
      )
      .await
      .is_err()
  );
  assert!(
    client
      .complaint_update_refund_progress(
        "C1",
        &ComplaintUpdateRefundProgressRequest {
          action: "OTHER".into(),
          ..ComplaintUpdateRefundProgressRequest::default()
        }
      )
      .await
      .is_err()
  );
  assert!(
    client
      .complaint_upload_image("", "sha", "image/png", b"x")
      .await
      .is_err()
  );
  assert!(
    client
      .complaint_upload_image("a.png", "sha", "image/png", b"")
      .await
      .is_err()
  );
  assert!(client.complaint_image("").await.is_err());
  assert!(
    client
      .complaint_response_immediate_service(
        "C1",
        &ComplaintImmediateServiceRequest {
          complained_mchid: MCH_ID.into(),
          message: serde_json::json!({}),
          message_sender_identity: "MCH".into(),
          idempotent_id: String::new(),
          ..ComplaintImmediateServiceRequest::default()
        }
      )
      .await
      .is_err()
  );
}
