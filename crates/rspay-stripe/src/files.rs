//! Stripe Files: upload, retrieve and list files (dispute evidence, report
//! outputs, branding assets, ...).
//!
//! Uploads use `multipart/form-data` against the files host
//! (`https://files.stripe.com/v1/files` by default) with the secret key.
//! Downloaded file contents are fetched with
//! [`crate::StripeClient::download_file`].

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rspay_core::{Error, Result};

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::{ListResponse, StripeFile};

static BOUNDARY_COUNTER: AtomicU64 = AtomicU64::new(0);

fn multipart_boundary() -> String {
  let nanos = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_or(0, |elapsed| elapsed.as_nanos());
  let counter = BOUNDARY_COUNTER.fetch_add(1, Ordering::Relaxed);
  format!("----rspaystripe{nanos:x}{counter:x}")
}

fn sanitize_header_value(value: &str) -> String {
  value
    .chars()
    .filter(|ch| !matches!(ch, '"' | '\r' | '\n'))
    .collect()
}

fn push_text_field(body: &mut Vec<u8>, boundary: &str, name: &str, value: &str) {
  body.extend_from_slice(
    format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").as_bytes(),
  );
}

impl StripeClient {
  /// `POST /v1/files` — upload a file (`multipart/form-data`).
  ///
  /// - `purpose`: file purpose, e.g. `dispute_evidence`, `business_icon`,
  ///   `business_logo`, `identity_document`, `finance_report_run`.
  /// - `filename`: filename shown in the Stripe Dashboard.
  /// - `content`: raw file bytes.
  /// - `mime_type`: optional MIME type (defaults to
  ///   `application/octet-stream`).
  /// - `idempotency_key`: optional `Idempotency-Key` header.
  pub async fn create_file(
    &self,
    purpose: &str,
    filename: &str,
    content: &[u8],
    mime_type: Option<&str>,
    idempotency_key: Option<&str>,
  ) -> Result<StripeFile> {
    require_non_empty(purpose, "purpose")?;
    require_non_empty(filename, "filename")?;
    if content.is_empty() {
      return Err(Error::invalid_param("file content must not be empty"));
    }
    let boundary = multipart_boundary();
    let mut body = Vec::with_capacity(content.len() + 512);
    push_text_field(&mut body, &boundary, "purpose", purpose.trim());
    let safe_name = sanitize_header_value(filename.trim());
    let content_type = mime_type
      .map(str::trim)
      .filter(|value| !value.is_empty())
      .unwrap_or("application/octet-stream");
    body.extend_from_slice(
      format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{safe_name}\"\r\nContent-Type: {content_type}\r\n\r\n"
      )
      .as_bytes(),
    );
    body.extend_from_slice(content);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let header = format!("multipart/form-data; boundary={boundary}");
    let url = format!(
      "{}/v1/files",
      self.config().files_base_url_value().trim_end_matches('/')
    );
    let (status, response) = self
      .send_raw(
        reqwest::Method::POST,
        &url,
        Some(body),
        Some(&header),
        idempotency_key,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/files/{id}` — retrieve a file's metadata.
  pub async fn retrieve_file(&self, id: &str) -> Result<StripeFile> {
    require_non_empty(id, "file id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/files/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/files` — list files, optionally filtered by purpose.
  pub async fn list_files(
    &self,
    purpose: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<StripeFile>> {
    let mut params = Vec::new();
    if let Some(purpose) = purpose.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("purpose", purpose.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/files", &params).await
  }
}
