//! PayPal Invoicing v2 APIs.
//!
//! - Invoices: generate number / list / create / detail / update / delete /
//!   cancel / send / remind / search / generate QR code
//! - Payments: record / delete external payment
//! - Refunds: record / delete external refund
//! - Templates: list / create / detail / update / delete

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use rspay_core::{Error, Result};
use serde_json::Value;

use crate::client::{PaypalClient, with_query};
use crate::models::{
  Invoice, InvoiceList, InvoiceNumber, InvoicePayment, InvoiceQrCode, InvoiceRefund, InvoiceSend,
  InvoiceTemplate, InvoiceTemplateList,
};

impl PaypalClient {
  // ------------------------------------------------------------------
  // Invoice numbers
  // ------------------------------------------------------------------

  /// `POST /v2/invoicing/generate-next-invoice-number` — generate the next
  /// invoice number.
  ///
  /// With `fetch_id = false` the response carries `invoice_number`; with
  /// `fetch_id = true` it carries `invoice_id`.
  pub async fn generate_invoice_number(&self, fetch_id: bool) -> Result<InvoiceNumber> {
    let value = self
      .post_json(
        "/v2/invoicing/generate-next-invoice-number",
        serde_json::json!({ "fetch_id": fetch_id }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Invoices
  // ------------------------------------------------------------------

  /// `GET /v2/invoicing/invoices` — list invoices.
  ///
  /// Supports `page`, `page_size`, `total_required`, `fields` and `status`
  /// query parameters.
  pub async fn list_invoices(&self, query: &[(&str, &str)]) -> Result<InvoiceList> {
    let path = with_query("/v2/invoicing/invoices", query);
    let value = self.get_json(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v2/invoicing/invoices` — create a draft invoice.
  ///
  /// Sends `Prefer: return=representation` so PayPal includes the created
  /// invoice in the response.
  pub async fn create_invoice(&self, body: Value) -> Result<Invoice> {
    let (_, value) = self
      .send(
        reqwest::Method::POST,
        "/v2/invoicing/invoices",
        Some(body),
        &[("prefer", "return=representation")],
        &[200, 201],
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v2/invoicing/invoices/{id}` — show invoice details.
  pub async fn invoice_detail(&self, invoice_id: &str) -> Result<Invoice> {
    if invoice_id.trim().is_empty() {
      return Err(Error::invalid_param("invoice_id must not be empty"));
    }
    let value = self
      .get_json(&format!("/v2/invoicing/invoices/{invoice_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PUT /v2/invoicing/invoices/{id}` — fully update an invoice.
  ///
  /// `send_to_invoicer` / `send_to_recipient` map to the `send_to_invoicer`
  /// and `send_to_recipient` query flags.
  pub async fn update_invoice(
    &self,
    invoice_id: &str,
    body: Value,
    send_to_invoicer: bool,
    send_to_recipient: bool,
  ) -> Result<Invoice> {
    if invoice_id.trim().is_empty() {
      return Err(Error::invalid_param("invoice_id must not be empty"));
    }
    let mut query = Vec::new();
    if send_to_invoicer {
      query.push(("send_to_invoicer", "true"));
    }
    if send_to_recipient {
      query.push(("send_to_recipient", "true"));
    }
    let path = with_query(&format!("/v2/invoicing/invoices/{invoice_id}"), &query);
    let value = self.put_json(&path, body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `DELETE /v2/invoicing/invoices/{id}` — delete an invoice.
  pub async fn delete_invoice(&self, invoice_id: &str) -> Result<()> {
    if invoice_id.trim().is_empty() {
      return Err(Error::invalid_param("invoice_id must not be empty"));
    }
    self
      .delete_no_content(&format!("/v2/invoicing/invoices/{invoice_id}"))
      .await
  }

  /// `POST /v2/invoicing/invoices/{id}/cancel` — cancel a sent invoice.
  pub async fn cancel_invoice(&self, invoice_id: &str, body: Value) -> Result<()> {
    if invoice_id.trim().is_empty() {
      return Err(Error::invalid_param("invoice_id must not be empty"));
    }
    self
      .post_no_content(&format!("/v2/invoicing/invoices/{invoice_id}/cancel"), Some(body))
      .await
  }

  /// `POST /v2/invoicing/invoices/{id}/generate-qr-code` — generate a QR code
  /// for an invoice.
  ///
  /// PayPal returns a `multipart/form-data` response with the PNG in the
  /// `image` part; the bytes are extracted and base64-encoded.
  pub async fn generate_invoice_qr_code(&self, invoice_id: &str, body: Value) -> Result<InvoiceQrCode> {
    if invoice_id.trim().is_empty() {
      return Err(Error::invalid_param("invoice_id must not be empty"));
    }
    let response = self
      .send_raw(
        reqwest::Method::POST,
        &format!("/v2/invoicing/invoices/{invoice_id}/generate-qr-code"),
        Some(body),
        &[("accept", "multipart/form-data")],
        &[200],
      )
      .await?;
    let content_type = response.header("content-type").unwrap_or_default();
    let image = parse_image_multipart(content_type, &response.body)?;
    let base64 = BASE64.encode(&image);
    Ok(InvoiceQrCode { image, base64 })
  }

  /// `POST /v2/invoicing/invoices/{id}/send` — send an invoice to the
  /// recipient.
  ///
  /// PayPal responds with `202 Accepted`.
  pub async fn send_invoice(&self, invoice_id: &str, body: Value) -> Result<InvoiceSend> {
    if invoice_id.trim().is_empty() {
      return Err(Error::invalid_param("invoice_id must not be empty"));
    }
    let (_, value) = self
      .send(
        reqwest::Method::POST,
        &format!("/v2/invoicing/invoices/{invoice_id}/send"),
        Some(body),
        &[],
        &[202],
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v2/invoicing/invoices/{id}/remind` — send a payment reminder for
  /// an invoice.
  pub async fn remind_invoice(&self, invoice_id: &str, body: Value) -> Result<()> {
    if invoice_id.trim().is_empty() {
      return Err(Error::invalid_param("invoice_id must not be empty"));
    }
    self
      .post_no_content(&format!("/v2/invoicing/invoices/{invoice_id}/remind"), Some(body))
      .await
  }

  /// `POST /v2/invoicing/search-invoices` — search for invoices.
  ///
  /// Supports `page`, `page_size`, `total_required` query parameters.
  pub async fn search_invoices(&self, query: &[(&str, &str)], body: Value) -> Result<InvoiceList> {
    let path = with_query("/v2/invoicing/search-invoices", query);
    let value = self.post_json(&path, body).await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Invoice payments and refunds
  // ------------------------------------------------------------------

  /// `POST /v2/invoicing/invoices/{id}/payments` — record an external payment
  /// for an invoice.
  pub async fn record_invoice_payment(&self, invoice_id: &str, body: Value) -> Result<InvoicePayment> {
    if invoice_id.trim().is_empty() {
      return Err(Error::invalid_param("invoice_id must not be empty"));
    }
    let value = self
      .post_json(&format!("/v2/invoicing/invoices/{invoice_id}/payments"), body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `DELETE /v2/invoicing/invoices/{id}/payments/{transaction_id}` — delete
  /// an external payment record.
  pub async fn delete_invoice_payment(&self, invoice_id: &str, transaction_id: &str) -> Result<()> {
    if invoice_id.trim().is_empty() || transaction_id.trim().is_empty() {
      return Err(Error::invalid_param(
        "invoice_id and transaction_id must not be empty",
      ));
    }
    self
      .delete_no_content(&format!(
        "/v2/invoicing/invoices/{invoice_id}/payments/{transaction_id}"
      ))
      .await
  }

  /// `POST /v2/invoicing/invoices/{id}/refunds` — record an external refund
  /// for an invoice.
  pub async fn record_invoice_refund(&self, invoice_id: &str, body: Value) -> Result<InvoiceRefund> {
    if invoice_id.trim().is_empty() {
      return Err(Error::invalid_param("invoice_id must not be empty"));
    }
    let value = self
      .post_json(&format!("/v2/invoicing/invoices/{invoice_id}/refunds"), body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `DELETE /v2/invoicing/invoices/{id}/refunds/{transaction_id}` — delete an
  /// external refund record.
  pub async fn delete_invoice_refund(&self, invoice_id: &str, transaction_id: &str) -> Result<()> {
    if invoice_id.trim().is_empty() || transaction_id.trim().is_empty() {
      return Err(Error::invalid_param(
        "invoice_id and transaction_id must not be empty",
      ));
    }
    self
      .delete_no_content(&format!(
        "/v2/invoicing/invoices/{invoice_id}/refunds/{transaction_id}"
      ))
      .await
  }

  // ------------------------------------------------------------------
  // Invoice templates
  // ------------------------------------------------------------------

  /// `GET /v2/invoicing/templates` — list invoice templates.
  ///
  /// Supports the `fields` and `page_size` query parameters.
  pub async fn list_invoice_templates(&self, query: &[(&str, &str)]) -> Result<InvoiceTemplateList> {
    let path = with_query("/v2/invoicing/templates", query);
    let value = self.get_json(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v2/invoicing/templates` — create an invoice template.
  pub async fn create_invoice_template(&self, body: Value) -> Result<InvoiceTemplate> {
    let value = self.post_json("/v2/invoicing/templates", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v2/invoicing/templates/{id}` — show invoice template details.
  pub async fn invoice_template_detail(&self, template_id: &str) -> Result<InvoiceTemplate> {
    if template_id.trim().is_empty() {
      return Err(Error::invalid_param("template_id must not be empty"));
    }
    let value = self
      .get_json(&format!("/v2/invoicing/templates/{template_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PUT /v2/invoicing/templates/{id}` — fully update an invoice template.
  pub async fn update_invoice_template(&self, template_id: &str, body: Value) -> Result<InvoiceTemplate> {
    if template_id.trim().is_empty() {
      return Err(Error::invalid_param("template_id must not be empty"));
    }
    let value = self
      .put_json(&format!("/v2/invoicing/templates/{template_id}"), body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `DELETE /v2/invoicing/templates/{id}` — delete an invoice template.
  pub async fn delete_invoice_template(&self, template_id: &str) -> Result<()> {
    if template_id.trim().is_empty() {
      return Err(Error::invalid_param("template_id must not be empty"));
    }
    self
      .delete_no_content(&format!("/v2/invoicing/templates/{template_id}"))
      .await
  }
}

/// Extract the `name="image"` part from a `multipart/form-data` body.
fn parse_image_multipart(content_type: &str, body: &[u8]) -> Result<Vec<u8>> {
  let boundary = content_type
    .split(';')
    .filter_map(|segment| segment.trim().strip_prefix("boundary="))
    .map(|value| value.trim_matches('"'))
    .find(|value| !value.is_empty())
    .ok_or_else(|| {
      Error::UnexpectedResponse(format!(
        "PayPal QR code response missing boundary: {content_type}"
      ))
    })?;
  let delimiter = format!("--{boundary}");
  let delimiter = delimiter.as_bytes();
  let mut rest = body;
  while let Some(start) = find_bytes(rest, delimiter) {
    let after = &rest[start + delimiter.len()..];
    // `--` after the boundary marks the closing delimiter.
    if after.starts_with(b"--") {
      break;
    }
    let after = after.strip_prefix(b"\r\n").unwrap_or(after);
    let Some(headers_end) = find_bytes(after, b"\r\n\r\n") else {
      break;
    };
    let headers = String::from_utf8_lossy(&after[..headers_end]);
    let content = &after[headers_end + 4..];
    let next = find_bytes(content, delimiter).unwrap_or(content.len());
    let mut part = &content[..next];
    // Trim the CRLF that precedes the next boundary.
    if part.ends_with(b"\r\n") {
      part = &part[..part.len() - 2];
    }
    if headers.to_ascii_lowercase().contains("name=\"image\"") {
      return Ok(part.to_vec());
    }
    rest = &content[next..];
  }
  Err(Error::UnexpectedResponse(
    "PayPal QR code multipart response missing image part".to_string(),
  ))
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
  if needle.is_empty() || needle.len() > haystack.len() {
    return None;
  }
  haystack.windows(needle.len()).position(|window| window == needle)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_image_part_from_multipart() {
    let body = b"--BOUND\r\nContent-Disposition: form-data; name=\"image\"; filename=\"qr.png\"\r\nContent-Type: image/png\r\n\r\nPNGDATA\r\n--BOUND--\r\n";
    let image = parse_image_multipart("multipart/form-data; boundary=BOUND", body).unwrap();
    assert_eq!(image, b"PNGDATA");
  }

  #[test]
  fn missing_boundary_is_an_error() {
    assert!(parse_image_multipart("application/json", b"{}").is_err());
  }
}
