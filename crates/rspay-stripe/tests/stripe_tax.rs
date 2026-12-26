//! End-to-end tests for Stripe Tax (calculations, transactions, rates,
//! settings and registrations) against a local mock Stripe REST API.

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

const CALCULATION_RESPONSE: &str = r#"{
  "id": "taxcalc_123",
  "object": "tax.calculation",
  "currency": "usd",
  "amount_total": 1083,
  "tax_amount_exclusive": 83,
  "tax_amount_inclusive": 0,
  "customer_details": {"address": {"country": "US", "postal_code": "10001", "state": "NY"}},
  "expires_at": 1735693200,
  "tax_breakdown": [{"amount": 83, "tax_rate_details": {"percentage_decimal": "8.25", "tax_type": "sales_tax"}, "taxability_reason": "standard_rated"}],
  "tax_date": 1735689600,
  "livemode": false
}"#;

const CALCULATION_LINE_ITEM_RESPONSE: &str = r#"{
  "id": "taxcalcli_123",
  "object": "tax.calculation_line_item",
  "amount": 1000,
  "amount_tax": 83,
  "product": "prod_123",
  "quantity": 1,
  "reference": "item_1",
  "tax_behavior": "exclusive",
  "tax_code": "txcd_99999999",
  "tax_breakdown": [{"amount": 83, "taxability_reason": "standard_rated"}],
  "metadata": {},
  "livemode": false
}"#;

const TRANSACTION_RESPONSE: &str = r#"{
  "id": "tax_123",
  "object": "tax.transaction",
  "currency": "usd",
  "customer": "cus_123",
  "customer_details": {"address": {"country": "US"}},
  "metadata": {"out_trade_no": "ORDER_TAX"},
  "posted_at": 1735689900,
  "reference": "ORDER_TAX",
  "shipping_cost": {"amount": 0, "amount_tax": 0},
  "tax_date": 1735689600,
  "type": "transaction",
  "created": 1735689900,
  "livemode": false
}"#;

const REVERSAL_RESPONSE: &str = r#"{
  "id": "tax_rev_123",
  "object": "tax.transaction",
  "currency": "usd",
  "customer": "cus_123",
  "metadata": {},
  "posted_at": 1735689950,
  "reference": "ORDER_TAX_REV",
  "reversal": {"original_transaction": "tax_123"},
  "tax_date": 1735689600,
  "type": "reversal",
  "created": 1735689950,
  "livemode": false
}"#;

const TRANSACTION_LINE_ITEM_RESPONSE: &str = r#"{
  "id": "taxli_123",
  "object": "tax.transaction_line_item",
  "amount": 1000,
  "amount_tax": 83,
  "product": "prod_123",
  "quantity": 1,
  "reference": "item_1",
  "tax_behavior": "exclusive",
  "tax_code": "txcd_99999999",
  "type": "transaction",
  "metadata": {},
  "livemode": false
}"#;

const TAX_RATE_RESPONSE: &str = r#"{
  "id": "txr_123",
  "object": "tax_rate",
  "active": true,
  "country": "US",
  "description": "California sales tax",
  "display_name": "Sales Tax",
  "inclusive": false,
  "jurisdiction": "CA",
  "jurisdiction_level": "state",
  "percentage": 8.25,
  "effective_percentage": 8.25,
  "rate_type": "percentage",
  "state": "CA",
  "tax_type": "sales_tax",
  "metadata": {"env": "test"},
  "created": 1735689600,
  "livemode": false
}"#;

const TAX_SETTINGS_RESPONSE: &str = r#"{
  "object": "tax.settings",
  "defaults": {"tax_behavior": "exclusive", "tax_code": "txcd_99999999"},
  "head_office": {"address": {"country": "US", "postal_code": "94107"}},
  "status": "active",
  "status_details": {},
  "livemode": false
}"#;

const TAX_REGISTRATION_RESPONSE: &str = r#"{
  "id": "taxreg_123",
  "object": "tax.registration",
  "active_from": 1735689600,
  "country": "US",
  "country_options": {"type": "standard", "us": {"state": "CA"}},
  "expires_at": 1767225600,
  "status": "active",
  "created": 1735689600,
  "livemode": false
}"#;

#[tokio::test]
async fn tax_calculation_and_transaction_lifecycle() {
  let calc_list =
    format!(r#"{{"object":"list","has_more":false,"data":[{CALCULATION_LINE_ITEM_RESPONSE}]}}"#);
  let txn_list = format!(r#"{{"object":"list","has_more":false,"data":[{TRANSACTION_LINE_ITEM_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, CALCULATION_RESPONSE),
    (200, CALCULATION_RESPONSE),
    (200, &calc_list),
    (200, TRANSACTION_RESPONSE),
    (200, REVERSAL_RESPONSE),
    (200, TRANSACTION_RESPONSE),
    (200, &txn_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let calculation = client
    .create_tax_calculation(
      &serde_json::json!({
        "currency": "usd",
        "customer_details": {
          "address": {"country": "US", "postal_code": "10001", "state": "NY"}
        },
        "line_items": [{
          "amount": 1000,
          "reference": "item_1",
          "tax_behavior": "exclusive",
          "tax_code": "txcd_99999999"
        }]
      }),
      Some("tax-calc-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(calculation.id, "taxcalc_123");
  assert_eq!(calculation.currency, "usd");
  assert_eq!(calculation.amount_total, 1083);
  assert_eq!(calculation.tax_amount_exclusive, 83);
  assert_eq!(calculation.tax_amount_inclusive, 0);
  assert_eq!(calculation.expires_at, Some(1_735_693_200));
  assert_eq!(calculation.tax_breakdown[0]["amount"], 83);
  assert_eq!(
    calculation.customer_details.as_ref().unwrap()["address"]["state"],
    "NY"
  );

  let retrieved = client.retrieve_tax_calculation("taxcalc_123").await.unwrap();
  assert_eq!(retrieved.id, "taxcalc_123");

  let calc_items = client
    .list_tax_calculation_line_items("taxcalc_123", Some(10))
    .await
    .unwrap();
  assert_eq!(calc_items.data.len(), 1);
  let item = &calc_items.data[0];
  assert_eq!(item.id, "taxcalcli_123");
  assert_eq!(item.amount, 1000);
  assert_eq!(item.amount_tax, 83);
  assert_eq!(item.reference.as_deref(), Some("item_1"));
  assert_eq!(item.tax_code.as_deref(), Some("txcd_99999999"));
  assert_eq!(item.tax_behavior.as_deref(), Some("exclusive"));

  let transaction = client
    .create_tax_transaction_from_calculation(
      &serde_json::json!({
        "calculation": "taxcalc_123",
        "reference": "ORDER_TAX",
        "metadata": {"out_trade_no": "ORDER_TAX"}
      }),
      Some("tax-txn-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(transaction.id, "tax_123");
  assert_eq!(transaction.reference, "ORDER_TAX");
  assert_eq!(transaction.transaction_type, "transaction");
  assert_eq!(transaction.posted_at, Some(1_735_689_900));
  assert_eq!(
    transaction.metadata.get("out_trade_no").map(String::as_str),
    Some("ORDER_TAX")
  );

  let reversal = client
    .create_tax_transaction_reversal(
      &serde_json::json!({
        "mode": "full",
        "original_transaction": "tax_123",
        "reference": "ORDER_TAX_REV"
      }),
      Some("tax-rev-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(reversal.id, "tax_rev_123");
  assert_eq!(reversal.transaction_type, "reversal");
  assert_eq!(reversal.reference, "ORDER_TAX_REV");
  assert_eq!(
    reversal.reversal.as_ref().unwrap()["original_transaction"],
    "tax_123"
  );

  let retrieved_txn = client.retrieve_tax_transaction("tax_123").await.unwrap();
  assert_eq!(retrieved_txn.id, "tax_123");

  let txn_items = client
    .list_tax_transaction_line_items("tax_123", Some(5))
    .await
    .unwrap();
  assert_eq!(txn_items.data.len(), 1);
  assert_eq!(txn_items.data[0].line_type, "transaction");
  assert_eq!(txn_items.data[0].amount_tax, 83);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/tax/calculations"),
      ("GET", "/v1/tax/calculations/taxcalc_123"),
      ("GET", "/v1/tax/calculations/taxcalc_123/line_items?limit=10"),
      ("POST", "/v1/tax/transactions/create_from_calculation"),
      ("POST", "/v1/tax/transactions/create_reversal"),
      ("GET", "/v1/tax/transactions/tax_123"),
      ("GET", "/v1/tax/transactions/tax_123/line_items?limit=5"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("tax-calc-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("currency").map(String::as_str), Some("usd"));
  assert_eq!(
    fields.get("line_items[0][amount]").map(String::as_str),
    Some("1000")
  );
  assert_eq!(
    fields.get("line_items[0][reference]").map(String::as_str),
    Some("item_1")
  );
  assert_eq!(
    fields.get("line_items[0][tax_behavior]").map(String::as_str),
    Some("exclusive")
  );
  assert_eq!(
    fields.get("customer_details[address][state]").map(String::as_str),
    Some("NY")
  );
  assert_eq!(captured[3].idempotency_key.as_deref(), Some("tax-txn-key-1"));
  let fields = form_fields(&captured[3].body);
  assert_eq!(fields.get("calculation").map(String::as_str), Some("taxcalc_123"));
  assert_eq!(fields.get("reference").map(String::as_str), Some("ORDER_TAX"));
  assert_eq!(
    fields.get("metadata[out_trade_no]").map(String::as_str),
    Some("ORDER_TAX")
  );
  assert_eq!(captured[4].idempotency_key.as_deref(), Some("tax-rev-key-1"));
  let fields = form_fields(&captured[4].body);
  assert_eq!(fields.get("mode").map(String::as_str), Some("full"));
  assert_eq!(
    fields.get("original_transaction").map(String::as_str),
    Some("tax_123")
  );
  assert_eq!(fields.get("reference").map(String::as_str), Some("ORDER_TAX_REV"));
}

#[tokio::test]
async fn tax_rates_crud() {
  let rate_list = format!(r#"{{"object":"list","has_more":false,"data":[{TAX_RATE_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, TAX_RATE_RESPONSE),
    (200, TAX_RATE_RESPONSE),
    (200, TAX_RATE_RESPONSE),
    (200, &rate_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_tax_rate(
      &serde_json::json!({
        "display_name": "Sales Tax",
        "inclusive": false,
        "percentage": 8.25,
        "country": "US",
        "state": "CA",
        "jurisdiction": "CA",
        "description": "California sales tax",
        "metadata": {"env": "test"}
      }),
      Some("tax-rate-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "txr_123");
  assert!(created.active);
  assert!(!created.inclusive);
  assert_eq!(created.display_name, "Sales Tax");
  assert_eq!(created.percentage, 8.25);
  assert_eq!(created.effective_percentage, Some(8.25));
  assert_eq!(created.country.as_deref(), Some("US"));
  assert_eq!(created.state.as_deref(), Some("CA"));
  assert_eq!(created.tax_type.as_deref(), Some("sales_tax"));

  let retrieved = client.retrieve_tax_rate("txr_123").await.unwrap();
  assert_eq!(retrieved.id, "txr_123");

  let updated = client
    .update_tax_rate(
      "txr_123",
      &serde_json::json!({"active": false, "description": "Inactive"}),
    )
    .await
    .unwrap();
  assert_eq!(updated.id, "txr_123");

  let rates = client
    .list_tax_rates(Some(true), Some(false), Some(10))
    .await
    .unwrap();
  assert_eq!(rates.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/tax_rates"),
      ("GET", "/v1/tax_rates/txr_123"),
      ("POST", "/v1/tax_rates/txr_123"),
      ("GET", "/v1/tax_rates?active=true&inclusive=false&limit=10"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("tax-rate-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("display_name").map(String::as_str), Some("Sales Tax"));
  assert_eq!(fields.get("inclusive").map(String::as_str), Some("false"));
  assert_eq!(fields.get("percentage").map(String::as_str), Some("8.25"));
  assert_eq!(fields.get("country").map(String::as_str), Some("US"));
  assert_eq!(fields.get("metadata[env]").map(String::as_str), Some("test"));
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("active").map(String::as_str), Some("false"));
}

#[tokio::test]
async fn tax_settings_and_registrations() {
  let reg_list = format!(r#"{{"object":"list","has_more":false,"data":[{TAX_REGISTRATION_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, TAX_SETTINGS_RESPONSE),
    (200, TAX_SETTINGS_RESPONSE),
    (200, TAX_REGISTRATION_RESPONSE),
    (200, TAX_REGISTRATION_RESPONSE),
    (200, TAX_REGISTRATION_RESPONSE),
    (200, &reg_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let settings = client.retrieve_tax_settings().await.unwrap();
  assert_eq!(settings.status, "active");
  assert_eq!(settings.defaults.as_ref().unwrap()["tax_behavior"], "exclusive");
  assert_eq!(settings.head_office.as_ref().unwrap()["address"]["country"], "US");

  let updated_settings = client
    .update_tax_settings(&serde_json::json!({
      "defaults": {"tax_behavior": "exclusive", "tax_code": "txcd_99999999"},
      "head_office": {"address": {"country": "US", "postal_code": "94107"}}
    }))
    .await
    .unwrap();
  assert_eq!(updated_settings.status, "active");

  let registration = client
    .create_tax_registration(
      &serde_json::json!({
        "active_from": 1_735_689_600,
        "country": "US",
        "country_options": {"type": "standard", "us": {"state": "CA"}},
        "expires_at": 1_767_225_600
      }),
      Some("tax-reg-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(registration.id, "taxreg_123");
  assert_eq!(registration.country, "US");
  assert_eq!(registration.status, "active");
  assert_eq!(registration.active_from, 1_735_689_600);
  assert_eq!(registration.expires_at, Some(1_767_225_600));
  assert_eq!(registration.country_options.as_ref().unwrap()["type"], "standard");

  let retrieved = client.retrieve_tax_registration("taxreg_123").await.unwrap();
  assert_eq!(retrieved.id, "taxreg_123");

  let updated = client
    .update_tax_registration("taxreg_123", &serde_json::json!({"expires_at": 1_798_761_600}))
    .await
    .unwrap();
  assert_eq!(updated.id, "taxreg_123");

  let registrations = client
    .list_tax_registrations(Some("active"), Some(10))
    .await
    .unwrap();
  assert_eq!(registrations.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("GET", "/v1/tax/settings"),
      ("POST", "/v1/tax/settings"),
      ("POST", "/v1/tax/registrations"),
      ("GET", "/v1/tax/registrations/taxreg_123"),
      ("POST", "/v1/tax/registrations/taxreg_123"),
      ("GET", "/v1/tax/registrations?status=active&limit=10"),
    ]
  );
  let fields = form_fields(&captured[1].body);
  assert_eq!(
    fields.get("defaults[tax_behavior]").map(String::as_str),
    Some("exclusive")
  );
  assert_eq!(
    fields.get("defaults[tax_code]").map(String::as_str),
    Some("txcd_99999999")
  );
  assert_eq!(
    fields.get("head_office[address][country]").map(String::as_str),
    Some("US")
  );
  assert_eq!(captured[2].idempotency_key.as_deref(), Some("tax-reg-key-1"));
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("active_from").map(String::as_str), Some("1735689600"));
  assert_eq!(fields.get("country").map(String::as_str), Some("US"));
  assert_eq!(
    fields.get("country_options[type]").map(String::as_str),
    Some("standard")
  );
  assert_eq!(
    fields.get("country_options[us][state]").map(String::as_str),
    Some("CA")
  );
  let fields = form_fields(&captured[4].body);
  assert_eq!(fields.get("expires_at").map(String::as_str), Some("1798761600"));
}

#[tokio::test]
async fn tax_validation_rejects_missing_fields() {
  let (state, captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  for params in [
    serde_json::json!({"line_items": [{"amount": 1000}]}),
    serde_json::json!({"currency": "usd"}),
    serde_json::json!({"currency": "usd", "line_items": []}),
  ] {
    assert!(matches!(
      client.create_tax_calculation(&params, None).await.unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  for params in [
    serde_json::json!({"reference": "R1"}),
    serde_json::json!({"calculation": "taxcalc_123"}),
  ] {
    assert!(matches!(
      client
        .create_tax_transaction_from_calculation(&params, None)
        .await
        .unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  for params in [
    serde_json::json!({"original_transaction": "tax_123", "reference": "R1"}),
    serde_json::json!({"mode": "full", "reference": "R1"}),
    serde_json::json!({"mode": "full", "original_transaction": "tax_123"}),
  ] {
    assert!(matches!(
      client
        .create_tax_transaction_reversal(&params, None)
        .await
        .unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  for params in [
    serde_json::json!({"inclusive": false, "percentage": 8.25}),
    serde_json::json!({"display_name": "Tax", "inclusive": false}),
    serde_json::json!({"display_name": "Tax", "percentage": 8.25}),
  ] {
    assert!(matches!(
      client.create_tax_rate(&params, None).await.unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  for params in [
    serde_json::json!({"country": "US", "country_options": {"type": "standard"}}),
    serde_json::json!({"active_from": 1_735_689_600, "country_options": {"type": "standard"}}),
    serde_json::json!({"active_from": 1_735_689_600, "country": "US"}),
  ] {
    assert!(matches!(
      client.create_tax_registration(&params, None).await.unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  assert!(matches!(
    client.retrieve_tax_calculation("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .list_tax_calculation_line_items(" ", None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_tax_transaction("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .list_tax_transaction_line_items("", None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_tax_rate("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .update_tax_rate("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_tax_registration("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .update_tax_registration("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));

  assert!(captured.lock().unwrap().is_empty());
}
