//! End-to-end tests for Stripe Billing (subscriptions and invoices) against a
//! local mock Stripe REST API.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::{Amount, Error, NotifyRequest, PaymentChannel, TradeState};
use rspay_stripe::{StripeClient, StripeConfig, invoice_amount, sign_payload};

const SECRET_KEY: &str = "sk_test_51H8testsecretkey";
const WEBHOOK_SECRET: &str = "whsec_test_secret";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;
type Responses = Arc<Mutex<Vec<(u16, String)>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  idempotency_key: Option<String>,
  body: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  responses: Responses,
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
    idempotency_key: headers
      .get("idempotency-key")
      .and_then(|value| value.to_str().ok())
      .map(str::to_string),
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
    .header_str("content-type", "application/json")
    .body(desirable::Body::from(body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_api);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn setup(responses: Vec<(u16, &str)>) -> (MockState, Captured, Responses) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let responses: Responses = Arc::new(Mutex::new(
    responses
      .into_iter()
      .map(|(status, body)| (status, body.to_string()))
      .collect(),
  ));
  let state = MockState {
    captured: captured.clone(),
    responses: responses.clone(),
  };
  (state, captured, responses)
}

fn client_for(base_url: &str) -> StripeClient {
  let config = StripeConfig::new(SECRET_KEY)
    .unwrap()
    .base_url(base_url)
    .webhook_secret(WEBHOOK_SECRET);
  StripeClient::new(config).unwrap()
}

fn form_fields(body: &str) -> HashMap<String, String> {
  form_urlencoded::parse(body.as_bytes())
    .map(|(key, value)| (key.into_owned(), value.into_owned()))
    .collect()
}

const SUBSCRIPTION_RESPONSE: &str = r#"{
  "id": "sub_123",
  "object": "subscription",
  "customer": "cus_123",
  "status": "active",
  "currency": "usd",
  "collection_method": "charge_automatically",
  "cancel_at_period_end": false,
  "current_period_start": 1735689600,
  "current_period_end": 1738368000,
  "start_date": 1735689600,
  "latest_invoice": "in_123",
  "default_payment_method": "pm_123",
  "description": "Pro plan",
  "metadata": {"out_trade_no": "ORDER_SUB"},
  "items": {
    "object": "list",
    "has_more": false,
    "url": "/v1/subscription_items?subscription=sub_123",
    "data": [{
      "id": "si_123",
      "object": "subscription_item",
      "subscription": "sub_123",
      "price": {
        "id": "price_123",
        "object": "price",
        "currency": "usd",
        "unit_amount": 2000,
        "product": "prod_123",
        "active": true,
        "type": "recurring",
        "recurring": {"interval": "month", "interval_count": 1}
      },
      "quantity": 1,
      "current_period_start": 1735689600,
      "current_period_end": 1738368000,
      "created": 1735689600,
      "metadata": {}
    }]
  },
  "created": 1735689600,
  "livemode": false
}"#;

const INVOICE_RESPONSE: &str = r#"{
  "id": "in_123",
  "object": "invoice",
  "customer": "cus_123",
  "customer_email": "buyer@example.com",
  "customer_name": "Buyer",
  "subscription": "sub_123",
  "status": "open",
  "currency": "usd",
  "amount_due": 2000,
  "amount_paid": 0,
  "amount_remaining": 2000,
  "subtotal": 2000,
  "total": 2000,
  "number": "INV-0001",
  "collection_method": "send_invoice",
  "billing_reason": "subscription_cycle",
  "hosted_invoice_url": "https://invoice.stripe.com/i/acct_test/in_123",
  "invoice_pdf": "https://pay.stripe.com/invoice/acct_test/in_123/pdf",
  "description": "Pro plan - January",
  "period_start": 1735689600,
  "period_end": 1738368000,
  "due_date": 1736294400,
  "attempted": false,
  "attempt_count": 0,
  "metadata": {"out_trade_no": "ORDER_INV"},
  "created": 1735689600,
  "livemode": false
}"#;

#[tokio::test]
async fn subscription_create_retrieve_update() {
  let (state, captured, _responses) = setup(vec![
    (200, SUBSCRIPTION_RESPONSE),
    (200, SUBSCRIPTION_RESPONSE),
    (200, SUBSCRIPTION_RESPONSE),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_subscription(
      &serde_json::json!({
        "customer": "cus_123",
        "items": [{"price": "price_123", "quantity": 1}],
        "metadata": {"out_trade_no": "ORDER_SUB"},
        "payment_behavior": "default_incomplete"
      }),
      Some("sub-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "sub_123");
  assert_eq!(created.status, "active");
  assert_eq!(created.customer.as_deref(), Some("cus_123"));
  assert_eq!(created.currency, "usd");
  assert_eq!(created.latest_invoice.as_deref(), Some("in_123"));
  assert_eq!(
    created.metadata.get("out_trade_no").map(String::as_str),
    Some("ORDER_SUB")
  );
  assert_eq!(created.items.data.len(), 1);
  let item = &created.items.data[0];
  assert_eq!(item.id, "si_123");
  assert_eq!(item.quantity, Some(1));
  assert_eq!(item.current_period_start, Some(1_735_689_600));
  assert_eq!(item.current_period_end, Some(1_738_368_000));
  assert_eq!(item.price.as_ref().unwrap().unit_amount, Some(2000));
  assert_eq!(item.price.as_ref().unwrap().price_type, "recurring");

  let retrieved = client.retrieve_subscription("sub_123").await.unwrap();
  assert_eq!(retrieved.id, "sub_123");

  let updated = client
    .update_subscription(
      "sub_123",
      &serde_json::json!({
        "items": [{"id": "si_123", "price": "price_456"}],
        "metadata": {"out_trade_no": "ORDER_SUB", "plan": "pro"}
      }),
    )
    .await
    .unwrap();
  assert_eq!(updated.id, "sub_123");

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 3);
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v1/subscriptions");
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("sub-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("customer").map(String::as_str), Some("cus_123"));
  assert_eq!(
    fields.get("items[0][price]").map(String::as_str),
    Some("price_123")
  );
  assert_eq!(fields.get("items[0][quantity]").map(String::as_str), Some("1"));
  assert_eq!(
    fields.get("metadata[out_trade_no]").map(String::as_str),
    Some("ORDER_SUB")
  );
  assert_eq!(
    fields.get("payment_behavior").map(String::as_str),
    Some("default_incomplete")
  );
  assert_eq!(captured[1].method, "GET");
  assert_eq!(captured[1].path, "/v1/subscriptions/sub_123");
  assert_eq!(captured[2].method, "POST");
  assert_eq!(captured[2].path, "/v1/subscriptions/sub_123");
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("items[0][id]").map(String::as_str), Some("si_123"));
  assert_eq!(
    fields.get("items[0][price]").map(String::as_str),
    Some("price_456")
  );
  assert_eq!(fields.get("metadata[plan]").map(String::as_str), Some("pro"));
}

#[tokio::test]
async fn subscription_cancel_pause_resume_and_discount() {
  let (state, captured, _responses) = setup(vec![
    (200, SUBSCRIPTION_RESPONSE),
    (200, SUBSCRIPTION_RESPONSE),
    (200, SUBSCRIPTION_RESPONSE),
    (200, SUBSCRIPTION_RESPONSE),
    (200, SUBSCRIPTION_RESPONSE),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  client
    .cancel_subscription(
      "sub_123",
      &serde_json::json!({"invoice_now": true, "prorate": true, "cancellation_details": {"comment": "too expensive"}}),
    )
    .await
    .unwrap();
  client.cancel_subscription_at_period_end("sub_123").await.unwrap();
  client
    .pause_subscription("sub_123", &serde_json::json!({"invoicing_behavior": "invoice"}))
    .await
    .unwrap();
  client
    .resume_subscription(
      "sub_123",
      &serde_json::json!({"billing_cycle_anchor": "unchanged"}),
    )
    .await
    .unwrap();
  client.delete_subscription_discount("sub_123").await.unwrap();

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      (
        "DELETE",
        "/v1/subscriptions/sub_123?cancellation_details%5Bcomment%5D=too+expensive&invoice_now=true&prorate=true"
      ),
      ("POST", "/v1/subscriptions/sub_123"),
      ("POST", "/v1/subscriptions/sub_123/pause"),
      ("POST", "/v1/subscriptions/sub_123/resume"),
      ("DELETE", "/v1/subscriptions/sub_123/discount"),
    ]
  );
  let fields = form_fields(&captured[1].body);
  assert_eq!(
    fields.get("cancel_at_period_end").map(String::as_str),
    Some("true")
  );
  let fields = form_fields(&captured[2].body);
  assert_eq!(
    fields.get("invoicing_behavior").map(String::as_str),
    Some("invoice")
  );
  let fields = form_fields(&captured[3].body);
  assert_eq!(
    fields.get("billing_cycle_anchor").map(String::as_str),
    Some("unchanged")
  );
}

#[tokio::test]
async fn subscription_list_search_and_items() {
  let list = format!(r#"{{"object":"list","has_more":false,"data":[{SUBSCRIPTION_RESPONSE}]}}"#);
  let item_list = r#"{
    "object": "list",
    "has_more": false,
    "url": "/v1/subscription_items?subscription=sub_123",
    "data": [{
      "id": "si_123",
      "object": "subscription_item",
      "subscription": "sub_123",
      "price": {"id": "price_123", "object": "price", "currency": "usd", "unit_amount": 2000, "active": true, "type": "recurring"},
      "quantity": 2,
      "created": 1735689600
    }]
  }"#;
  let (state, captured, _responses) = setup(vec![(200, &list), (200, &list), (200, item_list)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let subscriptions = client
    .list_subscriptions(Some("cus_123"), Some("active"), Some("price_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(subscriptions.data.len(), 1);
  assert_eq!(subscriptions.data[0].id, "sub_123");

  let searched = client
    .search_subscriptions("status:'active'", Some(5))
    .await
    .unwrap();
  assert_eq!(searched.data.len(), 1);

  let items = client.list_subscription_items("sub_123", Some(20)).await.unwrap();
  assert_eq!(items.data.len(), 1);
  assert_eq!(items.data[0].quantity, Some(2));
  assert_eq!(items.data[0].price.as_ref().unwrap().id, "price_123");

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      (
        "GET",
        "/v1/subscriptions?customer=cus_123&status=active&price=price_123&limit=10"
      ),
      (
        "GET",
        "/v1/subscriptions/search?query=status%3A%27active%27&limit=5"
      ),
      ("GET", "/v1/subscription_items?subscription=sub_123&limit=20"),
    ]
  );
}

#[tokio::test]
async fn invoice_create_retrieve_update_and_actions() {
  let finalized = INVOICE_RESPONSE;
  let paid = INVOICE_RESPONSE
    .replace(r#""status": "open""#, r#""status": "paid""#)
    .replace(r#""amount_paid": 0"#, r#""amount_paid": 2000"#)
    .replace(r#""amount_remaining": 2000"#, r#""amount_remaining": 0"#);
  let voided = INVOICE_RESPONSE.replace(r#""status": "open""#, r#""status": "void""#);
  let uncollectible = INVOICE_RESPONSE.replace(r#""status": "open""#, r#""status": "uncollectible""#);
  let deleted = r#"{"id":"in_123","object":"invoice","deleted":true}"#;
  let (state, captured, _responses) = setup(vec![
    (200, INVOICE_RESPONSE),
    (200, INVOICE_RESPONSE),
    (200, INVOICE_RESPONSE),
    (200, finalized),
    (200, &paid),
    (200, INVOICE_RESPONSE),
    (200, &voided),
    (200, &uncollectible),
    (200, deleted),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_invoice(
      &serde_json::json!({
        "customer": "cus_123",
        "collection_method": "send_invoice",
        "days_until_due": 7,
        "description": "Pro plan - January",
        "metadata": {"out_trade_no": "ORDER_INV"}
      }),
      Some("invoice-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "in_123");
  assert_eq!(created.status, "open");
  assert_eq!(created.amount_due, 2000);
  assert_eq!(
    created.hosted_invoice_url.as_deref(),
    Some("https://invoice.stripe.com/i/acct_test/in_123")
  );
  assert_eq!(invoice_amount(&created).unwrap(), 2000);

  let retrieved = client.retrieve_invoice("in_123").await.unwrap();
  assert_eq!(retrieved.id, "in_123");
  assert_eq!(retrieved.customer_email.as_deref(), Some("buyer@example.com"));
  assert_eq!(retrieved.subscription.as_deref(), Some("sub_123"));

  client
    .update_invoice(
      "in_123",
      &serde_json::json!({"description": "Updated", "auto_advance": true}),
    )
    .await
    .unwrap();
  let finalized = client
    .finalize_invoice("in_123", &serde_json::json!({"auto_advance": true}))
    .await
    .unwrap();
  assert_eq!(finalized.id, "in_123");
  let paid = client
    .pay_invoice("in_123", &serde_json::json!({"paid_out_of_band": true}))
    .await
    .unwrap();
  assert_eq!(paid.status, "paid");
  assert_eq!(paid.amount_paid, 2000);
  client
    .send_invoice("in_123", &serde_json::json!({}))
    .await
    .unwrap();
  assert_eq!(
    client
      .void_invoice("in_123", &serde_json::json!({}))
      .await
      .unwrap()
      .status,
    "void"
  );
  assert_eq!(
    client
      .mark_invoice_uncollectible("in_123", &serde_json::json!({}))
      .await
      .unwrap()
      .status,
    "uncollectible"
  );
  let deleted = client.delete_invoice("in_123").await.unwrap();
  assert_eq!(deleted.deleted, Some(true));

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/invoices"),
      ("GET", "/v1/invoices/in_123"),
      ("POST", "/v1/invoices/in_123"),
      ("POST", "/v1/invoices/in_123/finalize"),
      ("POST", "/v1/invoices/in_123/pay"),
      ("POST", "/v1/invoices/in_123/send"),
      ("POST", "/v1/invoices/in_123/void"),
      ("POST", "/v1/invoices/in_123/mark_uncollectible"),
      ("DELETE", "/v1/invoices/in_123"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("invoice-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("customer").map(String::as_str), Some("cus_123"));
  assert_eq!(
    fields.get("collection_method").map(String::as_str),
    Some("send_invoice")
  );
  assert_eq!(fields.get("days_until_due").map(String::as_str), Some("7"));
  assert_eq!(
    fields.get("metadata[out_trade_no]").map(String::as_str),
    Some("ORDER_INV")
  );
  let fields = form_fields(&captured[4].body);
  assert_eq!(fields.get("paid_out_of_band").map(String::as_str), Some("true"));
}

#[tokio::test]
async fn invoice_list_search_and_lines() {
  let list = format!(r#"{{"object":"list","has_more":false,"data":[{INVOICE_RESPONSE}]}}"#);
  let lines = r#"{
    "object": "list",
    "has_more": false,
    "url": "/v1/invoices/in_123/lines",
    "data": [{
      "id": "il_123",
      "object": "line_item",
      "amount": 2000,
      "subtotal": 2000,
      "currency": "usd",
      "description": "1 x Pro plan",
      "quantity": 1,
      "subscription": "sub_123",
      "invoice": "in_123",
      "period": {"start": 1735689600, "end": 1738368000},
      "metadata": {},
      "livemode": false
    }]
  }"#;
  let (state, captured, _responses) = setup(vec![(200, &list), (200, &list), (200, lines)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let invoices = client
    .list_invoices(Some("cus_123"), Some("sub_123"), Some("open"), Some(10))
    .await
    .unwrap();
  assert_eq!(invoices.data.len(), 1);
  assert_eq!(invoices.data[0].id, "in_123");

  let searched = client.search_invoices("status:'open'", Some(5)).await.unwrap();
  assert_eq!(searched.data.len(), 1);

  let lines = client.list_invoice_lines("in_123", Some(20)).await.unwrap();
  assert_eq!(lines.data.len(), 1);
  let line = &lines.data[0];
  assert_eq!(line.id, "il_123");
  assert_eq!(line.amount, 2000);
  assert_eq!(line.quantity, 1);
  assert_eq!(line.subscription.as_deref(), Some("sub_123"));
  let period = line.period.as_ref().unwrap();
  assert_eq!(period.start, 1_735_689_600);
  assert_eq!(period.end, 1_738_368_000);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      (
        "GET",
        "/v1/invoices?customer=cus_123&subscription=sub_123&status=open&limit=10"
      ),
      ("GET", "/v1/invoices/search?query=status%3A%27open%27&limit=5"),
      ("GET", "/v1/invoices/in_123/lines?limit=20"),
    ]
  );
}

#[tokio::test]
async fn billing_webhook_events_map_to_notify_events() {
  let (state, _captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let signed = |event: serde_json::Value| {
    let body = serde_json::to_vec(&event).unwrap();
    let header = sign_payload(chrono::Utc::now().timestamp(), &body, WEBHOOK_SECRET);
    let mut headers = HashMap::new();
    headers.insert("Stripe-Signature".to_string(), header);
    NotifyRequest::new(headers, body)
  };

  // invoice.paid -> Paid, amount from amount_paid, trade_no = invoice id.
  let paid_event = serde_json::json!({
    "id": "evt_invoice_paid",
    "object": "event",
    "created": 1_735_689_900,
    "type": "invoice.paid",
    "data": {
      "object": {
        "id": "in_123",
        "object": "invoice",
        "customer": "cus_123",
        "subscription": "sub_123",
        "status": "paid",
        "currency": "usd",
        "amount_due": 2000,
        "amount_paid": 2000,
        "amount_remaining": 0,
        "total": 2000,
        "metadata": {"out_trade_no": "ORDER_INV"}
      }
    }
  });
  let notify = client.verify_notify(&signed(paid_event)).unwrap();
  assert_eq!(notify.channel, "stripe");
  assert_eq!(notify.event_type, "invoice.paid");
  assert_eq!(notify.out_trade_no, "ORDER_INV");
  assert_eq!(notify.trade_no.as_deref(), Some("in_123"));
  assert_eq!(notify.state, TradeState::Paid);
  assert_eq!(notify.total_amount, Some(Amount::from_cents(2000)));
  assert_eq!(notify.notify_id.as_deref(), Some("evt_invoice_paid"));

  // invoice.payment_failed -> Closed, amount from amount_due.
  let failed_event = serde_json::json!({
    "id": "evt_invoice_failed",
    "object": "event",
    "created": 1_735_689_900,
    "type": "invoice.payment_failed",
    "data": {
      "object": {
        "id": "in_124",
        "object": "invoice",
        "customer": "cus_123",
        "subscription": "sub_123",
        "status": "open",
        "currency": "usd",
        "amount_due": 1500,
        "amount_paid": 0,
        "amount_remaining": 1500,
        "total": 1500,
        "metadata": {"out_trade_no": "ORDER_FAILED"}
      }
    }
  });
  let notify = client.verify_notify(&signed(failed_event)).unwrap();
  assert_eq!(notify.event_type, "invoice.payment_failed");
  assert_eq!(notify.out_trade_no, "ORDER_FAILED");
  assert_eq!(notify.state, TradeState::Closed);
  assert_eq!(notify.total_amount, Some(Amount::from_cents(1500)));

  // invoice.finalized -> Pending.
  let finalized_event = serde_json::json!({
    "id": "evt_invoice_finalized",
    "object": "event",
    "created": 1_735_689_900,
    "type": "invoice.finalized",
    "data": {
      "object": {
        "id": "in_125",
        "object": "invoice",
        "customer": "cus_123",
        "status": "open",
        "currency": "usd",
        "amount_due": 900,
        "total": 900,
        "metadata": {"out_trade_no": "ORDER_FINAL"}
      }
    }
  });
  let notify = client.verify_notify(&signed(finalized_event)).unwrap();
  assert_eq!(notify.state, TradeState::Pending);
  assert_eq!(notify.total_amount, Some(Amount::from_cents(900)));

  // customer.subscription.deleted -> Closed.
  let deleted_event = serde_json::json!({
    "id": "evt_sub_deleted",
    "object": "event",
    "created": 1_735_689_900,
    "type": "customer.subscription.deleted",
    "data": {
      "object": {
        "id": "sub_123",
        "object": "subscription",
        "customer": "cus_123",
        "status": "canceled",
        "metadata": {"out_trade_no": "ORDER_SUB"}
      }
    }
  });
  let notify = client.verify_notify(&signed(deleted_event)).unwrap();
  assert_eq!(notify.out_trade_no, "ORDER_SUB");
  assert_eq!(notify.trade_no.as_deref(), Some("sub_123"));
  assert_eq!(notify.state, TradeState::Closed);
  assert!(notify.total_amount.is_none());
}

#[tokio::test]
async fn invoice_amount_rejects_zero_total() {
  let invoice = rspay_stripe::Invoice {
    id: "in_zero".to_string(),
    total: 0,
    ..rspay_stripe::Invoice::default()
  };
  assert!(matches!(
    invoice_amount(&invoice),
    Err(Error::UnexpectedResponse(_))
  ));
}

#[tokio::test]
async fn billing_validation_rejects_empty_ids() {
  let (state, _captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(matches!(
    client.retrieve_subscription(" ").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .update_subscription("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .cancel_subscription("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .pause_subscription("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .resume_subscription("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.delete_subscription_discount("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.list_subscription_items("", None).await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.search_subscriptions(" ", None).await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_invoice("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .finalize_invoice("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.pay_invoice("", &serde_json::json!({})).await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.void_invoice("", &serde_json::json!({})).await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.delete_invoice("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.list_invoice_lines("", None).await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.search_invoices(" ", None).await.unwrap_err(),
    Error::InvalidParam(_)
  ));
}
