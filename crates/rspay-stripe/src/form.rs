//! Stripe form encoding (`application/x-www-form-urlencoded`).
//!
//! Stripe's REST API takes nested parameters as bracketed form fields:
//! `metadata[order_id]=ORDER_1`, `line_items[0][price]=price_1`,
//! `payment_method_types[0]=card`. [`flatten_value`] converts a JSON object
//! into that representation and [`encode_fields`] percent-encodes the result.

use std::collections::BTreeMap;

use serde_json::Value;

use rspay_core::{Error, Result};

/// One encoded form field (`name`, `value`).
pub type FormField = (String, String);

/// Flatten a JSON value into Stripe bracketed form fields.
///
/// - Objects produce `key[sub]=value` entries (recursively).
/// - Arrays produce `key[0]=value`, `key[1]=value` entries (recursively).
/// - `Null` values are skipped.
/// - Scalars are converted to strings (`true` / `false`, integers as-is,
///   floating point numbers without a trailing `.0` when integral).
///
/// The top-level value must be an object; a scalar or array top level is
/// rejected with [`Error::InvalidParam`].
pub fn flatten_value(value: &Value) -> Result<Vec<FormField>> {
  let Some(object) = value.as_object() else {
    return Err(Error::invalid_param("form params must be a JSON object"));
  };
  let mut out = Vec::new();
  for (key, item) in object {
    flatten_entry(key, item, &mut out);
  }
  Ok(out)
}

fn flatten_entry(prefix: &str, value: &Value, out: &mut Vec<FormField>) {
  match value {
    Value::Null => {}
    Value::Bool(flag) => out.push((
      prefix.to_string(),
      if *flag { "true" } else { "false" }.to_string(),
    )),
    Value::Number(number) => {
      let text = if let Some(int) = number.as_i64() {
        int.to_string()
      } else if let Some(uint) = number.as_u64() {
        uint.to_string()
      } else if let Some(float) = number.as_f64()
        && float.fract() == 0.0
        && float.abs() < 9_007_199_254_740_992.0
      {
        format!("{float:.0}")
      } else {
        number.to_string()
      };
      out.push((prefix.to_string(), text));
    }
    Value::String(text) => out.push((prefix.to_string(), text.clone())),
    Value::Array(items) => {
      for (index, item) in items.iter().enumerate() {
        flatten_entry(&format!("{prefix}[{index}]"), item, out);
      }
    }
    Value::Object(map) => {
      for (key, item) in map {
        flatten_entry(&format!("{prefix}[{key}]"), item, out);
      }
    }
  }
}

/// Flatten an optional JSON object and append it to `fields`.
///
/// Existing keys in `fields` are kept; flattened keys are only added when not
/// already present, so callers can set defaults first and let `extra`
/// override them when desired (pass `override_existing = true`).
pub fn merge_extra(
  fields: &mut Vec<FormField>,
  extra: Option<&Value>,
  override_existing: bool,
) -> Result<()> {
  let Some(extra) = extra else {
    return Ok(());
  };
  if extra.is_null() {
    return Ok(());
  }
  let flattened = flatten_value(extra)?;
  for (key, value) in flattened {
    if override_existing {
      if let Some(slot) = fields.iter_mut().find(|(existing, _)| *existing == key) {
        slot.1 = value;
        continue;
      }
    } else if fields.iter().any(|(existing, _)| *existing == key) {
      continue;
    }
    fields.push((key, value));
  }
  Ok(())
}

/// Percent-encode fields into an `application/x-www-form-urlencoded` body.
pub fn encode_fields(fields: &[FormField]) -> String {
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (key, value) in fields {
    serializer.append_pair(key, value);
  }
  serializer.finish()
}

/// Convert a list of fields into a `BTreeMap` (useful for tests).
pub fn fields_map(fields: &[FormField]) -> BTreeMap<String, String> {
  fields.iter().cloned().collect()
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  #[test]
  fn flattens_nested_objects_and_arrays() {
    let value = json!({
      "amount": 1234,
      "currency": "usd",
      "metadata": { "order_id": "ORDER_1", "attach": "a" },
      "payment_method_types": ["card", "alipay"],
      "line_items": [
        { "price_data": { "currency": "usd", "product_data": { "name": "Demo" } }, "quantity": 2 }
      ],
      "automatic_payment_methods": { "enabled": true },
      "empty": null,
      "ratio": 1.5
    });
    let fields = flatten_value(&value).unwrap();
    let map = fields_map(&fields);
    assert_eq!(map.get("amount").map(String::as_str), Some("1234"));
    assert_eq!(map.get("currency").map(String::as_str), Some("usd"));
    assert_eq!(map.get("metadata[order_id]").map(String::as_str), Some("ORDER_1"));
    assert_eq!(
      map.get("payment_method_types[0]").map(String::as_str),
      Some("card")
    );
    assert_eq!(
      map.get("payment_method_types[1]").map(String::as_str),
      Some("alipay")
    );
    assert_eq!(
      map
        .get("line_items[0][price_data][product_data][name]")
        .map(String::as_str),
      Some("Demo")
    );
    assert_eq!(map.get("line_items[0][quantity]").map(String::as_str), Some("2"));
    assert_eq!(
      map.get("automatic_payment_methods[enabled]").map(String::as_str),
      Some("true")
    );
    assert_eq!(map.get("ratio").map(String::as_str), Some("1.5"));
    assert!(!map.contains_key("empty"));
    assert_eq!(fields.len(), 11);
  }

  #[test]
  fn integral_floats_render_without_decimal() {
    let fields = flatten_value(&json!({"value": 12.0})).unwrap();
    assert_eq!(fields[0], ("value".to_string(), "12".to_string()));
  }

  #[test]
  fn rejects_non_object_top_level() {
    assert!(flatten_value(&json!("text")).is_err());
    assert!(flatten_value(&json!([1, 2])).is_err());
  }

  #[test]
  fn encodes_and_merges_extra() {
    let mut fields = vec![
      ("amount".to_string(), "100".to_string()),
      ("metadata[out_trade_no]".to_string(), "ORDER_1".to_string()),
    ];
    merge_extra(
      &mut fields,
      Some(&json!({"metadata": {"out_trade_no": "ORDER_X", "extra": "1"}, "capture_method": "manual"})),
      false,
    )
    .unwrap();
    let map = fields_map(&fields);
    assert_eq!(
      map.get("metadata[out_trade_no]").map(String::as_str),
      Some("ORDER_1")
    );
    assert_eq!(map.get("metadata[extra]").map(String::as_str), Some("1"));
    assert_eq!(map.get("capture_method").map(String::as_str), Some("manual"));

    merge_extra(&mut fields, Some(&json!({"amount": 999})), true).unwrap();
    let map = fields_map(&fields);
    assert_eq!(map.get("amount").map(String::as_str), Some("999"));

    let body = encode_fields(&[("metadata[a b]".to_string(), "x&y".to_string())]);
    assert_eq!(body, "metadata%5Ba+b%5D=x%26y");
  }
}
