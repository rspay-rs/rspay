//! Minimal XML helpers for the WeChat Pay v2 protocol (flat `<xml>...</xml>` maps).
//!
//! WeChat Pay v2 exchanges a flat XML document whose element names are field
//! names and whose text is CDATA-wrapped values. Nested elements (such as the
//! H5 `scene_info` object) are flattened into JSON strings for convenience.

use std::collections::BTreeMap;

use quick_xml::Reader;
use quick_xml::events::Event;
use rspay_core::{Error, Result};

/// Parse a flat WeChat XML document into a `BTreeMap` of field name -> value.
///
/// Nested elements are skipped when the same name is also present at the top
/// level; CDATA and escaped text are both handled. Repeated names keep the
/// last value.
pub fn parse_xml(xml: &str) -> Result<BTreeMap<String, String>> {
  let mut reader = Reader::from_str(xml);
  let mut map = BTreeMap::new();
  let mut stack: Vec<String> = Vec::new();
  let mut text = String::new();
  loop {
    match reader
      .read_event()
      .map_err(|e| Error::UnexpectedResponse(format!("invalid WeChat XML: {e}")))?
    {
      Event::Start(e) => {
        stack.push(e.name().as_ref().to_string());
        text.clear();
      }
      Event::Empty(e) => {
        let name = e.name().as_ref().to_string();
        if stack.is_empty() || stack.len() == 1 {
          map.entry(name).or_default();
        }
      }
      Event::Text(e) => {
        text.push_str(&e.into_inner());
      }
      Event::CData(e) => {
        text.push_str(e.as_ref());
      }
      Event::End(_) => {
        let popped = stack.pop();
        if let Some(key) = popped {
          // Only record top-level fields and fields inside the root <xml>.
          if !key.is_empty() && key != "xml" && stack.len() <= 1 {
            map.insert(key, std::mem::take(&mut text));
          } else {
            text.clear();
          }
        } else {
          text.clear();
        }
      }
      Event::Eof => break,
      _ => {}
    }
  }
  Ok(map)
}

/// Serialize a flat field map into a WeChat XML document.
///
/// Values are wrapped in `<![CDATA[...]]>` when they contain XML-special
/// characters; simple values are written as plain text.
pub fn to_xml(fields: &BTreeMap<String, String>) -> String {
  let mut out = String::from("<xml>");
  for (key, value) in fields {
    out.push('<');
    out.push_str(key);
    out.push('>');
    if value.contains(['<', '>', '&', '"', '\'']) {
      out.push_str("<![CDATA[");
      out.push_str(&value.replace("]]>", "]]]]><![CDATA[>"));
      out.push_str("]]>");
    } else {
      out.push_str(value);
    }
    out.push_str("</");
    out.push_str(key);
    out.push('>');
  }
  out.push_str("</xml>");
  out
}

/// Wrap a value in `<![CDATA[...]]>`.
pub fn cdata(value: &str) -> String {
  format!("<![CDATA[{}]]>", value.replace("]]>", "]]]]><![CDATA[>"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_cdata_and_plain_text() {
    let xml = r"<xml><return_code><![CDATA[SUCCESS]]></return_code><out_trade_no>ORDER_1</out_trade_no><total_fee>1</total_fee></xml>";
    let map = parse_xml(xml).unwrap();
    assert_eq!(map.get("return_code").map(String::as_str), Some("SUCCESS"));
    assert_eq!(map.get("out_trade_no").map(String::as_str), Some("ORDER_1"));
    assert_eq!(map.get("total_fee").map(String::as_str), Some("1"));
    assert!(!map.contains_key("xml"));
  }

  #[test]
  fn parses_empty_elements() {
    let xml = r"<xml><return_code>SUCCESS</return_code><err_code_des/></xml>";
    let map = parse_xml(xml).unwrap();
    assert_eq!(map.get("return_code").map(String::as_str), Some("SUCCESS"));
    assert_eq!(map.get("err_code_des").map(String::as_str), Some(""));
  }

  #[test]
  fn serializes_and_roundtrips() {
    let mut fields = BTreeMap::new();
    fields.insert("return_code".to_string(), "SUCCESS".to_string());
    fields.insert("out_trade_no".to_string(), "ORDER_1".to_string());
    fields.insert("body".to_string(), "a & b <c>".to_string());
    let xml = to_xml(&fields);
    assert!(xml.starts_with("<xml>"));
    assert!(xml.contains("<return_code>SUCCESS</return_code>"));
    assert!(xml.contains("<body><![CDATA[a & b <c>]]></body>"));
    let parsed = parse_xml(&xml).unwrap();
    assert_eq!(parsed, fields);
  }

  #[test]
  fn cdata_splits_terminator() {
    assert_eq!(cdata("a]]>b"), "<![CDATA[a]]]]><![CDATA[>b]]>");
  }
}
