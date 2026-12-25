//! Minimal XML helpers for the JD Pay V2.0 protocol.
//!
//! JD Pay exchanges nested `<jdpay>...</jdpay>` documents. Requests are built
//! from sorted field maps; responses are parsed into a small tree so the
//! outer envelope (`result` / `encrypt`) and the decrypted business document
//! can be inspected without a heavy XML dependency.

use quick_xml::Reader;
use quick_xml::events::Event;
use rspay_core::{Error, Result};

/// A parsed XML element.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct XmlNode {
  /// Element name.
  pub name: String,
  /// Concatenated text content directly inside this element.
  pub text: String,
  /// Child elements in document order.
  pub children: Vec<XmlNode>,
}

impl XmlNode {
  /// Return the first direct child with the given name.
  pub fn child(&self, name: &str) -> Option<&XmlNode> {
    self.children.iter().find(|child| child.name == name)
  }

  /// Return the text of the first direct child with the given name.
  pub fn child_text(&self, name: &str) -> Option<&str> {
    self.child(name).map(|child| child.text.as_str())
  }
}

fn resolve_entity(name: &str) -> Option<String> {
  match name {
    "amp" => Some("&".to_string()),
    "lt" => Some("<".to_string()),
    "gt" => Some(">".to_string()),
    "quot" => Some("\"".to_string()),
    "apos" => Some("'".to_string()),
    other => {
      if other.starts_with('#') {
        let parsed = quick_xml::events::BytesRef::new(other).resolve_char_ref().ok()?;
        parsed.map(|c| c.to_string())
      } else {
        None
      }
    }
  }
}

/// Parse an XML document into a tree. Returns the root element.
pub fn parse(xml: &str) -> Result<XmlNode> {
  let mut reader = Reader::from_str(xml);
  let mut stack: Vec<XmlNode> = Vec::new();
  let mut root: Option<XmlNode> = None;
  let mut text = String::new();

  let flush_text = |stack: &mut Vec<XmlNode>, text: &mut String| {
    if let Some(current) = stack.last_mut() {
      current.text.push_str(text);
    }
    text.clear();
  };

  loop {
    match reader
      .read_event()
      .map_err(|e| Error::UnexpectedResponse(format!("invalid JD Pay XML: {e}")))?
    {
      Event::Start(e) => {
        flush_text(&mut stack, &mut text);
        stack.push(XmlNode {
          name: e.name().as_ref().to_string(),
          text: String::new(),
          children: Vec::new(),
        });
      }
      Event::Empty(e) => {
        flush_text(&mut stack, &mut text);
        let node = XmlNode {
          name: e.name().as_ref().to_string(),
          text: String::new(),
          children: Vec::new(),
        };
        if let Some(parent) = stack.last_mut() {
          parent.children.push(node);
        } else if root.is_none() {
          root = Some(node);
        }
      }
      Event::Text(e) => {
        let content = e.xml10_content();
        text.push_str(&content);
      }
      Event::CData(e) => {
        text.push_str(e.as_ref());
      }
      Event::GeneralRef(e) => {
        let name = e.into_inner();
        if let Some(resolved) = resolve_entity(name.as_ref()) {
          text.push_str(&resolved);
        } else {
          text.push('&');
          text.push_str(name.as_ref());
          text.push(';');
        }
      }
      Event::End(_) => {
        let node = stack.pop();
        if let Some(mut node) = node {
          node.text.push_str(&text);
          text.clear();
          if let Some(parent) = stack.last_mut() {
            parent.children.push(node);
          } else if root.is_none() {
            root = Some(node);
          }
        }
      }
      Event::Eof => break,
      _ => {}
    }
  }

  root.ok_or_else(|| Error::UnexpectedResponse("empty JD Pay XML document".to_string()))
}

/// Escape a value for XML element text.
pub fn escape(value: &str) -> String {
  let mut out = String::with_capacity(value.len());
  for ch in value.chars() {
    match ch {
      '&' => out.push_str("&amp;"),
      '<' => out.push_str("&lt;"),
      '>' => out.push_str("&gt;"),
      '"' => out.push_str("&quot;"),
      '\'' => out.push_str("&apos;"),
      other => out.push(other),
    }
  }
  out
}

/// Serialize a flat field map as `<jdpay>` inner XML without declaration.
///
/// Fields are emitted in map order (callers pass a `BTreeMap` for sorted
/// output); empty values are serialized as `<name></name>`, matching the
/// reference JD Pay SDK behavior.
pub fn fields_to_xml(fields: &std::collections::BTreeMap<String, String>) -> String {
  let mut out = String::from("<jdpay>");
  for (key, value) in fields {
    out.push('<');
    out.push_str(key);
    out.push('>');
    out.push_str(&escape(value));
    out.push_str("</");
    out.push_str(key);
    out.push('>');
  }
  out.push_str("</jdpay>");
  out
}

/// Prepend the JD Pay XML declaration to an inner document.
pub fn with_declaration(xml: &str) -> String {
  format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>{xml}")
}

/// Collect the leaf direct children of `root` into a field map.
///
/// Nested elements (such as `<result>` or `<payList>`) are skipped; only
/// direct children without element children are collected.
pub fn fields_from_node(root: &XmlNode) -> std::collections::BTreeMap<String, String> {
  let mut map = std::collections::BTreeMap::new();
  for child in &root.children {
    if child.children.is_empty() {
      map.insert(child.name.clone(), child.text.clone());
    }
  }
  map
}

/// Parse a flat XML document (`<jdpay>` root) into a field map.
///
/// Nested elements are ignored; only direct text children of the root are
/// collected.
pub fn parse_fields(xml: &str) -> Result<std::collections::BTreeMap<String, String>> {
  Ok(fields_from_node(&parse(xml)?))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_nested_document() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
      <jdpay>
        <version>V2.0</version>
        <merchant>22294531</merchant>
        <result><code>000000</code><desc>成功</desc></result>
        <encrypt>ABC</encrypt>
      </jdpay>"#;
    let root = parse(xml).unwrap();
    assert_eq!(root.name, "jdpay");
    assert_eq!(root.child_text("version"), Some("V2.0"));
    assert_eq!(root.child_text("merchant"), Some("22294531"));
    let result = root.child("result").unwrap();
    assert_eq!(result.child_text("code"), Some("000000"));
    assert_eq!(result.child_text("desc"), Some("成功"));
    assert_eq!(root.child_text("encrypt"), Some("ABC"));
  }

  #[test]
  fn resolves_entities_and_cdata() {
    let root = parse("<jdpay><a>x &amp; y &lt; z</a><b><![CDATA[1 < 2]]></b><c/></jdpay>").unwrap();
    assert_eq!(root.child_text("a"), Some("x & y < z"));
    assert_eq!(root.child_text("b"), Some("1 < 2"));
    assert_eq!(root.child_text("c"), Some(""));
  }

  #[test]
  fn serializes_sorted_fields() {
    let mut fields = std::collections::BTreeMap::new();
    fields.insert("version".to_string(), "V2.0".to_string());
    fields.insert("amount".to_string(), "1".to_string());
    fields.insert("note".to_string(), String::new());
    let xml = fields_to_xml(&fields);
    assert_eq!(
      xml,
      "<jdpay><amount>1</amount><note></note><version>V2.0</version></jdpay>"
    );
  }

  #[test]
  fn escapes_special_characters() {
    assert_eq!(
      escape("a & b < c > \"d\" 'e'"),
      "a &amp; b &lt; c &gt; &quot;d&quot; &apos;e&apos;"
    );
  }
}
