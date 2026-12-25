//! Typed direct-merchant WeChat Pay v3 transaction and refund methods.
//!
//! These mirror gopay's `V3Transaction*` / `V3Refund` / `V3RefundQuery`
//! methods: raw JSON request bodies (with `appid` / `mchid` filled from the
//! client configuration when absent) and typed response models.

use rspay_core::{Error, Result};
use serde_json::{Value, json};

use crate::client::WechatClient;
use crate::models::{H5Response, NativeResponse, PrepayResponse, QueryOrderResponse, RefundOrderResponse};
use crate::sign::ScorePayParams;

impl WechatClient {
  // ------------------------------------------------------------------
  // Direct-merchant transactions
  // ------------------------------------------------------------------

  /// `POST /v3/pay/transactions/native` — Native prepay with a raw JSON body.
  ///
  /// `appid` and `mchid` default to the configured values when absent.
  pub async fn native_prepay(&self, body: Value) -> Result<NativeResponse> {
    let body = self.transaction_body(body, &["out_trade_no", "description", "amount"])?;
    let value = self.post("/v3/pay/transactions/native", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/pay/transactions/jsapi` — JSAPI / mini-program prepay with a
  /// raw JSON body.
  ///
  /// `appid` and `mchid` default to the configured values when absent.
  pub async fn jsapi_prepay(&self, body: Value) -> Result<PrepayResponse> {
    let body = self.transaction_body(body, &["out_trade_no", "description", "amount", "payer"])?;
    let value = self.post("/v3/pay/transactions/jsapi", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/pay/transactions/app` — App prepay with a raw JSON body.
  ///
  /// `appid` and `mchid` default to the configured values when absent.
  pub async fn app_prepay(&self, body: Value) -> Result<PrepayResponse> {
    let body = self.transaction_body(body, &["out_trade_no", "description", "amount"])?;
    let value = self.post("/v3/pay/transactions/app", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/pay/transactions/h5` — H5 prepay with a raw JSON body.
  ///
  /// `appid` and `mchid` default to the configured values when absent.
  pub async fn h5_prepay(&self, body: Value) -> Result<H5Response> {
    let body = self.transaction_body(body, &["out_trade_no", "description", "amount", "scene_info"])?;
    let value = self.post("/v3/pay/transactions/h5", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/pay/transactions/id/{transaction_id}` — query a direct-merchant
  /// order by WeChat transaction id.
  pub async fn query_order_by_transaction_id(&self, transaction_id: &str) -> Result<QueryOrderResponse> {
    if transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("mchid", &self.config.mch_id);
    let value = self
      .get(&format!(
        "/v3/pay/transactions/id/{transaction_id}?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/pay/transactions/out-trade-no/{out_trade_no}` — query a
  /// direct-merchant order by merchant order number.
  pub async fn query_order_by_out_trade_no(&self, out_trade_no: &str) -> Result<QueryOrderResponse> {
    if out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("mchid", &self.config.mch_id);
    let value = self
      .get(&format!(
        "/v3/pay/transactions/out-trade-no/{out_trade_no}?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/pay/transactions/out-trade-no/{out_trade_no}/close` — close a
  /// direct-merchant order.
  pub async fn close_order(&self, out_trade_no: &str) -> Result<()> {
    if out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let body = json!({ "mchid": self.config.mch_id });
    self
      .post(
        &format!("/v3/pay/transactions/out-trade-no/{out_trade_no}/close"),
        body,
      )
      .await?;
    Ok(())
  }

  // ------------------------------------------------------------------
  // Direct-merchant refunds
  // ------------------------------------------------------------------

  /// `POST /v3/refund/domestic/refunds` — apply for a refund with a raw JSON
  /// body.
  ///
  /// Required fields: `out_trade_no` (or `transaction_id`), `out_refund_no`
  /// and `amount`.
  pub async fn refund_order(&self, body: Value) -> Result<RefundOrderResponse> {
    let map = body
      .as_object()
      .ok_or_else(|| Error::invalid_param("request body must be a JSON object"))?;
    let has_trade = map
      .get("out_trade_no")
      .and_then(Value::as_str)
      .is_some_and(|value| !value.trim().is_empty())
      || map
        .get("transaction_id")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty());
    if !has_trade {
      return Err(Error::invalid_param(
        "out_trade_no or transaction_id must not be empty",
      ));
    }
    require_non_empty_field(map, "out_refund_no")?;
    require_non_empty_field(map, "amount")?;
    let value = self.post("/v3/refund/domestic/refunds", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/refund/domestic/refunds/{out_refund_no}` — query a refund by
  /// merchant refund number.
  pub async fn refund_query(&self, out_refund_no: &str) -> Result<RefundOrderResponse> {
    if out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let value = self
      .get(&format!("/v3/refund/domestic/refunds/{out_refund_no}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Pay-score signing aliases (gopay PaySignOf*Score)
  // ------------------------------------------------------------------

  /// Build the signed parameters for WeChat Pay Score confirmation in the App
  /// (gopay `PaySignOfAppScore`).
  pub fn pay_sign_of_app_score(&self, package: &str) -> Result<ScorePayParams> {
    self.score_pay_params(package)
  }

  /// Build the signed parameters for WeChat Pay Score confirmation in JSAPI
  /// (gopay `PaySignOfJSAPIScore`).
  pub fn pay_sign_of_jsapi_score(&self, package: &str) -> Result<ScorePayParams> {
    self.score_pay_params(package)
  }

  /// Build the signed parameters for WeChat Pay Score confirmation in a
  /// mini program (gopay `PaySignOfAppletScore`).
  pub fn pay_sign_of_applet_score(&self, package: &str) -> Result<ScorePayParams> {
    self.score_pay_params(package)
  }

  /// Build Pay Score confirmation parameters for an explicit `mch_id`
  /// (defaults to the configured merchant id when empty).
  pub fn score_pay_params_for(&self, mch_id: &str, package: &str) -> Result<ScorePayParams> {
    if package.trim().is_empty() {
      return Err(Error::invalid_param("package must not be empty"));
    }
    let mch_id = if mch_id.trim().is_empty() {
      self.config.mch_id.as_str()
    } else {
      mch_id
    };
    let timestamp = chrono::Utc::now().timestamp();
    let nonce = random_nonce();
    crate::sign::score_pay_params(self.config.api_v3_key_bytes(), mch_id, package, timestamp, &nonce)
  }

  fn transaction_body(&self, body: Value, required: &[&str]) -> Result<Value> {
    let Some(map) = body.as_object() else {
      return Err(Error::invalid_param("request body must be a JSON object"));
    };
    for key in required {
      require_non_empty_field(map, key)?;
    }
    let mut body = body;
    if let Value::Object(map) = &mut body {
      map
        .entry("appid".to_string())
        .or_insert_with(|| json!(self.config.app_id));
      map
        .entry("mchid".to_string())
        .or_insert_with(|| json!(self.config.mch_id));
    }
    Ok(body)
  }
}

fn require_non_empty_field(map: &serde_json::Map<String, Value>, key: &str) -> Result<()> {
  match map.get(key) {
    None | Some(Value::Null) => Err(Error::invalid_param(format!("{key} must not be empty"))),
    Some(Value::String(value)) if value.trim().is_empty() => {
      Err(Error::invalid_param(format!("{key} must not be empty")))
    }
    Some(Value::Object(map)) if map.is_empty() => {
      Err(Error::invalid_param(format!("{key} must not be empty")))
    }
    Some(Value::Array(values)) if values.is_empty() => {
      Err(Error::invalid_param(format!("{key} must not be empty")))
    }
    _ => Ok(()),
  }
}

fn random_nonce() -> String {
  use rand::RngExt;
  const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
  let mut rng = rand::rng();
  (0..32)
    .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
    .collect()
}
