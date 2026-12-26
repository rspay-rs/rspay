//! End-to-end tests for Stripe Credit Notes and Quotes against a local mock
//! Stripe REST API.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::Error;
use rspay_stripe::{StripeClient, StripeConfig};

const SECRET_KEY: &str = "sk_test_51H8testsecretkey";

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
  StripeClient::new(StripeConfig::new(SECRET_KEY).unwrap().base_url(base_url)).unwrap()
}

fn form_fields(body: &str) -> HashMap<String, String> {
  form_urlencoded::parse(body.as_bytes())
    .map(|(key, value)| (key.into_owned(), value.into_owned()))
    .collect()
}

const CREDIT_NOTE_RESPONSE: &str = r#"{
  "id": "cn_123",
  "object": "credit_note",
  "amount": 500,
  "amount_shipping": 0,
  "created": 1735689600,
  "currency": "usd",
  "customer": "cus_123",
  "invoice": "in_123",
  "livemode": false,
  "memo": "Goodwill credit",
  "metadata": {"case": "1"},
  "number": "CN-0001",
  "out_of_band_amount": 0,
  "pdf": "https://pay.stripe.com/credit_notes/cn_123/pdf",
  "post_payment_amount": 500,
  "pre_payment_amount": 0,
  "reason": "order_change",
  "refunds": [],
  "status": "issued",
  "subtotal": 500,
  "total": 500,
  "total_taxes": [],
  "type": "post_payment",
  "discount_amount": 0,
  "effective_at": 1735689600,
  "voided_at": null
}"#;

const CREDIT_NOTE_LINE_RESPONSE: &str = r#"{
  "id": "cnli_123",
  "object": "credit_note_line_item",
  "amount": 500,
  "description": "Pro plan credit",
  "discount_amount": 0,
  "invoice_line_item": "il_123",
  "quantity": 1,
  "tax_rates": [],
  "taxes": [],
  "type": "invoice_line_item",
  "unit_amount": 500,
  "metadata": {},
  "livemode": false
}"#;

const QUOTE_RESPONSE: &str = r#"{
  "id": "qt_123",
  "object": "quote",
  "amount_subtotal": 2000,
  "amount_total": 2000,
  "collection_method": "send_invoice",
  "computed": {"recurring": null, "upfront": {"amount_subtotal": 2000, "amount_total": 2000}},
  "currency": "usd",
  "customer": "cus_123",
  "description": "Pro plan quote",
  "expires_at": 1738368000,
  "footer": "Thanks for your business",
  "header": "Proposal",
  "invoice": null,
  "metadata": {"deal": "d-1"},
  "number": "QT-0001",
  "status": "draft",
  "subscription": null,
  "subscription_data": {"description": "Pro plan"},
  "total_details": {"amount_discount": 0, "amount_tax": 0},
  "status_transitions": {"finalized_at": null, "accepted_at": null, "canceled_at": null},
  "created": 1735689600,
  "livemode": false
}"#;

const QUOTE_ITEM_RESPONSE: &str = r#"{
  "id": "li_quote_123",
  "object": "item",
  "amount_discount": 0,
  "amount_subtotal": 2000,
  "amount_tax": 0,
  "amount_total": 2000,
  "currency": "usd",
  "description": "Pro plan",
  "quantity": 1,
  "price": {
    "id": "price_123",
    "object": "price",
    "currency": "usd",
    "unit_amount": 2000,
    "product": "prod_123",
    "active": true,
    "type": "recurring"
  },
  "metadata": {}
}"#;

#[tokio::test]
async fn credit_note_lifecycle_and_previews() {
  let note_list = format!(r#"{{"object":"list","has_more":false,"data":[{CREDIT_NOTE_RESPONSE}]}}"#);
  let line_list = format!(r#"{{"object":"list","has_more":false,"data":[{CREDIT_NOTE_LINE_RESPONSE}]}}"#);
  let voided = CREDIT_NOTE_RESPONSE
    .replace(r#""status": "issued""#, r#""status": "void""#)
    .replace(r#""voided_at": null"#, r#""voided_at": 1735689900"#);
  let (state, captured, _responses) = setup(vec![
    (200, CREDIT_NOTE_RESPONSE),
    (200, CREDIT_NOTE_RESPONSE),
    (200, CREDIT_NOTE_RESPONSE),
    (200, &voided),
    (200, &note_list),
    (200, &line_list),
    (200, CREDIT_NOTE_RESPONSE),
    (200, &line_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_credit_note(
      &serde_json::json!({
        "invoice": "in_123",
        "amount": 500,
        "memo": "Goodwill credit",
        "reason": "order_change",
        "metadata": {"case": "1"}
      }),
      Some("credit-note-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "cn_123");
  assert_eq!(created.amount, 500);
  assert_eq!(created.invoice.as_deref(), Some("in_123"));
  assert_eq!(created.customer.as_deref(), Some("cus_123"));
  assert_eq!(created.status, "issued");
  assert_eq!(created.credit_note_type, "post_payment");
  assert_eq!(created.number.as_deref(), Some("CN-0001"));
  assert_eq!(
    created.pdf.as_deref(),
    Some("https://pay.stripe.com/credit_notes/cn_123/pdf")
  );
  assert_eq!(created.memo.as_deref(), Some("Goodwill credit"));
  assert_eq!(created.post_payment_amount, 500);
  assert_eq!(created.pre_payment_amount, 0);

  let retrieved = client.retrieve_credit_note("cn_123").await.unwrap();
  assert_eq!(retrieved.id, "cn_123");

  let updated = client
    .update_credit_note("cn_123", &serde_json::json!({"memo": "Updated memo"}))
    .await
    .unwrap();
  assert_eq!(updated.id, "cn_123");

  let voided_note = client.void_credit_note("cn_123").await.unwrap();
  assert_eq!(voided_note.status, "void");
  assert_eq!(voided_note.voided_at, Some(1_735_689_900));

  let notes = client
    .list_credit_notes(Some("cus_123"), Some("in_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(notes.data.len(), 1);

  let lines = client.list_credit_note_lines("cn_123", Some(5)).await.unwrap();
  assert_eq!(lines.data.len(), 1);
  let line = &lines.data[0];
  assert_eq!(line.id, "cnli_123");
  assert_eq!(line.amount, 500);
  assert_eq!(line.invoice_line_item.as_deref(), Some("il_123"));
  assert_eq!(line.line_type, "invoice_line_item");
  assert_eq!(line.unit_amount, Some(500));

  let preview = client
    .preview_credit_note(&serde_json::json!({
      "invoice": "in_123",
      "amount": 500,
      "memo": "Preview"
    }))
    .await
    .unwrap();
  assert_eq!(preview.id, "cn_123");

  let preview_lines = client
    .preview_credit_note_lines(&serde_json::json!({"invoice": "in_123"}), Some(5))
    .await
    .unwrap();
  assert_eq!(preview_lines.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/credit_notes"),
      ("GET", "/v1/credit_notes/cn_123"),
      ("POST", "/v1/credit_notes/cn_123"),
      ("POST", "/v1/credit_notes/cn_123/void"),
      ("GET", "/v1/credit_notes?customer=cus_123&invoice=in_123&limit=10"),
      ("GET", "/v1/credit_notes/cn_123/lines?limit=5"),
      (
        "GET",
        "/v1/credit_notes/preview?amount=500&invoice=in_123&memo=Preview"
      ),
      ("GET", "/v1/credit_notes/preview/lines?invoice=in_123&limit=5"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("credit-note-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("invoice").map(String::as_str), Some("in_123"));
  assert_eq!(fields.get("amount").map(String::as_str), Some("500"));
  assert_eq!(fields.get("memo").map(String::as_str), Some("Goodwill credit"));
  assert_eq!(fields.get("reason").map(String::as_str), Some("order_change"));
  assert_eq!(fields.get("metadata[case]").map(String::as_str), Some("1"));
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("memo").map(String::as_str), Some("Updated memo"));
}

#[tokio::test]
async fn quote_lifecycle_pdf_and_line_items() {
  let quote_list = format!(r#"{{"object":"list","has_more":false,"data":[{QUOTE_RESPONSE}]}}"#);
  let item_list = format!(r#"{{"object":"list","has_more":false,"data":[{QUOTE_ITEM_RESPONSE}]}}"#);
  let finalized = QUOTE_RESPONSE.replace(r#""status": "draft""#, r#""status": "open""#);
  let accepted = QUOTE_RESPONSE
    .replace(r#""status": "draft""#, r#""status": "accepted""#)
    .replace(r#""invoice": null"#, r#""invoice": "in_456""#)
    .replace(r#""subscription": null"#, r#""subscription": "sub_456""#);
  let canceled = QUOTE_RESPONSE.replace(r#""status": "draft""#, r#""status": "canceled""#);
  let (state, captured, _responses) = setup(vec![
    (200, QUOTE_RESPONSE),
    (200, QUOTE_RESPONSE),
    (200, QUOTE_RESPONSE),
    (200, &quote_list),
    (200, &finalized),
    (200, &accepted),
    (200, &canceled),
    (200, "%PDF-1.4 quote"),
    (200, &item_list),
    (200, &item_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_quote(
      &serde_json::json!({
        "customer": "cus_123",
        "collection_method": "send_invoice",
        "line_items": [{"price": "price_123", "quantity": 1}],
        "description": "Pro plan quote",
        "header": "Proposal",
        "footer": "Thanks for your business",
        "subscription_data": {"description": "Pro plan"},
        "metadata": {"deal": "d-1"}
      }),
      Some("quote-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "qt_123");
  assert_eq!(created.status, "draft");
  assert_eq!(created.amount_total, 2000);
  assert_eq!(created.collection_method, "send_invoice");
  assert_eq!(created.customer.as_deref(), Some("cus_123"));
  assert_eq!(created.number.as_deref(), Some("QT-0001"));
  assert_eq!(created.header.as_deref(), Some("Proposal"));
  assert_eq!(created.footer.as_deref(), Some("Thanks for your business"));
  assert_eq!(created.expires_at, 1_738_368_000);
  assert_eq!(created.total_details.as_ref().unwrap()["amount_discount"], 0);
  assert_eq!(
    created.subscription_data.as_ref().unwrap()["description"],
    "Pro plan"
  );

  let retrieved = client.retrieve_quote("qt_123").await.unwrap();
  assert_eq!(retrieved.id, "qt_123");

  let updated = client
    .update_quote("qt_123", &serde_json::json!({"footer": "Updated footer"}))
    .await
    .unwrap();
  assert_eq!(updated.id, "qt_123");

  let quotes = client
    .list_quotes(Some("cus_123"), Some("open"), Some(10))
    .await
    .unwrap();
  assert_eq!(quotes.data.len(), 1);

  let finalized = client
    .finalize_quote("qt_123", &serde_json::json!({"expires_at": 1_738_368_000}))
    .await
    .unwrap();
  assert_eq!(finalized.status, "open");

  let accepted = client
    .accept_quote("qt_123", &serde_json::json!({}))
    .await
    .unwrap();
  assert_eq!(accepted.status, "accepted");
  assert_eq!(accepted.invoice.as_deref(), Some("in_456"));
  assert_eq!(accepted.subscription.as_deref(), Some("sub_456"));

  let canceled = client
    .cancel_quote("qt_123", &serde_json::json!({}))
    .await
    .unwrap();
  assert_eq!(canceled.status, "canceled");

  let pdf = client.quote_pdf("qt_123").await.unwrap();
  assert_eq!(pdf, b"%PDF-1.4 quote");

  let items = client.list_quote_line_items("qt_123", Some(5)).await.unwrap();
  assert_eq!(items.data.len(), 1);
  assert_eq!(items.data[0].id, "li_quote_123");
  assert_eq!(items.data[0].amount_total, 2000);
  assert_eq!(items.data[0].price.as_ref().unwrap().id, "price_123");

  let computed = client
    .list_quote_computed_upfront_line_items("qt_123", Some(5))
    .await
    .unwrap();
  assert_eq!(computed.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/quotes"),
      ("GET", "/v1/quotes/qt_123"),
      ("POST", "/v1/quotes/qt_123"),
      ("GET", "/v1/quotes?customer=cus_123&status=open&limit=10"),
      ("POST", "/v1/quotes/qt_123/finalize"),
      ("POST", "/v1/quotes/qt_123/accept"),
      ("POST", "/v1/quotes/qt_123/cancel"),
      ("GET", "/v1/quotes/qt_123/pdf"),
      ("GET", "/v1/quotes/qt_123/line_items?limit=5"),
      ("GET", "/v1/quotes/qt_123/computed_upfront_line_items?limit=5"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("quote-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("customer").map(String::as_str), Some("cus_123"));
  assert_eq!(
    fields.get("line_items[0][price]").map(String::as_str),
    Some("price_123")
  );
  assert_eq!(
    fields.get("line_items[0][quantity]").map(String::as_str),
    Some("1")
  );
  assert_eq!(
    fields.get("collection_method").map(String::as_str),
    Some("send_invoice")
  );
  assert_eq!(
    fields.get("subscription_data[description]").map(String::as_str),
    Some("Pro plan")
  );
  assert_eq!(fields.get("metadata[deal]").map(String::as_str), Some("d-1"));
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("footer").map(String::as_str), Some("Updated footer"));
  let fields = form_fields(&captured[4].body);
  assert_eq!(fields.get("expires_at").map(String::as_str), Some("1738368000"));
}

#[tokio::test]
async fn quote_pdf_error_is_mapped_to_channel_error() {
  let (state, _captured, _responses) = setup(vec![(
    404,
    r#"{"error":{"type":"invalid_request_error","code":"resource_missing","message":"No such quote"}}"#,
  )]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let err = client.quote_pdf("qt_missing").await.unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "resource_missing");
  assert_eq!(channel.message, "No such quote");
}

#[tokio::test]
async fn credit_notes_and_quotes_validation_rejects_missing_fields() {
  let (state, captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // credit note requires invoice.
  assert!(matches!(
    client
      .create_credit_note(&serde_json::json!({"amount": 500}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .preview_credit_note(&serde_json::json!({"amount": 500}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .preview_credit_note_lines(&serde_json::json!({}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_credit_note("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.void_credit_note(" ").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.list_credit_note_lines("", None).await.unwrap_err(),
    Error::InvalidParam(_)
  ));

  // quote requires customer (unless from_quote) and line_items.
  assert!(matches!(
    client
      .create_quote(&serde_json::json!({"line_items": [{"price": "price_1"}]}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_quote(&serde_json::json!({"customer": "cus_123"}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_quote(
        &serde_json::json!({"customer": "cus_123", "line_items": []}),
        None
      )
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_quote("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .finalize_quote("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.accept_quote("", &serde_json::json!({})).await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.cancel_quote("", &serde_json::json!({})).await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.quote_pdf("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.list_quote_line_items("", None).await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .list_quote_computed_upfront_line_items("", None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));

  assert!(captured.lock().unwrap().is_empty());
}
