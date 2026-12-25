//! JD Pay signing, XML normalization and signature verification.
//!
//! JD Pay V2.0 has two signing styles:
//!
//! - **XML API**: the compact inner XML document
//!   (`<?xml version="1.0" encoding="UTF-8"?><jdpay>...</jdpay>`, fields sorted)
//!   is hashed with SHA-256 and the lowercase hex digest is RSA-encrypted with
//!   the merchant private key (raw PKCS#1 v1.5, no `DigestInfo` prefix).
//! - **PC / H5 form**: sorted non-empty `k=v` pairs joined by `&` (excluding
//!   `sign`) are hashed the same way and signed.
//!
//! Verification decrypts the base64 signature with the JD Pay platform public
//! key and compares the recovered hex digest with the SHA-256 of the XML
//! (or form string) without the `<sign>` element.

use std::collections::BTreeMap;

use rspay_core::crypto::{RsaSigner, RsaVerifier};
use rspay_core::{Error, Result};

use crate::crypto;
use crate::xml;

/// Build the canonical form signing string: sorted non-empty `k=v` pairs
/// joined by `&`, excluding `sign`.
pub fn form_sign_string(fields: &BTreeMap<String, String>) -> String {
  fields
    .iter()
    .filter(|(key, value)| key.as_str() != "sign" && !value.is_empty())
    .map(|(key, value)| format!("{key}={value}"))
    .collect::<Vec<_>>()
    .join("&")
}

/// Sign a PC / H5 form field map.
pub fn sign_form(signer: &RsaSigner, fields: &BTreeMap<String, String>) -> Result<String> {
  let content = form_sign_string(fields);
  crypto::sign(signer, content.as_bytes())
}

/// Build the compact inner XML document used for XML API signing.
///
/// Fields are serialized in sorted order inside `<jdpay>`, preceded by the
/// XML declaration. Empty values are omitted.
pub fn compact_xml(fields: &BTreeMap<String, String>) -> String {
  let filtered: BTreeMap<String, String> = fields
    .iter()
    .filter(|(key, value)| key.as_str() != "sign" && !value.is_empty())
    .map(|(key, value)| (key.clone(), value.clone()))
    .collect();
  xml::with_declaration(&xml::fields_to_xml(&filtered))
}

/// Sign a JD Pay XML API field map.
pub fn sign_xml(signer: &RsaSigner, fields: &BTreeMap<String, String>) -> Result<String> {
  let content = compact_xml(fields);
  crypto::sign(signer, content.as_bytes())
}

/// Insert `<sign>...</sign>` before the closing `</jdpay>` tag.
pub fn insert_sign(xml: &str, signature: &str) -> Result<String> {
  let end = xml
    .rfind("</jdpay>")
    .ok_or_else(|| Error::UnexpectedResponse("JD Pay XML missing </jdpay>".to_string()))?;
  let mut out = String::with_capacity(xml.len() + signature.len() + 15);
  out.push_str(&xml[..end]);
  out.push_str("<sign>");
  out.push_str(signature);
  out.push_str("</sign>");
  out.push_str(&xml[end..]);
  Ok(out)
}

/// Remove the `<sign>...</sign>` element from an XML document and return the
/// remaining XML plus the signature value.
pub fn split_sign(xml: &str) -> Option<(String, String)> {
  let start = xml.find("<sign>")?;
  let end = xml.rfind("</sign>")?;
  if end < start + 6 {
    return None;
  }
  let signature = xml[start + 6..end].to_string();
  let mut without = String::with_capacity(xml.len() - (end + 7 - start));
  without.push_str(&xml[..start]);
  without.push_str(&xml[end + 7..]);
  Some((without, signature))
}

/// Normalize an XML document the same way the reference JD Pay SDK does before
/// verifying a signature: ensure the XML declaration, drop `\r`, `\n` and `\t`,
/// and collapse whitespace between tags.
pub fn normalize_xml(xml: &str) -> String {
  let trimmed = xml.trim();
  let with_decl = if trimmed.starts_with("<?xml") {
    trimmed.to_string()
  } else {
    xml::with_declaration(trimmed)
  };
  let compact: String = with_decl
    .chars()
    .filter(|ch| !matches!(ch, '\r' | '\n' | '\t'))
    .collect();
  collapse_between_tags(&compact)
}

fn collapse_between_tags(input: &str) -> String {
  let mut out = String::with_capacity(input.len());
  let mut chars = input.chars().peekable();
  while let Some(ch) = chars.next() {
    if ch == '>' {
      out.push('>');
      // Look ahead: if only whitespace follows until '<', drop it.
      let mut skipped = String::new();
      while let Some(&next) = chars.peek() {
        if next.is_whitespace() {
          skipped.push(next);
          chars.next();
        } else {
          break;
        }
      }
      if chars.peek() == Some(&'<') {
        // Drop inter-tag whitespace.
      } else {
        out.push_str(&skipped);
      }
    } else {
      out.push(ch);
    }
  }
  out
}

/// Verify the `<sign>` element of an inner XML document and return the parsed
/// root node.
///
/// JD Pay signs the compact XML document (with declaration, without `<sign>`).
/// Depending on the gateway / SDK version the decrypted text may be pretty
/// printed or use a `" ?>"` declaration variant, so verification tries the
/// exact text first and then normalized variants.
pub fn verify_xml(verifier: &RsaVerifier, xml: &str) -> Result<xml::XmlNode> {
  let (without_sign, signature) = split_sign(xml)
    .or_else(|| {
      let normalized = normalize_xml(xml);
      split_sign(&normalized)
    })
    .ok_or_else(|| Error::signature("JD Pay XML missing <sign> element".to_string()))?;
  let normalized = normalize_xml(&without_sign);
  let spaced_decl = normalized.replacen("?>", " ?>", 1);
  let candidates = [without_sign.as_str(), normalized.as_str(), spaced_decl.as_str()];
  let mut last_err = Error::signature("JD Pay XML signature mismatch".to_string());
  for candidate in candidates {
    match crypto::verify(verifier, candidate.as_bytes(), &signature) {
      Ok(()) => return xml::parse(candidate),
      Err(err) => last_err = err,
    }
  }
  Err(last_err)
}

/// Verify a PC / H5 form field map signature.
pub fn verify_form(verifier: &RsaVerifier, fields: &BTreeMap<String, String>) -> Result<()> {
  let signature = fields
    .get("sign")
    .cloned()
    .filter(|s| !s.is_empty())
    .ok_or_else(|| Error::signature("JD Pay form missing sign field".to_string()))?;
  let content = form_sign_string(fields);
  crypto::verify(verifier, content.as_bytes(), &signature)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn form_sign_string_sorts_and_skips_empty() {
    let mut fields = BTreeMap::new();
    fields.insert("tradeNum".into(), "ORDER_1".into());
    fields.insert("amount".into(), "1".into());
    fields.insert("empty".into(), String::new());
    fields.insert("sign".into(), "IGNORED".into());
    assert_eq!(form_sign_string(&fields), "amount=1&tradeNum=ORDER_1");
  }

  #[test]
  fn compact_xml_is_sorted_and_omits_empty() {
    let mut fields = BTreeMap::new();
    fields.insert("version".into(), "V2.0".into());
    fields.insert("merchant".into(), "22294531".into());
    fields.insert("note".into(), String::new());
    assert_eq!(
      compact_xml(&fields),
      "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><merchant>22294531</merchant><version>V2.0</version></jdpay>"
    );
  }

  #[test]
  fn normalize_collapses_pretty_printed_xml() {
    let xml =
      "<?xml version=\"1.0\" encoding=\"UTF-8\" ?>\n  <jdpay>\n    <version>V2.0</version>\n  </jdpay>\n";
    assert_eq!(
      normalize_xml(xml),
      "<?xml version=\"1.0\" encoding=\"UTF-8\" ?><jdpay><version>V2.0</version></jdpay>"
    );
  }

  #[test]
  fn normalize_adds_missing_declaration() {
    assert_eq!(
      normalize_xml("<jdpay><a>1</a></jdpay>"),
      "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><a>1</a></jdpay>"
    );
  }

  #[test]
  fn form_signature_matches_reference_vector() {
    // Ruby jdpay gem `test/jd_pay/service_test.rb` `test_pc_pay`.
    let signer = RsaSigner::from_pem(include_str!("../tests/fixtures/reference_private.pem")).unwrap();
    let mut fields = BTreeMap::new();
    for (key, value) in [
      ("version", "V2.0"),
      ("merchant", "22294531"),
      ("tradeTime", "20170718101010"),
      ("currency", "CNY"),
      ("tradeNum", "12345678"),
      ("tradeName", "测试商品"),
      ("amount", "1"),
      ("orderType", "0"),
      ("notifyUrl", "http://making.dev/notify"),
      ("callbackUrl", "http://frontend.com/return"),
      ("userId", "0000001"),
    ] {
      fields.insert(key.to_string(), value.to_string());
    }
    let signature = sign_form(&signer, &fields).unwrap();
    assert_eq!(
      signature,
      "di/QyXcBJGY/Avb8ilTEUsCxto6F5fbjX4mvGt0a0J2XD1dTJ8sPidfTHofagsgz9H/CP3FC6Hqca49woS7o8vkn4oPfA+coHfxBnm4QtBcvdeQjW3fKq2IKbtGG7UGNGXEJc9Gk7BnXNnuvnbEc5FVFcvbqirdNi+7opO9jmaM="
    );
    fields.insert("sign".to_string(), signature);
    // The merchant signs with its private key, so verify with the matching public key.
    let verifier = signer.verifier();
    verify_form(&verifier, &fields).unwrap();
    fields.insert("amount".to_string(), "2".to_string());
    assert!(verify_form(&verifier, &fields).is_err());
  }

  #[test]
  fn split_sign_removes_sign_element() {
    let xml = "<jdpay><a>1</a><sign>ABC</sign></jdpay>";
    let (without, sign) = split_sign(xml).unwrap();
    assert_eq!(sign, "ABC");
    assert_eq!(without, "<jdpay><a>1</a></jdpay>");
  }
}
