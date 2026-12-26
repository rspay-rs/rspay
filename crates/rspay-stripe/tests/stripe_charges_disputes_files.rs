//! End-to-end tests for Stripe Charges, Disputes and Files against a local
//! mock Stripe REST API.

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
  content_type: Option<String>,
  idempotency_key: Option<String>,
  body: Vec<u8>,
}

impl CapturedRequest {
  fn body_text(&self) -> String {
    String::from_utf8_lossy(&self.body).into_owned()
  }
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
  let header = |name: &str| {
    headers
      .get(name)
      .and_then(|value| value.to_str().ok())
      .map(str::to_string)
  };
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path,
    content_type: header("content-type"),
    idempotency_key: header("idempotency-key"),
    body: body.to_vec(),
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
    .files_base_url(base_url);
  StripeClient::new(config).unwrap()
}

fn form_fields(body: &str) -> HashMap<String, String> {
  form_urlencoded::parse(body.as_bytes())
    .map(|(key, value)| (key.into_owned(), value.into_owned()))
    .collect()
}

const CHARGE_RESPONSE: &str = r#"{
  "id": "ch_123",
  "object": "charge",
  "amount": 2000,
  "amount_captured": 2000,
  "amount_refunded": 0,
  "currency": "usd",
  "status": "succeeded",
  "paid": true,
  "captured": true,
  "refunded": false,
  "disputed": false,
  "customer": "cus_123",
  "payment_intent": "pi_123",
  "payment_method": "pm_123",
  "balance_transaction": "txn_123",
  "receipt_email": "buyer@example.com",
  "receipt_url": "https://pay.stripe.com/receipts/ch_123",
  "description": "Demo charge",
  "statement_descriptor": "DEMO",
  "metadata": {"out_trade_no": "ORDER_CH"},
  "created": 1735689600,
  "livemode": false
}"#;

const REFUND_RESPONSE: &str = r#"{
  "id": "re_123",
  "object": "refund",
  "amount": 500,
  "currency": "usd",
  "status": "succeeded",
  "payment_intent": "pi_123",
  "charge": "ch_123",
  "reason": "requested_by_customer",
  "metadata": {"out_refund_no": "R1"},
  "created": 1735689700
}"#;

const DISPUTE_RESPONSE: &str = r#"{
  "id": "dp_123",
  "object": "dispute",
  "amount": 2000,
  "currency": "usd",
  "charge": "ch_123",
  "payment_intent": "pi_123",
  "reason": "fraudulent",
  "status": "needs_response",
  "is_charge_refundable": true,
  "evidence": {
    "customer_email_address": "buyer@example.com",
    "product_description": "Pro plan",
    "uncategorized_text": "Customer received the service"
  },
  "evidence_details": {
    "due_by": 1736294400,
    "has_evidence": false,
    "past_due": false,
    "submission_count": 0
  },
  "metadata": {"case": "1"},
  "created": 1735689600,
  "livemode": false
}"#;

const FILE_RESPONSE: &str = r#"{
  "id": "file_123",
  "object": "file",
  "created": 1735689600,
  "expires_at": 1738368000,
  "filename": "evidence.pdf",
  "purpose": "dispute_evidence",
  "size": 16,
  "title": "Evidence",
  "type": "application/pdf",
  "url": "https://files.stripe.com/v1/files/file_123/contents"
}"#;

#[tokio::test]
async fn charge_lifecycle() {
  let charge_list = format!(r#"{{"object":"list","has_more":false,"data":[{CHARGE_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, CHARGE_RESPONSE),
    (200, CHARGE_RESPONSE),
    (200, CHARGE_RESPONSE),
    (200, CHARGE_RESPONSE),
    (200, &charge_list),
    (200, &charge_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_charge(
      &serde_json::json!({
        "amount": 2000,
        "currency": "usd",
        "source": "tok_visa",
        "capture": false,
        "description": "Demo charge",
        "metadata": {"out_trade_no": "ORDER_CH"}
      }),
      Some("charge-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "ch_123");
  assert_eq!(created.amount, 2000);
  assert_eq!(created.amount_captured, 2000);
  assert!(created.paid);
  assert!(created.captured);
  assert!(!created.refunded);
  assert!(!created.disputed);
  assert_eq!(created.customer.as_deref(), Some("cus_123"));
  assert_eq!(created.payment_intent.as_deref(), Some("pi_123"));
  assert_eq!(
    created.receipt_url.as_deref(),
    Some("https://pay.stripe.com/receipts/ch_123")
  );
  assert_eq!(
    created.metadata.get("out_trade_no").map(String::as_str),
    Some("ORDER_CH")
  );

  let retrieved = client.retrieve_charge("ch_123").await.unwrap();
  assert_eq!(retrieved.id, "ch_123");

  let updated = client
    .update_charge(
      "ch_123",
      &serde_json::json!({"description": "Updated", "metadata": {"note": "x"}}),
    )
    .await
    .unwrap();
  assert_eq!(updated.id, "ch_123");

  let captured_charge = client
    .capture_charge(
      "ch_123",
      &serde_json::json!({"amount": 2000, "receipt_email": "buyer@example.com"}),
    )
    .await
    .unwrap();
  assert_eq!(captured_charge.id, "ch_123");

  let charges = client
    .list_charges(Some("cus_123"), Some("pi_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(charges.data.len(), 1);

  let searched = client
    .search_charges("status:'succeeded'", Some(5))
    .await
    .unwrap();
  assert_eq!(searched.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/charges"),
      ("GET", "/v1/charges/ch_123"),
      ("POST", "/v1/charges/ch_123"),
      ("POST", "/v1/charges/ch_123/capture"),
      (
        "GET",
        "/v1/charges?customer=cus_123&payment_intent=pi_123&limit=10"
      ),
      ("GET", "/v1/charges/search?query=status%3A%27succeeded%27&limit=5"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("charge-key-1"));
  let fields = form_fields(&captured[0].body_text());
  assert_eq!(fields.get("amount").map(String::as_str), Some("2000"));
  assert_eq!(fields.get("currency").map(String::as_str), Some("usd"));
  assert_eq!(fields.get("source").map(String::as_str), Some("tok_visa"));
  assert_eq!(fields.get("capture").map(String::as_str), Some("false"));
  assert_eq!(
    fields.get("metadata[out_trade_no]").map(String::as_str),
    Some("ORDER_CH")
  );
  let fields = form_fields(&captured[3].body_text());
  assert_eq!(fields.get("amount").map(String::as_str), Some("2000"));
  assert_eq!(
    fields.get("receipt_email").map(String::as_str),
    Some("buyer@example.com")
  );
}

#[tokio::test]
async fn charge_refund_endpoints() {
  let refund_list = format!(r#"{{"object":"list","has_more":false,"data":[{REFUND_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, REFUND_RESPONSE),
    (200, &refund_list),
    (200, REFUND_RESPONSE),
    (200, REFUND_RESPONSE),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let refund = client
    .create_charge_refund(
      "ch_123",
      &serde_json::json!({
        "amount": 500,
        "reason": "requested_by_customer",
        "metadata": {"out_refund_no": "R1"}
      }),
      Some("charge-refund-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(refund.id, "re_123");
  assert_eq!(refund.amount, 500);
  assert_eq!(refund.charge.as_deref(), Some("ch_123"));
  assert_eq!(
    refund.metadata.get("out_refund_no").map(String::as_str),
    Some("R1")
  );

  let refunds = client.list_charge_refunds("ch_123", Some(10)).await.unwrap();
  assert_eq!(refunds.data.len(), 1);

  let retrieved = client.retrieve_charge_refund("ch_123", "re_123").await.unwrap();
  assert_eq!(retrieved.id, "re_123");

  let updated = client
    .update_charge_refund(
      "ch_123",
      "re_123",
      &serde_json::json!({"metadata": {"note": "updated"}}),
    )
    .await
    .unwrap();
  assert_eq!(updated.id, "re_123");

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/charges/ch_123/refund"),
      ("GET", "/v1/charges/ch_123/refunds?limit=10"),
      ("GET", "/v1/charges/ch_123/refunds/re_123"),
      ("POST", "/v1/charges/ch_123/refunds/re_123"),
    ]
  );
  assert_eq!(
    captured[0].idempotency_key.as_deref(),
    Some("charge-refund-key-1")
  );
  let fields = form_fields(&captured[0].body_text());
  assert_eq!(fields.get("amount").map(String::as_str), Some("500"));
  assert_eq!(
    fields.get("reason").map(String::as_str),
    Some("requested_by_customer")
  );
  assert_eq!(
    fields.get("metadata[out_refund_no]").map(String::as_str),
    Some("R1")
  );
  let fields = form_fields(&captured[3].body_text());
  assert_eq!(fields.get("metadata[note]").map(String::as_str), Some("updated"));
}

#[tokio::test]
async fn dispute_lifecycle_and_charge_scoped_endpoints() {
  let dispute_list = format!(r#"{{"object":"list","has_more":false,"data":[{DISPUTE_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, DISPUTE_RESPONSE),
    (200, &dispute_list),
    (200, DISPUTE_RESPONSE),
    (200, DISPUTE_RESPONSE),
    (200, DISPUTE_RESPONSE),
    (200, DISPUTE_RESPONSE),
    (200, DISPUTE_RESPONSE),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let dispute = client.retrieve_dispute("dp_123").await.unwrap();
  assert_eq!(dispute.id, "dp_123");
  assert_eq!(dispute.amount, 2000);
  assert_eq!(dispute.charge.as_deref(), Some("ch_123"));
  assert_eq!(dispute.payment_intent.as_deref(), Some("pi_123"));
  assert_eq!(dispute.reason, "fraudulent");
  assert_eq!(dispute.status, "needs_response");
  assert!(dispute.is_charge_refundable);
  let evidence = dispute.evidence.as_ref().unwrap();
  assert_eq!(
    evidence.customer_email_address.as_deref(),
    Some("buyer@example.com")
  );
  assert_eq!(evidence.product_description.as_deref(), Some("Pro plan"));
  let details = dispute.evidence_details.as_ref().unwrap();
  assert_eq!(details.due_by, Some(1_736_294_400));
  assert!(!details.has_evidence);
  assert_eq!(details.submission_count, 0);

  let disputes = client
    .list_disputes(Some("ch_123"), Some("pi_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(disputes.data.len(), 1);

  let updated = client
    .update_dispute(
      "dp_123",
      &serde_json::json!({
        "evidence": {
          "customer_email_address": "buyer@example.com",
          "uncategorized_text": "Customer received the service",
          "customer_communication": "file_123"
        },
        "submit": true,
        "metadata": {"case": "1"}
      }),
    )
    .await
    .unwrap();
  assert_eq!(updated.id, "dp_123");

  let closed = client.close_dispute("dp_123").await.unwrap();
  assert_eq!(closed.id, "dp_123");

  let by_charge = client.retrieve_charge_dispute("ch_123").await.unwrap();
  assert_eq!(by_charge.id, "dp_123");

  client
    .update_charge_dispute("ch_123", &serde_json::json!({"submit": true}))
    .await
    .unwrap();
  client.close_charge_dispute("ch_123").await.unwrap();

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("GET", "/v1/disputes/dp_123"),
      ("GET", "/v1/disputes?charge=ch_123&payment_intent=pi_123&limit=10"),
      ("POST", "/v1/disputes/dp_123"),
      ("POST", "/v1/disputes/dp_123/close"),
      ("GET", "/v1/charges/ch_123/dispute"),
      ("POST", "/v1/charges/ch_123/dispute"),
      ("POST", "/v1/charges/ch_123/dispute/close"),
    ]
  );
  let fields = form_fields(&captured[2].body_text());
  assert_eq!(
    fields.get("evidence[customer_email_address]").map(String::as_str),
    Some("buyer@example.com")
  );
  assert_eq!(
    fields.get("evidence[customer_communication]").map(String::as_str),
    Some("file_123")
  );
  assert_eq!(
    fields.get("evidence[uncategorized_text]").map(String::as_str),
    Some("Customer received the service")
  );
  assert_eq!(fields.get("submit").map(String::as_str), Some("true"));
  assert_eq!(fields.get("metadata[case]").map(String::as_str), Some("1"));
}

#[tokio::test]
async fn file_upload_retrieve_and_list() {
  let file_list = format!(r#"{{"object":"list","has_more":false,"data":[{FILE_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, FILE_RESPONSE),
    (200, FILE_RESPONSE),
    (200, &file_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let content = b"%PDF-1.4 evidence";
  let file = client
    .create_file(
      "dispute_evidence",
      "evidence.pdf",
      content,
      Some("application/pdf"),
      Some("file-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(file.id, "file_123");
  assert_eq!(file.filename.as_deref(), Some("evidence.pdf"));
  assert_eq!(file.purpose, "dispute_evidence");
  assert_eq!(file.file_type.as_deref(), Some("application/pdf"));
  assert_eq!(file.size, 16);

  let retrieved = client.retrieve_file("file_123").await.unwrap();
  assert_eq!(retrieved.id, "file_123");

  let files = client
    .list_files(Some("dispute_evidence"), Some(5))
    .await
    .unwrap();
  assert_eq!(files.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/files"),
      ("GET", "/v1/files/file_123"),
      ("GET", "/v1/files?purpose=dispute_evidence&limit=5"),
    ]
  );
  let upload = &captured[0];
  assert_eq!(upload.idempotency_key.as_deref(), Some("file-key-1"));
  let content_type = upload.content_type.as_deref().unwrap();
  assert!(
    content_type.starts_with("multipart/form-data; boundary="),
    "content_type={content_type}"
  );
  let boundary = content_type.split("boundary=").nth(1).unwrap();
  let body = upload.body_text();
  assert!(body.contains(&format!("--{boundary}\r\n")));
  assert!(body.contains("Content-Disposition: form-data; name=\"purpose\"\r\n\r\ndispute_evidence\r\n"));
  assert!(body.contains(
    "Content-Disposition: form-data; name=\"file\"; filename=\"evidence.pdf\"\r\nContent-Type: application/pdf\r\n\r\n"
  ));
  assert!(body.contains("%PDF-1.4 evidence"));
  assert!(body.ends_with(&format!("\r\n--{boundary}--\r\n")));
}

#[tokio::test]
async fn charges_disputes_files_validation_rejects_bad_arguments() {
  let (state, captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // charge requires amount, currency and a payment source.
  for params in [
    serde_json::json!({"currency": "usd", "source": "tok_visa"}),
    serde_json::json!({"amount": 2000, "source": "tok_visa"}),
    serde_json::json!({"amount": 2000, "currency": "usd"}),
  ] {
    assert!(matches!(
      client.create_charge(&params, None).await.unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  assert!(matches!(
    client.retrieve_charge("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.search_charges(" ", None).await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_charge_refund("ch_123", "").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_dispute("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.close_dispute(" ").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_charge_dispute("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_file("", "a.pdf", b"x", None, None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_file("dispute_evidence", "", b"x", None, None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_file("dispute_evidence", "a.pdf", b"", None, None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_file("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));

  assert!(captured.lock().unwrap().is_empty());
}
