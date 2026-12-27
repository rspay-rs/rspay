//! End-to-end tests for Stripe Billing Meters, meter events, usage alerts
//! and credit grants against a local mock Stripe REST API.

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

const METER_RESPONSE: &str = r#"{
  "id": "mtr_123",
  "object": "billing.meter",
  "display_name": "API Calls",
  "event_name": "api_call",
  "default_aggregation": {"formula": "sum"},
  "value_settings": {"event_payload_key": "value"},
  "customer_mapping": {"type": "by_id", "event_payload_key": "stripe_customer_id"},
  "event_time_window": "hour",
  "status": "active",
  "created": 1735689600,
  "updated": 1735689600,
  "livemode": false
}"#;

const SUMMARY_RESPONSE: &str = r#"{
  "object": "list",
  "has_more": false,
  "data": [{
    "id": "mtrusg_123",
    "object": "billing.meter_event_summary",
    "aggregated_value": 42.0,
    "start_time": 1735689600,
    "end_time": 1735693200,
    "meter": "mtr_123",
    "livemode": false
  }]
}"#;

const METER_EVENT_RESPONSE: &str = r#"{
  "object": "billing.meter_event",
  "event_name": "api_call",
  "identifier": "id_1",
  "payload": {"stripe_customer_id": "cus_123", "value": 5},
  "timestamp": 1735689600,
  "created": 1735689600,
  "livemode": false
}"#;

const ADJUSTMENT_RESPONSE: &str = r#"{
  "object": "billing.meter_event_adjustment",
  "event_name": "api_call",
  "type": "cancel",
  "status": "complete",
  "cancel": {"identifier": "id_1"},
  "livemode": false
}"#;

const ALERT_RESPONSE: &str = r#"{
  "id": "alert_123",
  "object": "billing.alert",
  "alert_type": "usage_threshold",
  "title": "Usage alert",
  "status": "active",
  "usage_threshold": {
    "meter": "mtr_123",
    "gte": 1000,
    "recurrence": "one_time",
    "filters": [{"type": "customer", "customer": "cus_123"}]
  },
  "livemode": false
}"#;

const CREDIT_GRANT_RESPONSE: &str = r#"{
  "id": "credgr_123",
  "object": "billing.credit_grant",
  "customer": "cus_123",
  "name": "Promo credits",
  "category": "promotional",
  "amount": {"type": "monetary", "monetary": {"currency": "usd", "value": 1000}},
  "applicability_config": {"scope": {"price_type": "metered"}},
  "effective_at": 1735689600,
  "expires_at": 1738368000,
  "priority": 1,
  "metadata": {"campaign": "launch"},
  "created": 1735689600,
  "updated": 1735689600,
  "livemode": false
}"#;

const BALANCE_SUMMARY_RESPONSE: &str = r#"{
  "object": "billing.credit_balance_summary",
  "customer": "cus_123",
  "balances": [{"currency": "usd", "available_balance": {"monetary": {"currency": "usd", "value": 1000}}}],
  "livemode": false
}"#;

const BALANCE_TXN_RESPONSE: &str = r#"{
  "id": "cbtx_123",
  "object": "billing.credit_balance_transaction",
  "credit_grant": "credgr_123",
  "type": "credit",
  "effective_at": 1735689600,
  "created": 1735689600,
  "credit": {"amount": {"monetary": {"currency": "usd", "value": 1000}}, "type": "credit"},
  "livemode": false
}"#;

#[tokio::test]
async fn billing_meter_lifecycle_and_summaries() {
  let inactive = METER_RESPONSE.replace(r#""status": "active""#, r#""status": "inactive""#);
  let list = format!(r#"{{"object":"list","has_more":false,"data":[{METER_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, METER_RESPONSE),
    (200, METER_RESPONSE),
    (200, METER_RESPONSE),
    (200, &list),
    (200, &inactive),
    (200, METER_RESPONSE),
    (200, SUMMARY_RESPONSE),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_billing_meter(
      &serde_json::json!({
        "display_name": "API Calls",
        "event_name": "api_call",
        "default_aggregation": {"formula": "sum"},
        "value_settings": {"event_payload_key": "value"},
        "customer_mapping": {"type": "by_id", "event_payload_key": "stripe_customer_id"},
        "event_time_window": "hour"
      }),
      Some("meter-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "mtr_123");
  assert_eq!(created.display_name, "API Calls");
  assert_eq!(created.event_name, "api_call");
  assert_eq!(created.status, "active");
  assert_eq!(created.default_aggregation.as_ref().unwrap()["formula"], "sum");
  assert_eq!(
    created.value_settings.as_ref().unwrap()["event_payload_key"],
    "value"
  );
  assert_eq!(created.customer_mapping.as_ref().unwrap()["type"], "by_id");
  assert_eq!(created.event_time_window.as_deref(), Some("hour"));

  let retrieved = client.retrieve_billing_meter("mtr_123").await.unwrap();
  assert_eq!(retrieved.id, "mtr_123");

  let updated = client
    .update_billing_meter("mtr_123", &serde_json::json!({"display_name": "API Calls v2"}))
    .await
    .unwrap();
  assert_eq!(updated.id, "mtr_123");

  let meters = client
    .list_billing_meters(Some("active"), Some(10))
    .await
    .unwrap();
  assert_eq!(meters.data.len(), 1);

  let deactivated = client.deactivate_billing_meter("mtr_123").await.unwrap();
  assert_eq!(deactivated.status, "inactive");

  let reactivated = client.reactivate_billing_meter("mtr_123").await.unwrap();
  assert_eq!(reactivated.status, "active");

  let summaries = client
    .list_billing_meter_event_summaries(
      "mtr_123",
      "cus_123",
      1_735_689_600,
      1_735_776_000,
      Some("hour"),
      Some(10),
    )
    .await
    .unwrap();
  assert_eq!(summaries.data.len(), 1);
  let summary = &summaries.data[0];
  assert_eq!(summary.id, "mtrusg_123");
  assert_eq!(summary.aggregated_value, 42.0);
  assert_eq!(summary.start_time, 1_735_689_600);
  assert_eq!(summary.end_time, 1_735_693_200);
  assert_eq!(summary.meter.as_deref(), Some("mtr_123"));

  let captured = captured.lock().unwrap();
  let summary_paths: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary_paths,
    vec![
      ("POST", "/v1/billing/meters"),
      ("GET", "/v1/billing/meters/mtr_123"),
      ("POST", "/v1/billing/meters/mtr_123"),
      ("GET", "/v1/billing/meters?status=active&limit=10"),
      ("POST", "/v1/billing/meters/mtr_123/deactivate"),
      ("POST", "/v1/billing/meters/mtr_123/reactivate"),
      (
        "GET",
        "/v1/billing/meters/mtr_123/event_summaries?customer=cus_123&start_time=1735689600&end_time=1735776000&value_grouping_window=hour&limit=10"
      ),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("meter-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("display_name").map(String::as_str), Some("API Calls"));
  assert_eq!(fields.get("event_name").map(String::as_str), Some("api_call"));
  assert_eq!(
    fields.get("default_aggregation[formula]").map(String::as_str),
    Some("sum")
  );
  assert_eq!(
    fields
      .get("value_settings[event_payload_key]")
      .map(String::as_str),
    Some("value")
  );
  assert_eq!(
    fields
      .get("customer_mapping[event_payload_key]")
      .map(String::as_str),
    Some("stripe_customer_id")
  );
  assert_eq!(fields.get("event_time_window").map(String::as_str), Some("hour"));
}

#[tokio::test]
async fn meter_events_and_adjustments() {
  let (state, captured, _responses) = setup(vec![(200, METER_EVENT_RESPONSE), (200, ADJUSTMENT_RESPONSE)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let event = client
    .create_billing_meter_event(
      &serde_json::json!({
        "event_name": "api_call",
        "identifier": "id_1",
        "payload": {"stripe_customer_id": "cus_123", "value": 5},
        "timestamp": 1_735_689_600
      }),
      Some("meter-event-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(event.event_name, "api_call");
  assert_eq!(event.identifier.as_deref(), Some("id_1"));
  assert_eq!(event.payload.as_ref().unwrap()["stripe_customer_id"], "cus_123");
  assert_eq!(event.payload.as_ref().unwrap()["value"], 5);
  assert_eq!(event.timestamp, Some(1_735_689_600));

  let adjustment = client
    .create_billing_meter_event_adjustment(
      &serde_json::json!({
        "event_name": "api_call",
        "type": "cancel",
        "cancel": {"identifier": "id_1"}
      }),
      Some("meter-adj-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(adjustment.event_name, "api_call");
  assert_eq!(adjustment.adjustment_type, "cancel");
  assert_eq!(adjustment.status.as_deref(), Some("complete"));
  assert_eq!(adjustment.cancel.as_ref().unwrap()["identifier"], "id_1");

  let captured = captured.lock().unwrap();
  let summary_paths: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary_paths,
    vec![
      ("POST", "/v1/billing/meter_events"),
      ("POST", "/v1/billing/meter_event_adjustments"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("meter-event-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("event_name").map(String::as_str), Some("api_call"));
  assert_eq!(fields.get("identifier").map(String::as_str), Some("id_1"));
  assert_eq!(
    fields.get("payload[stripe_customer_id]").map(String::as_str),
    Some("cus_123")
  );
  assert_eq!(fields.get("payload[value]").map(String::as_str), Some("5"));
  assert_eq!(fields.get("timestamp").map(String::as_str), Some("1735689600"));
  assert_eq!(captured[1].idempotency_key.as_deref(), Some("meter-adj-key-1"));
  let fields = form_fields(&captured[1].body);
  assert_eq!(fields.get("type").map(String::as_str), Some("cancel"));
  assert_eq!(fields.get("cancel[identifier]").map(String::as_str), Some("id_1"));
}

#[tokio::test]
async fn billing_alerts_lifecycle() {
  let inactive = ALERT_RESPONSE.replace(r#""status": "active""#, r#""status": "inactive""#);
  let archived = ALERT_RESPONSE.replace(r#""status": "active""#, r#""status": "archived""#);
  let list = format!(r#"{{"object":"list","has_more":false,"data":[{ALERT_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, ALERT_RESPONSE),
    (200, ALERT_RESPONSE),
    (200, &list),
    (200, ALERT_RESPONSE),
    (200, &inactive),
    (200, &archived),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_billing_alert(
      &serde_json::json!({
        "alert_type": "usage_threshold",
        "title": "Usage alert",
        "usage_threshold": {
          "meter": "mtr_123",
          "gte": 1000,
          "recurrence": "one_time",
          "filters": [{"type": "customer", "customer": "cus_123"}]
        }
      }),
      Some("alert-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "alert_123");
  assert_eq!(created.alert_type, "usage_threshold");
  assert_eq!(created.title, "Usage alert");
  assert_eq!(created.status, "active");
  assert_eq!(created.usage_threshold.as_ref().unwrap()["meter"], "mtr_123");
  assert_eq!(created.usage_threshold.as_ref().unwrap()["gte"], 1000);
  assert_eq!(
    created.usage_threshold.as_ref().unwrap()["recurrence"],
    "one_time"
  );

  let retrieved = client.retrieve_billing_alert("alert_123").await.unwrap();
  assert_eq!(retrieved.id, "alert_123");

  let alerts = client
    .list_billing_alerts(Some("usage_threshold"), Some("mtr_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(alerts.data.len(), 1);

  assert_eq!(
    client.activate_billing_alert("alert_123").await.unwrap().status,
    "active"
  );
  assert_eq!(
    client.deactivate_billing_alert("alert_123").await.unwrap().status,
    "inactive"
  );
  assert_eq!(
    client.archive_billing_alert("alert_123").await.unwrap().status,
    "archived"
  );

  let captured = captured.lock().unwrap();
  let summary_paths: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary_paths,
    vec![
      ("POST", "/v1/billing/alerts"),
      ("GET", "/v1/billing/alerts/alert_123"),
      (
        "GET",
        "/v1/billing/alerts?alert_type=usage_threshold&meter=mtr_123&limit=10"
      ),
      ("POST", "/v1/billing/alerts/alert_123/activate"),
      ("POST", "/v1/billing/alerts/alert_123/deactivate"),
      ("POST", "/v1/billing/alerts/alert_123/archive"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("alert-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(
    fields.get("alert_type").map(String::as_str),
    Some("usage_threshold")
  );
  assert_eq!(fields.get("title").map(String::as_str), Some("Usage alert"));
  assert_eq!(
    fields.get("usage_threshold[meter]").map(String::as_str),
    Some("mtr_123")
  );
  assert_eq!(
    fields.get("usage_threshold[gte]").map(String::as_str),
    Some("1000")
  );
  assert_eq!(
    fields.get("usage_threshold[recurrence]").map(String::as_str),
    Some("one_time")
  );
  assert_eq!(
    fields
      .get("usage_threshold[filters][0][customer]")
      .map(String::as_str),
    Some("cus_123")
  );
}

#[tokio::test]
async fn credit_grants_and_credit_balance() {
  let voided = CREDIT_GRANT_RESPONSE.replace(
    r#""created": 1735689600"#,
    r#""voided_at": 1735689900, "created": 1735689600"#,
  );
  let list = format!(r#"{{"object":"list","has_more":false,"data":[{CREDIT_GRANT_RESPONSE}]}}"#);
  let txn_list = format!(r#"{{"object":"list","has_more":false,"data":[{BALANCE_TXN_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, CREDIT_GRANT_RESPONSE),
    (200, CREDIT_GRANT_RESPONSE),
    (200, CREDIT_GRANT_RESPONSE),
    (200, &list),
    (200, CREDIT_GRANT_RESPONSE),
    (200, &voided),
    (200, BALANCE_SUMMARY_RESPONSE),
    (200, &txn_list),
    (200, BALANCE_TXN_RESPONSE),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_credit_grant(
      &serde_json::json!({
        "customer": "cus_123",
        "name": "Promo credits",
        "category": "promotional",
        "amount": {"type": "monetary", "monetary": {"currency": "usd", "value": 1000}},
        "applicability_config": {"scope": {"price_type": "metered"}},
        "effective_at": 1_735_689_600,
        "expires_at": 1_738_368_000,
        "priority": 1,
        "metadata": {"campaign": "launch"}
      }),
      Some("grant-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "credgr_123");
  assert_eq!(created.customer.as_deref(), Some("cus_123"));
  assert_eq!(created.name.as_deref(), Some("Promo credits"));
  assert_eq!(created.category, "promotional");
  assert_eq!(created.amount.as_ref().unwrap()["monetary"]["value"], 1000);
  assert_eq!(
    created.applicability_config.as_ref().unwrap()["scope"]["price_type"],
    "metered"
  );
  assert_eq!(created.priority, Some(1));
  assert_eq!(created.expires_at, Some(1_738_368_000));
  assert_eq!(
    created.metadata.get("campaign").map(String::as_str),
    Some("launch")
  );

  let retrieved = client.retrieve_credit_grant("credgr_123").await.unwrap();
  assert_eq!(retrieved.id, "credgr_123");

  let updated = client
    .update_credit_grant("credgr_123", &serde_json::json!({"expires_at": 1_767_225_600}))
    .await
    .unwrap();
  assert_eq!(updated.id, "credgr_123");

  let grants = client
    .list_credit_grants(Some("cus_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(grants.data.len(), 1);

  let expired = client.expire_credit_grant("credgr_123").await.unwrap();
  assert_eq!(expired.id, "credgr_123");

  let voided = client.void_credit_grant("credgr_123").await.unwrap();
  assert_eq!(voided.voided_at, Some(1_735_689_900));

  let summary = client
    .retrieve_credit_balance_summary(
      "cus_123",
      Some(&serde_json::json!({"type": "credit_grant", "credit_grant": "credgr_123"})),
    )
    .await
    .unwrap();
  assert_eq!(summary.customer.as_deref(), Some("cus_123"));
  assert_eq!(summary.balances.len(), 1);
  assert_eq!(summary.balances[0]["currency"], "usd");

  let txns = client
    .list_credit_balance_transactions(Some("cus_123"), Some("credgr_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(txns.data.len(), 1);
  let txn = &txns.data[0];
  assert_eq!(txn.id, "cbtx_123");
  assert_eq!(txn.transaction_type, "credit");
  assert_eq!(txn.credit_grant.as_deref(), Some("credgr_123"));
  assert_eq!(txn.credit.as_ref().unwrap()["amount"]["monetary"]["value"], 1000);

  let retrieved_txn = client
    .retrieve_credit_balance_transaction("cbtx_123")
    .await
    .unwrap();
  assert_eq!(retrieved_txn.id, "cbtx_123");

  let captured = captured.lock().unwrap();
  let summary_paths: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary_paths,
    vec![
      ("POST", "/v1/billing/credit_grants"),
      ("GET", "/v1/billing/credit_grants/credgr_123"),
      ("POST", "/v1/billing/credit_grants/credgr_123"),
      ("GET", "/v1/billing/credit_grants?customer=cus_123&limit=10"),
      ("POST", "/v1/billing/credit_grants/credgr_123/expire"),
      ("POST", "/v1/billing/credit_grants/credgr_123/void"),
      (
        "GET",
        "/v1/billing/credit_balance_summary?customer=cus_123&filter%5Bcredit_grant%5D=credgr_123&filter%5Btype%5D=credit_grant"
      ),
      (
        "GET",
        "/v1/billing/credit_balance_transactions?customer=cus_123&credit_grant=credgr_123&limit=10"
      ),
      ("GET", "/v1/billing/credit_balance_transactions/cbtx_123"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("grant-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("customer").map(String::as_str), Some("cus_123"));
  assert_eq!(fields.get("amount[type]").map(String::as_str), Some("monetary"));
  assert_eq!(
    fields.get("amount[monetary][currency]").map(String::as_str),
    Some("usd")
  );
  assert_eq!(
    fields.get("amount[monetary][value]").map(String::as_str),
    Some("1000")
  );
  assert_eq!(
    fields
      .get("applicability_config[scope][price_type]")
      .map(String::as_str),
    Some("metered")
  );
  assert_eq!(fields.get("priority").map(String::as_str), Some("1"));
  assert_eq!(
    fields.get("metadata[campaign]").map(String::as_str),
    Some("launch")
  );
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("expires_at").map(String::as_str), Some("1767225600"));
}

#[tokio::test]
async fn meters_credit_grants_alerts_validation_rejects_missing_fields() {
  let (state, captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  for params in [
    serde_json::json!({"display_name": "M", "event_name": "e"}),
    serde_json::json!({"default_aggregation": {"formula": "sum"}, "event_name": "e"}),
    serde_json::json!({"default_aggregation": {"formula": "sum"}, "display_name": "M"}),
  ] {
    assert!(matches!(
      client.create_billing_meter(&params, None).await.unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  for params in [
    serde_json::json!({"payload": {"value": 1}}),
    serde_json::json!({"event_name": "api_call"}),
  ] {
    assert!(matches!(
      client
        .create_billing_meter_event(&params, None)
        .await
        .unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  for params in [
    serde_json::json!({"type": "cancel"}),
    serde_json::json!({"event_name": "api_call"}),
  ] {
    assert!(matches!(
      client
        .create_billing_meter_event_adjustment(&params, None)
        .await
        .unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  for params in [
    serde_json::json!({"title": "Alert"}),
    serde_json::json!({"alert_type": "usage_threshold"}),
  ] {
    assert!(matches!(
      client.create_billing_alert(&params, None).await.unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  for params in [
    serde_json::json!({"customer": "cus_123", "amount": {"type": "monetary"}}),
    serde_json::json!({"customer": "cus_123", "applicability_config": {}}),
    serde_json::json!({"amount": {"type": "monetary"}, "applicability_config": {}}),
  ] {
    assert!(matches!(
      client.create_credit_grant(&params, None).await.unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  assert!(matches!(
    client.retrieve_billing_meter("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .list_billing_meter_event_summaries("mtr_123", "", 1, 2, None, None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_billing_alert("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.archive_billing_alert("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_credit_grant("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.void_credit_grant("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .retrieve_credit_balance_summary("", None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_credit_balance_transaction("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));

  assert!(captured.lock().unwrap().is_empty());
}
