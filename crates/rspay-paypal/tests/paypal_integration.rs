//! End-to-end tests for `rspay-paypal` against a local mock PayPal REST API.

use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::{
  Amount, CreatePaymentRequest, NotifyRequest, PaymentChannel, PaymentPayload, PaymentScene,
  QueryPaymentRequest, RefundRequest, RefundState, TradeState,
};
use rspay_paypal::{Patch, PaypalClient, PaypalConfig, ShipItem, TrackingRequest};

const CLIENT_ID: &str = "client-id-123";
const CLIENT_SECRET: &str = "client-secret-456";
const WEBHOOK_ID: &str = "WH-123456789";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  authorization: String,
  body: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  responses: Arc<Mutex<Vec<(u16, String)>>>,
  content_type: String,
}

async fn mock_api(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let method = req.method().clone();
  let uri = req.uri().clone();
  let headers = req.hyper().headers().clone();
  let body = req.bytes().await.unwrap();
  let path = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path,
    authorization: headers
      .get("authorization")
      .and_then(|v| v.to_str().ok())
      .unwrap_or_default()
      .to_string(),
    body: String::from_utf8_lossy(&body).into_owned(),
  });
  let (status, body) = {
    let mut responses = state.responses.lock().unwrap();
    if responses.len() > 1 {
      responses.remove(0)
    } else {
      responses.first().cloned().unwrap_or((200, "{}".to_string()))
    }
  };
  Response::builder()
    .status(StatusCode::from_u16(status).unwrap())
    .header_str("content-type", state.content_type.clone())
    .body(desirable::Body::from(body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_api);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

type Responses = Arc<Mutex<Vec<(u16, String)>>>;

fn setup(responses: Vec<(u16, &str)>) -> (MockState, Captured, Responses) {
  setup_with_content_type(responses, "application/json")
}

fn setup_with_content_type(
  responses: Vec<(u16, &str)>,
  content_type: &str,
) -> (MockState, Captured, Responses) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let responses: Arc<Mutex<Vec<(u16, String)>>> = Arc::new(Mutex::new(
    responses
      .into_iter()
      .map(|(status, body)| (status, body.to_string()))
      .collect(),
  ));
  let state = MockState {
    captured: captured.clone(),
    responses: responses.clone(),
    content_type: content_type.to_string(),
  };
  (state, captured, responses)
}

async fn client_for(base_url: &str) -> PaypalClient {
  let config = PaypalConfig::new(CLIENT_ID, CLIENT_SECRET)
    .unwrap()
    .base_url(base_url)
    .webhook_id(WEBHOOK_ID)
    .auto_refresh_token(false);
  PaypalClient::new(config).await.unwrap()
}

const TOKEN_RESPONSE: &str = r#"{"scope":"https://uri.paypal.com/services/payments/payment","access_token":"A21AA-token","token_type":"Bearer","app_id":"APP-80W284485P519543T","expires_in":32400,"nonce":"nonce"}"#;

#[tokio::test]
async fn oauth_token_is_requested_with_basic_auth() {
  let (state, captured, _responses) = setup(vec![(200, TOKEN_RESPONSE)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;
  assert_eq!(client.config().client_id(), CLIENT_ID);
  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v1/oauth2/token");
  // Basic base64("client-id-123:client-secret-456")
  let expected = base64_encode(format!("{CLIENT_ID}:{CLIENT_SECRET}").as_bytes());
  assert_eq!(captured[0].authorization, format!("Basic {expected}"));
  assert_eq!(captured[0].body, "grant_type=client_credentials");
}

#[tokio::test]
async fn create_order_and_capture_payment() {
  let order_response = r#"{"id":"5O190127TN364715T","status":"CREATED","intent":"CAPTURE","purchase_units":[{"reference_id":"ORDER_1","amount":{"currency_code":"USD","value":"8.00"}}],"links":[{"href":"https://www.paypal.com/checkoutnow?token=5O190127TN364715T","rel":"approve","method":"GET"},{"href":"https://api-m.paypal.com/v2/checkout/orders/5O190127TN364715T","rel":"self","method":"GET"}],"create_time":"2024-01-01T12:00:00Z"}"#;
  let (state, captured, responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (201, order_response),
    (201, order_response),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_yuan_str("8.00").unwrap(),
    "Test order",
    PaymentScene::H5,
  )
  .with_return_url("https://merchant.example.com/return");
  let resp = client.create_payment(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_1");
  match resp.payload {
    PaymentPayload::RedirectUrl { url } => {
      assert_eq!(url, "https://www.paypal.com/checkoutnow?token=5O190127TN364715T");
    }
    other => panic!("unexpected payload: {other:?}"),
  }

  // Capture via the Payments channel is done with the raw API: verify the
  // request body sent for create_order.
  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[1].method, "POST");
    assert_eq!(captured[1].path, "/v2/checkout/orders");
    assert_eq!(captured[1].authorization, "Bearer A21AA-token");
    let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
    assert_eq!(sent["intent"], "CAPTURE");
    assert_eq!(sent["purchase_units"][0]["reference_id"], "ORDER_1");
    assert_eq!(sent["purchase_units"][0]["amount"]["currency_code"], "USD");
    assert_eq!(sent["purchase_units"][0]["amount"]["value"], "8.00");
    assert_eq!(
      sent["application_context"]["return_url"],
      "https://merchant.example.com/return"
    );
  }

  // Direct order capture API call.
  let captured_order = r#"{"id":"5O190127TN364715T","status":"COMPLETED","intent":"CAPTURE","purchase_units":[{"reference_id":"ORDER_1","amount":{"currency_code":"USD","value":"8.00"},"payments":{"captures":[{"id":"CAP-1","status":"COMPLETED","amount":{"currency_code":"USD","value":"8.00"}}]}}]}"#;
  responses
    .lock()
    .unwrap()
    .insert(0, (201, captured_order.to_string()));
  let captured_resp = client.order_capture("5O190127TN364715T", None).await.unwrap();
  assert_eq!(captured_resp.status, "COMPLETED");
  let captured = captured.lock().unwrap();
  assert_eq!(captured[2].path, "/v2/checkout/orders/5O190127TN364715T/capture");
}

#[tokio::test]
async fn order_detail_and_patch_update() {
  let order = r#"{"id":"ORDER_2","status":"APPROVED","intent":"AUTHORIZE","purchase_units":[{"reference_id":"REF_2","invoice_id":"INV_2","amount":{"currency_code":"EUR","value":"12.34"}}],"payer":{"email_address":"buyer@example.com"}}"#;
  let (state, captured, _responses) = setup(vec![(200, TOKEN_RESPONSE), (200, order), (204, "")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let query = client
    .query_payment(&QueryPaymentRequest::by_trade_no("ORDER_2"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Pending);
  assert_eq!(query.trade_no.as_deref(), Some("ORDER_2"));
  assert_eq!(query.out_trade_no, "REF_2");
  assert_eq!(query.total_amount, Some(Amount::from_cents(1234)));
  assert_eq!(query.payer.as_deref(), Some("buyer@example.com"));

  let patches = vec![
    Patch::replace(
      "/purchase_units/@reference_id=='REF_2'/description",
      serde_json::json!("updated"),
    ),
    Patch::add(
      "/purchase_units/@reference_id=='REF_2'/custom_id",
      serde_json::json!("c1"),
    ),
  ];
  client.update_order("ORDER_2", &patches).await.unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].method, "GET");
  assert_eq!(captured[1].path, "/v2/checkout/orders/ORDER_2");
  assert_eq!(captured[2].method, "PATCH");
  let sent: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(sent[0]["op"], "replace");
  assert_eq!(sent[1]["op"], "add");
}

#[tokio::test]
async fn refund_flow_maps_capture_refund_to_unified_types() {
  let refund_response = r#"{"id":"REFUND-1","status":"COMPLETED","amount":{"currency_code":"USD","value":"2.50"},"invoice_id":"INV_3","note_to_payer":"partial refund","create_time":"2024-01-01T12:00:00Z"}"#;
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (201, refund_response),
    (200, refund_response),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let mut request = RefundRequest::new("CAPTURE-1", "REFUND-1", Amount::from_cents(250));
  request.reason = Some("partial refund".into());
  let refund = client.refund(&request).await.unwrap();
  assert_eq!(refund.state, RefundState::Success);
  assert_eq!(refund.refund_amount, Amount::from_cents(250));
  assert_eq!(refund.refund_id.as_deref(), Some("REFUND-1"));

  let query = client
    .query_refund(&rspay_core::QueryRefundRequest {
      out_trade_no: "CAPTURE-1".into(),
      out_refund_no: "REFUND-1".into(),
    })
    .await
    .unwrap();
  assert_eq!(query.state, RefundState::Success);
  assert_eq!(query.refund_amount, Some(Amount::from_cents(250)));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v2/payments/captures/CAPTURE-1/refund");
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["amount"]["value"], "2.50");
  assert_eq!(sent["note_to_payer"], "partial refund");
  assert_eq!(captured[2].path, "/v2/payments/refunds/REFUND-1");
}

#[tokio::test]
async fn webhook_signature_verification_and_event_mapping() {
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (200, r#"{"verification_status":"SUCCESS"}"#),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let event = serde_json::json!({
    "id": "WH-EVT-1",
    "create_time": "2024-01-01T12:00:00Z",
    "resource_type": "capture",
    "event_type": "PAYMENT.CAPTURE.COMPLETED",
    "resource": {
      "id": "CAPTURE-1",
      "status": "COMPLETED",
      "invoice_id": "ORDER_9",
      "amount": { "currency_code": "USD", "value": "8.00" }
    }
  });
  let body = serde_json::to_vec(&event).unwrap();
  let mut headers = std::collections::HashMap::new();
  headers.insert("PAYPAL-AUTH-ALGO".to_string(), "SHA256withRSA".to_string());
  headers.insert(
    "PAYPAL-CERT-URL".to_string(),
    "https://api.paypal.com/cert".to_string(),
  );
  headers.insert("PAYPAL-TRANSMISSION-ID".to_string(), "tx-1".to_string());
  headers.insert("PAYPAL-TRANSMISSION-SIG".to_string(), "sig".to_string());
  headers.insert(
    "PAYPAL-TRANSMISSION-TIME".to_string(),
    "2024-01-01T12:00:00Z".to_string(),
  );
  let request = NotifyRequest::new(headers, body);

  let notify = client.verify_notify_async(&request).await.unwrap();
  assert_eq!(notify.channel, "paypal");
  assert_eq!(notify.event_type, "PAYMENT.CAPTURE.COMPLETED");
  assert_eq!(notify.out_trade_no, "ORDER_9");
  assert_eq!(notify.trade_no.as_deref(), Some("CAPTURE-1"));
  assert_eq!(notify.state, TradeState::Paid);
  assert_eq!(notify.total_amount, Some(Amount::from_cents(800)));
  assert_eq!(notify.notify_id.as_deref(), Some("WH-EVT-1"));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v1/notifications/verify-webhook-signature");
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["webhook_id"], WEBHOOK_ID);
  assert_eq!(sent["transmission_id"], "tx-1");
  assert_eq!(sent["auth_algo"], "SHA256withRSA");
  assert_eq!(sent["webhook_event"]["event_type"], "PAYMENT.CAPTURE.COMPLETED");
}

#[tokio::test]
async fn verify_webhook_notify_returns_typed_event() {
  let (state, _captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (200, r#"{"verification_status":"SUCCESS"}"#),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let event = serde_json::json!({
    "id": "WH-EVT-TYPED",
    "create_time": "2024-01-01T12:00:00Z",
    "resource_type": "capture",
    "event_type": "PAYMENT.CAPTURE.COMPLETED",
    "summary": "Payment completed",
    "resource": {
      "id": "CAPTURE-TYPED",
      "status": "COMPLETED",
      "invoice_id": "ORDER_TYPED",
      "amount": { "currency_code": "USD", "value": "12.34" }
    }
  });
  let body = serde_json::to_vec(&event).unwrap();
  let mut headers = std::collections::HashMap::new();
  headers.insert("PAYPAL-AUTH-ALGO".to_string(), "SHA256withRSA".to_string());
  headers.insert(
    "PAYPAL-CERT-URL".to_string(),
    "https://api.paypal.com/cert".to_string(),
  );
  headers.insert("PAYPAL-TRANSMISSION-ID".to_string(), "tx-typed".to_string());
  headers.insert("PAYPAL-TRANSMISSION-SIG".to_string(), "sig".to_string());
  headers.insert(
    "PAYPAL-TRANSMISSION-TIME".to_string(),
    "2024-01-01T12:00:00Z".to_string(),
  );
  let request = NotifyRequest::new(headers, body);

  let typed = client.verify_webhook_notify(&request).await.unwrap();
  assert_eq!(typed.id, "WH-EVT-TYPED");
  assert_eq!(typed.event_type, "PAYMENT.CAPTURE.COMPLETED");
  assert_eq!(typed.resource_type, "capture");
  assert_eq!(typed.summary, "Payment completed");
  assert_eq!(typed.resource["id"], "CAPTURE-TYPED");
  assert_eq!(typed.resource["amount"]["value"], "12.34");

  // Failed verification is rejected before returning a typed event.
  let (state, _captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (200, r#"{"verification_status":"FAILURE"}"#),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;
  let event = serde_json::json!({"id":"E2","event_type":"PAYMENT.CAPTURE.COMPLETED","resource":{}});
  let request = NotifyRequest::new(
    std::collections::HashMap::default(),
    serde_json::to_vec(&event).unwrap(),
  );
  assert!(matches!(
    client.verify_webhook_notify(&request).await,
    Err(rspay_core::Error::Signature(_))
  ));
}

#[tokio::test]
async fn failed_webhook_verification_is_rejected() {
  let (state, _captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (200, r#"{"verification_status":"FAILURE"}"#),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;
  let event = serde_json::json!({"id":"E1","event_type":"PAYMENT.CAPTURE.COMPLETED","resource":{}});
  let request = NotifyRequest::new(
    std::collections::HashMap::default(),
    serde_json::to_vec(&event).unwrap(),
  );
  let err = client.verify_notify_async(&request).await.unwrap_err();
  assert!(matches!(err, rspay_core::Error::Signature(_)), "got {err:?}");
}

#[tokio::test]
async fn payout_and_webhook_management_endpoints() {
  let payout = r#"{"batch_header":{"payout_batch_id":"BATCH-1","batch_status":"PENDING","sender_batch_id":"SB-1"},"links":[{"href":"https://api.paypal.com/v1/payments/payouts/BATCH-1","rel":"self"}]}"#;
  let webhook = r#"{"id":"WH-123","url":"https://merchant.example.com/webhook","event_types":[{"name":"PAYMENT.CAPTURE.COMPLETED","status":"ENABLED"}]}"#;
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (201, payout),
    (
      200,
      r#"{"webhooks":[{"id":"WH-123","url":"https://merchant.example.com/webhook"}]}"#,
    ),
    (201, webhook),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let body = rspay_paypal::build_batch_payout_body(
    "SB-1",
    &[rspay_paypal::PayoutItem {
      recipient_type: "EMAIL".into(),
      receiver: "receiver@example.com".into(),
      amount: Some(rspay_paypal::Money {
        currency_code: "USD".into(),
        value: "1.00".into(),
      }),
      note: "payout".into(),
      sender_item_id: "ITEM-1".into(),
    }],
  );
  let created = client.create_batch_payout(body).await.unwrap();
  assert_eq!(created.batch_header.as_ref().unwrap().payout_batch_id, "BATCH-1");

  let list = client.list_webhooks().await.unwrap();
  assert_eq!(list.len(), 1);
  assert_eq!(list[0].url, "https://merchant.example.com/webhook");

  let created_webhook = client
    .create_webhook(
      "https://merchant.example.com/webhook",
      &["PAYMENT.CAPTURE.COMPLETED"],
    )
    .await
    .unwrap();
  assert_eq!(created_webhook.id, "WH-123");

  client.delete_webhook("WH-123").await.unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v1/payments/payouts");
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["sender_batch_header"]["sender_batch_id"], "SB-1");
  assert_eq!(sent["items"][0]["receiver"], "receiver@example.com");
  assert_eq!(captured[2].path, "/v1/notifications/webhooks");
  assert_eq!(captured[3].method, "POST");
  assert_eq!(captured[4].method, "DELETE");
}

#[tokio::test]
async fn api_error_is_mapped_to_channel_error() {
  let (state, _captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (
      422,
      r#"{"name":"UNPROCESSABLE_ENTITY","message":"The requested action could not be performed","debug_id":"dbg","details":[{"issue":"ORDER_ALREADY_CAPTURED","description":"Order already captured"}]}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;
  let err = client.order_capture("ORDER_X", None).await.unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "UNPROCESSABLE_ENTITY");
  assert!(channel.message.contains("ORDER_ALREADY_CAPTURED"));
}

#[tokio::test]
async fn catalog_product_crud_flow() {
  let product = r#"{"id":"PROD-1","name":"Video Gen Service","description":"Video generate service","type":"DIGITAL","category":"PICTURE_VIDEO_PRODUCTION","create_time":"2024-01-01T12:00:00Z"}"#;
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (201, product),
    (
      200,
      r#"{"total_items":1,"total_pages":1,"products":[{"id":"PROD-1","name":"Video Gen Service","type":"DIGITAL"}]}"#,
    ),
    (200, product),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let created = client
    .create_product(serde_json::json!({
      "name": "Video Gen Service",
      "description": "Video generate service",
      "type": "DIGITAL",
      "category": "PICTURE_VIDEO_PRODUCTION"
    }))
    .await
    .unwrap();
  assert_eq!(created.id, "PROD-1");
  assert_eq!(created.product_type, "DIGITAL");

  let list = client
    .list_products(&[("page", "1"), ("page_size", "10")])
    .await
    .unwrap();
  assert_eq!(list.total_items, 1);
  assert_eq!(list.products.len(), 1);

  let detail = client.product_detail("PROD-1", &[]).await.unwrap();
  assert_eq!(detail.name, "Video Gen Service");

  client
    .update_product(
      "PROD-1",
      &[Patch::replace("/description", serde_json::json!("updated"))],
    )
    .await
    .unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].method, "POST");
  assert_eq!(captured[1].path, "/v1/catalogs/products");
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["type"], "DIGITAL");
  assert_eq!(captured[2].path, "/v1/catalogs/products?page=1&page_size=10");
  assert_eq!(captured[3].path, "/v1/catalogs/products/PROD-1");
  assert_eq!(captured[4].method, "PATCH");
  assert_eq!(captured[4].path, "/v1/catalogs/products/PROD-1");
  let patches: serde_json::Value = serde_json::from_str(&captured[4].body).unwrap();
  assert_eq!(patches[0]["op"], "replace");
  assert_eq!(patches[0]["path"], "/description");
}

#[tokio::test]
async fn billing_plan_lifecycle() {
  let plan_detail = r#"{"id":"P-1","product_id":"PROD-1","name":"Monthly","description":"Monthly plan","status":"CREATED","billing_cycles":[{"frequency":{"interval_unit":"MONTH","interval_count":1},"tenure_type":"REGULAR","sequence":1,"total_cycles":0,"pricing_scheme":{"fixed_price":{"currency_code":"USD","value":"10.00"},"version":1}}],"payment_preferences":{"auto_bill_outstanding":true,"setup_fee_failure_action":"CONTINUE","payment_failure_threshold":3},"create_time":"2024-01-01T12:00:00Z"}"#;
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (201, plan_detail),
    (200, plan_detail),
    (
      200,
      r#"{"plans":[{"id":"P-1","name":"Monthly","status":"CREATED"}],"total_items":1,"total_pages":1}"#,
    ),
    (204, ""),
    (204, ""),
    (204, ""),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let created = client
    .create_billing_plan(serde_json::json!({
      "product_id": "PROD-1",
      "name": "Monthly",
      "billing_cycles": [{
        "frequency": { "interval_unit": "MONTH", "interval_count": 1 },
        "tenure_type": "REGULAR",
        "sequence": 1,
        "total_cycles": 0,
        "pricing_scheme": { "fixed_price": { "currency_code": "USD", "value": "10.00" } }
      }],
      "payment_preferences": {
        "auto_bill_outstanding": true,
        "setup_fee_failure_action": "CONTINUE",
        "payment_failure_threshold": 3
      }
    }))
    .await
    .unwrap();
  assert_eq!(created.id, "P-1");
  assert_eq!(created.billing_cycles.len(), 1);
  assert_eq!(
    created.billing_cycles[0]
      .pricing_scheme
      .as_ref()
      .unwrap()
      .fixed_price
      .as_ref()
      .unwrap()
      .value,
    "10.00"
  );

  let detail = client.billing_plan_detail("P-1").await.unwrap();
  assert_eq!(detail.status, "CREATED");

  let list = client
    .list_billing_plans(&[("product_id", "PROD-1"), ("page_size", "5")])
    .await
    .unwrap();
  assert_eq!(list.plans.len(), 1);

  client
    .update_billing_plan("P-1", &[Patch::replace("/name", serde_json::json!("Monthly v2"))])
    .await
    .unwrap();
  client.activate_billing_plan("P-1").await.unwrap();
  client.deactivate_billing_plan("P-1").await.unwrap();
  client
    .update_billing_plan_pricing(
      "P-1",
      serde_json::json!({
        "pricing_schemes": [{ "billing_cycle_sequence": 1, "pricing_scheme": { "fixed_price": { "currency_code": "USD", "value": "12.00" } } }]
      }),
    )
    .await
    .unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v1/billing/plans");
  assert_eq!(captured[2].path, "/v1/billing/plans/P-1");
  assert_eq!(
    captured[3].path,
    "/v1/billing/plans?product_id=PROD-1&page_size=5"
  );
  assert_eq!(captured[4].method, "PATCH");
  assert_eq!(captured[5].method, "POST");
  assert_eq!(captured[5].path, "/v1/billing/plans/P-1/activate");
  assert_eq!(captured[6].path, "/v1/billing/plans/P-1/deactivate");
  assert_eq!(captured[7].path, "/v1/billing/plans/P-1/update-pricing-schemes");
  let pricing: serde_json::Value = serde_json::from_str(&captured[7].body).unwrap();
  assert_eq!(pricing["pricing_schemes"][0]["billing_cycle_sequence"], 1);
}

#[tokio::test]
async fn subscription_lifecycle() {
  let sub_detail = r#"{"id":"I-1","status":"APPROVAL_PENDING","plan_id":"P-1","quantity":"1","subscriber":{"email_address":"buyer@example.com","name":{"given_name":"John","surname":"Doe"}},"billing_info":{"next_billing_time":"2024-02-01T12:00:00Z","failed_payments_count":0,"cycle_executions":[{"tenure_type":"REGULAR","sequence":1,"cycles_completed":0,"cycles_remaining":0,"total_cycles":0}]},"create_time":"2024-01-01T12:00:00Z","links":[{"href":"https://www.paypal.com/webapps/billing/subscriptions?ba_token=BA-1","rel":"approve","method":"GET"}]}"#;
  let revised = r#"{"plan_id":"P-2","quantity":"2","plan_overridden":true,"shipping_amount":{"currency_code":"USD","value":"0.00"},"links":[{"href":"https://api.paypal.com/v1/billing/subscriptions/I-1","rel":"self","method":"GET"}]}"#;
  let transactions = r#"{"transactions":[{"id":"TX-1","status":"COMPLETED","payer_email":"buyer@example.com","payer_name":{"given_name":"John","surname":"Doe"},"amount_with_breakdown":{"gross_amount":{"currency_code":"USD","value":"10.00"},"fee_amount":{"currency_code":"USD","value":"0.59"},"net_amount":{"currency_code":"USD","value":"9.41"}},"time":"2024-02-01T12:00:00Z"}],"links":[{"href":"https://api.paypal.com/v1/billing/subscriptions/I-1/transactions","rel":"self","method":"GET"}]}"#;
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (201, sub_detail),
    (200, sub_detail),
    (200, revised),
    (200, transactions),
    (204, ""),
    (204, ""),
    (204, ""),
    (202, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let created = client
    .create_subscription(serde_json::json!({
      "plan_id": "P-1",
      "subscriber": { "email_address": "buyer@example.com" },
      "application_context": { "return_url": "https://merchant.example.com/return" }
    }))
    .await
    .unwrap();
  assert_eq!(created.id, "I-1");
  assert_eq!(created.status, "APPROVAL_PENDING");
  assert_eq!(
    created
      .subscriber
      .as_ref()
      .unwrap()
      .name
      .as_ref()
      .unwrap()
      .given_name,
    "John"
  );
  assert_eq!(
    created
      .billing_info
      .as_ref()
      .unwrap()
      .cycle_executions
      .first()
      .unwrap()
      .tenure_type,
    "REGULAR"
  );

  let detail = client
    .subscription_detail("I-1", &[("fields", "plan.last_payment")])
    .await
    .unwrap();
  assert_eq!(detail.plan_id, "P-1");

  let revised = client
    .revise_subscription("I-1", serde_json::json!({ "plan_id": "P-2", "quantity": "2" }))
    .await
    .unwrap();
  assert_eq!(revised.plan_id, "P-2");
  assert!(revised.plan_overridden);

  let transactions = client
    .subscription_transactions("I-1", "2024-01-01T00:00:00Z", "2024-03-01T00:00:00Z")
    .await
    .unwrap();
  assert_eq!(transactions.transactions.len(), 1);
  assert_eq!(
    transactions.transactions[0]
      .amount_with_breakdown
      .as_ref()
      .unwrap()
      .gross_amount
      .as_ref()
      .unwrap()
      .value,
    "10.00"
  );

  client
    .update_subscription(
      "I-1",
      &[Patch::replace("/plan/description", serde_json::json!("updated"))],
    )
    .await
    .unwrap();
  client.suspend_subscription("I-1", "maintenance").await.unwrap();
  client.activate_subscription("I-1", "resume").await.unwrap();
  client
    .capture_subscription(
      "I-1",
      serde_json::json!({
        "note": "capture",
        "capture_type": "OUTSTANDING_BALANCE",
        "amount": { "currency_code": "USD", "value": "10.00" }
      }),
    )
    .await
    .unwrap();
  client
    .cancel_subscription("I-1", "customer request")
    .await
    .unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v1/billing/subscriptions");
  assert_eq!(
    captured[2].path,
    "/v1/billing/subscriptions/I-1?fields=plan.last_payment"
  );
  assert_eq!(captured[3].path, "/v1/billing/subscriptions/I-1/revise");
  assert_eq!(
    captured[4].path,
    "/v1/billing/subscriptions/I-1/transactions?start_time=2024-01-01T00%3A00%3A00Z&end_time=2024-03-01T00%3A00%3A00Z"
  );
  assert_eq!(captured[5].method, "PATCH");
  assert_eq!(captured[6].path, "/v1/billing/subscriptions/I-1/suspend");
  let suspend_body: serde_json::Value = serde_json::from_str(&captured[6].body).unwrap();
  assert_eq!(suspend_body["reason"], "maintenance");
  assert_eq!(captured[7].path, "/v1/billing/subscriptions/I-1/activate");
  assert_eq!(captured[8].path, "/v1/billing/subscriptions/I-1/capture");
  assert_eq!(captured[9].path, "/v1/billing/subscriptions/I-1/cancel");
}

#[tokio::test]
async fn vault_setup_and_payment_tokens() {
  let setup_token = r#"{"id":"5CS813092M1570432","status":"CREATED","payment_source":{"paypal":{"usage_type":"MERCHANT"}},"links":[{"href":"https://www.paypal.com/setup?token=5CS813092M1570432","rel":"approve","method":"GET"}]}"#;
  let payment_token = r#"{"id":"8KK34211J4091933X","payment_source":{"card":{"name":"John Doe","last_digits":"1234","brand":"VISA","type":"CREDIT"}},"customer":{"id":"1234567890","email":"buyer@example.com"}}"#;
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (201, setup_token),
    (200, setup_token),
    (201, payment_token),
    (
      200,
      r#"{"total_items":1,"total_pages":1,"payment_tokens":[{"id":"8KK34211J4091933X"}],"customer":{"id":"1234567890"}}"#,
    ),
    (200, payment_token),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let setup = client
    .create_setup_token(serde_json::json!({
      "payment_source": { "paypal": { "usage_type": "MERCHANT", "experience_context": { "return_url": "https://example.com/return" } } }
    }))
    .await
    .unwrap();
  assert_eq!(setup.id, "5CS813092M1570432");
  assert_eq!(setup.status, "CREATED");

  let setup_detail = client.setup_token_detail("5CS813092M1570432").await.unwrap();
  assert_eq!(setup_detail.id, "5CS813092M1570432");

  let token = client
    .create_payment_token(serde_json::json!({
      "payment_source": { "token": { "id": "5CS813092M1570432", "type": "SETUP_TOKEN" } }
    }))
    .await
    .unwrap();
  assert_eq!(token.id, "8KK34211J4091933X");

  let list = client.list_payment_tokens("1234567890", true).await.unwrap();
  assert_eq!(list.total_items, 1);
  assert_eq!(list.payment_tokens[0].id, "8KK34211J4091933X");
  assert_eq!(list.customer.as_ref().unwrap().id, "1234567890");

  let detail = client.payment_token_detail("8KK34211J4091933X").await.unwrap();
  assert_eq!(detail.customer.as_ref().unwrap().email, "buyer@example.com");

  client.delete_payment_token("8KK34211J4091933X").await.unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v3/vault/setup-tokens");
  assert_eq!(captured[2].path, "/v3/vault/setup-tokens/5CS813092M1570432");
  assert_eq!(captured[3].path, "/v3/vault/payment-tokens");
  let sent: serde_json::Value = serde_json::from_str(&captured[3].body).unwrap();
  assert_eq!(sent["payment_source"]["token"]["type"], "SETUP_TOKEN");
  assert_eq!(
    captured[4].path,
    "/v3/vault/payment-tokens?customer_id=1234567890&total_required=true"
  );
  assert_eq!(captured[5].path, "/v3/vault/payment-tokens/8KK34211J4091933X");
  assert_eq!(captured[6].method, "DELETE");
  assert_eq!(captured[6].path, "/v3/vault/payment-tokens/8KK34211J4091933X");
}

#[tokio::test]
async fn order_tracking_and_tracker_update() {
  let order = r#"{"id":"ORDER-T1","status":"COMPLETED","intent":"CAPTURE","purchase_units":[{"reference_id":"REF-T1"}],"links":[{"href":"https://api.paypal.com/v2/checkout/orders/ORDER-T1","rel":"self","method":"GET"}]}"#;
  let (state, captured, _responses) = setup(vec![(200, TOKEN_RESPONSE), (200, order), (204, "")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let request = TrackingRequest {
    tracking_number: "UJ639398620YP".into(),
    carrier: "YANWEN".into(),
    capture_id: "CAPTURE-1".into(),
    carrier_name_other: None,
    notify_payer: true,
    items: vec![ShipItem {
      name: "T-Shirt".into(),
      quantity: "1".into(),
      sku: "sku02".into(),
      url: "https://www.example.com/example.jpg".into(),
      image_url: "https://www.example.com/example".into(),
      upc: None,
    }],
  };
  let tracked = client.add_tracking_number("ORDER-T1", &request).await.unwrap();
  assert_eq!(tracked.id, "ORDER-T1");

  client
    .update_tracker(
      "ORDER-T1",
      "TRACKER-1",
      &[Patch::replace("/status", serde_json::json!("CANCELLED"))],
    )
    .await
    .unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].method, "POST");
  assert_eq!(captured[1].path, "/v2/checkout/orders/ORDER-T1/track");
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["tracking_number"], "UJ639398620YP");
  assert_eq!(sent["carrier"], "YANWEN");
  assert_eq!(sent["capture_id"], "CAPTURE-1");
  assert_eq!(sent["notify_payer"], true);
  assert_eq!(sent["items"][0]["quantity"], "1");
  assert!(sent.get("carrier_name_other").is_none());
  assert_eq!(captured[2].method, "PATCH");
  assert_eq!(
    captured[2].path,
    "/v2/checkout/orders/ORDER-T1/trackers/TRACKER-1"
  );
  let patches: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(patches[0]["path"], "/status");
  assert_eq!(patches[0]["value"], "CANCELLED");
}

#[tokio::test]
async fn invoicing_invoice_and_payment_flow() {
  let invoice = r#"{"id":"INV2-1","status":"DRAFT","detail":{"invoice_number":"INV-202503141441412","invoice_date":"2025-03-17","currency_code":"USD","note":"note","metadata":{"create_time":"2025-03-17T10:00:00Z"}},"amount":{"currency_code":"USD","value":"10.00"},"due_amount":{"currency_code":"USD","value":"10.00"},"items":[{"name":"product vip member 1","quantity":"1","unit_amount":{"currency_code":"USD","value":"10.00"}}],"links":[{"href":"https://www.paypal.com/invoice/p/#INV2-1","rel":"self","method":"GET"}]}"#;
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (200, r#"{"invoice_number":"INV-202503141441412"}"#),
    (200, invoice),
    (200, invoice),
    (
      200,
      r#"{"total_items":1,"total_pages":1,"items":[{"id":"INV2-1","status":"DRAFT"}]}"#,
    ),
    (200, invoice),
    (204, ""),
    (200, r#"{"payment_id":"PAYMENT-1"}"#),
    (204, ""),
    (200, r#"{"refund_id":"REFUND-1"}"#),
    (204, ""),
    (204, ""),
    (
      200,
      r#"{"links":[{"href":"https://www.paypal.com/invoice/p/#INV2-1","rel":"self","method":"GET"}]}"#,
    ),
    (
      200,
      r#"{"total_items":1,"total_pages":1,"items":[{"id":"INV2-1","status":"SENT"}]}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let number = client.generate_invoice_number(false).await.unwrap();
  assert_eq!(number.invoice_number, "INV-202503141441412");

  let body = serde_json::json!({
    "detail": {
      "invoice_number": "INV-202503141441412",
      "invoice_date": "2025-03-17",
      "currency_code": "USD",
      "note": "note"
    },
    "items": [{ "name": "product vip member 1", "quantity": "1", "unit_amount": { "currency_code": "USD", "value": "10.00" } }]
  });
  let created = client.create_invoice(body.clone()).await.unwrap();
  assert_eq!(created.id, "INV2-1");
  assert_eq!(
    created.detail.as_ref().unwrap().invoice_number,
    "INV-202503141441412"
  );
  assert_eq!(
    created
      .detail
      .as_ref()
      .unwrap()
      .metadata
      .as_ref()
      .unwrap()
      .create_time,
    "2025-03-17T10:00:00Z"
  );

  let detail = client.invoice_detail("INV2-1").await.unwrap();
  assert_eq!(detail.status, "DRAFT");

  let list = client
    .list_invoices(&[("page", "1"), ("page_size", "10")])
    .await
    .unwrap();
  assert_eq!(list.total_items, 1);

  let updated = client
    .update_invoice("INV2-1", body.clone(), true, false)
    .await
    .unwrap();
  assert_eq!(updated.id, "INV2-1");

  client.delete_invoice("INV2-2").await.unwrap();

  let payment = client
    .record_invoice_payment(
      "INV2-1",
      serde_json::json!({ "method": "CASH", "date": "2025-03-18", "amount": { "currency_code": "USD", "value": "10.00" } }),
    )
    .await
    .unwrap();
  assert_eq!(payment.payment_id, "PAYMENT-1");
  client
    .delete_invoice_payment("INV2-1", "PAYMENT-1")
    .await
    .unwrap();

  let refund = client
    .record_invoice_refund(
      "INV2-1",
      serde_json::json!({ "method": "CASH", "date": "2025-03-19", "amount": { "currency_code": "USD", "value": "2.00" } }),
    )
    .await
    .unwrap();
  assert_eq!(refund.refund_id, "REFUND-1");
  client.delete_invoice_refund("INV2-1", "REFUND-1").await.unwrap();

  client
    .remind_invoice("INV2-1", serde_json::json!({ "note": "please pay" }))
    .await
    .unwrap();

  let sent = client
    .send_invoice("INV2-1", serde_json::json!({ "send_to_invoicer": false }))
    .await
    .unwrap();
  assert_eq!(sent.links.len(), 1);

  let found = client
    .search_invoices(&[("page", "1")], serde_json::json!({ "status": ["SENT"] }))
    .await
    .unwrap();
  assert_eq!(found.items[0].status, "SENT");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v2/invoicing/generate-next-invoice-number");
  let sent_number: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent_number["fetch_id"], false);
  assert_eq!(captured[2].method, "POST");
  assert_eq!(captured[2].path, "/v2/invoicing/invoices");
  assert_eq!(captured[3].path, "/v2/invoicing/invoices/INV2-1");
  assert_eq!(captured[4].path, "/v2/invoicing/invoices?page=1&page_size=10");
  assert_eq!(captured[5].method, "PUT");
  assert_eq!(
    captured[5].path,
    "/v2/invoicing/invoices/INV2-1?send_to_invoicer=true"
  );
  assert_eq!(captured[6].method, "DELETE");
  assert_eq!(captured[6].path, "/v2/invoicing/invoices/INV2-2");
  assert_eq!(captured[7].path, "/v2/invoicing/invoices/INV2-1/payments");
  assert_eq!(captured[8].method, "DELETE");
  assert_eq!(
    captured[8].path,
    "/v2/invoicing/invoices/INV2-1/payments/PAYMENT-1"
  );
  assert_eq!(captured[9].path, "/v2/invoicing/invoices/INV2-1/refunds");
  assert_eq!(captured[10].method, "DELETE");
  assert_eq!(
    captured[10].path,
    "/v2/invoicing/invoices/INV2-1/refunds/REFUND-1"
  );
  assert_eq!(captured[11].path, "/v2/invoicing/invoices/INV2-1/remind");
  assert_eq!(captured[12].path, "/v2/invoicing/invoices/INV2-1/send");
  assert_eq!(captured[13].method, "POST");
  assert_eq!(captured[13].path, "/v2/invoicing/search-invoices?page=1");
  let search_body: serde_json::Value = serde_json::from_str(&captured[13].body).unwrap();
  assert_eq!(search_body["status"][0], "SENT");
}

#[tokio::test]
async fn invoicing_qr_code_parses_multipart_image() {
  let multipart = "--BOUND\r\nContent-Disposition: form-data; name=\"image\"; filename=\"qr.png\"\r\nContent-Type: image/png\r\n\r\nPNGDATA\r\n--BOUND--\r\n";
  let (state, captured, _responses) = setup_with_content_type(
    vec![(200, TOKEN_RESPONSE), (200, multipart)],
    "multipart/form-data; boundary=BOUND",
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let qr = client
    .generate_invoice_qr_code("INV2-1", serde_json::json!({ "width": 300, "height": 300 }))
    .await
    .unwrap();
  assert_eq!(qr.image, b"PNGDATA");
  assert_eq!(qr.base64, base64_encode(b"PNGDATA"));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v2/invoicing/invoices/INV2-1/generate-qr-code");
}

#[tokio::test]
async fn invoicing_templates_crud() {
  let template = r#"{"id":"TEMP-1","name":"Default","default_template":true,"unit_of_measure":"QUANTITY","settings":{"template_item_settings":[{"field_name":"items.date","display_preference":{"hidden":false}}]},"template_info":{"items":[{"name":"Item","quantity":"1","unit_amount":{"currency_code":"USD","value":"1.00"}}]}}"#;
  let template_list = format!(r#"{{"emails":"invoicer@example.com","templates":[{template}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (200, template_list.as_str()),
    (201, template),
    (200, template),
    (200, template),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let list = client.list_invoice_templates(&[("fields", "all")]).await.unwrap();
  assert_eq!(list.templates.len(), 1);
  assert_eq!(list.templates[0].id, "TEMP-1");

  let created = client
    .create_invoice_template(serde_json::json!({ "name": "Default" }))
    .await
    .unwrap();
  assert!(created.default_template);
  assert_eq!(created.unit_of_measure, "QUANTITY");
  assert_eq!(
    created.settings.as_ref().unwrap().template_item_settings[0].field_name,
    "items.date"
  );
  assert_eq!(
    created
      .template_info
      .as_ref()
      .unwrap()
      .items
      .first()
      .unwrap()
      .name,
    "Item"
  );

  let detail = client.invoice_template_detail("TEMP-1").await.unwrap();
  assert_eq!(detail.name, "Default");

  let updated = client
    .update_invoice_template("TEMP-1", serde_json::json!({ "name": "Default v2" }))
    .await
    .unwrap();
  assert_eq!(updated.id, "TEMP-1");

  client.delete_invoice_template("TEMP-1").await.unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v2/invoicing/templates?fields=all");
  assert_eq!(captured[2].method, "POST");
  assert_eq!(captured[2].path, "/v2/invoicing/templates");
  assert_eq!(captured[3].path, "/v2/invoicing/templates/TEMP-1");
  assert_eq!(captured[4].method, "PUT");
  assert_eq!(captured[4].path, "/v2/invoicing/templates/TEMP-1");
  assert_eq!(captured[5].method, "DELETE");
  assert_eq!(captured[5].path, "/v2/invoicing/templates/TEMP-1");
}

#[tokio::test]
async fn new_apis_validate_required_ids() {
  let (state, _captured, _responses) = setup(vec![(200, TOKEN_RESPONSE)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  assert!(client.product_detail("", &[]).await.is_err());
  assert!(client.billing_plan_detail("").await.is_err());
  assert!(client.subscription_detail("", &[]).await.is_err());
  assert!(
    client
      .subscription_transactions("I-1", "", "2024-01-01T00:00:00Z")
      .await
      .is_err()
  );
  assert!(client.payment_token_detail("").await.is_err());
  assert!(client.invoice_detail("").await.is_err());
  assert!(client.invoice_template_detail("").await.is_err());
  assert!(
    client
      .add_tracking_number(
        "ORDER-1",
        &TrackingRequest {
          tracking_number: String::new(),
          carrier: "USPS".into(),
          capture_id: "CAP-1".into(),
          carrier_name_other: None,
          notify_payer: false,
          items: Vec::new(),
        },
      )
      .await
      .is_err()
  );
}

fn base64_encode(data: &[u8]) -> String {
  use base64::Engine;
  base64::engine::general_purpose::STANDARD.encode(data)
}
