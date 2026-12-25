//! WeChat Pay API v3 fapiao (电子发票) APIs.
//!
//! - Card template: `POST /v3/new-tax-control-fapiao/card-template`
//! - Merchant development config: `PATCH` / `GET
//!   /v3/new-tax-control-fapiao/merchant/development-config`
//! - Merchant base info / tax codes
//! - User title URL / user title
//! - Fapiao query / create / reverse / file URL / upload file / insert card

use rspay_core::{Error, Result};
use serde_json::{Value, json};

use crate::client::WechatClient;
use crate::models::{
  InvoiceCardTemplateResponse, InvoiceFileUrlResponse, InvoiceMerchantBaseInfo, InvoiceMerchantDevConfig,
  InvoiceMerchantTaxCodesResponse, InvoiceQueryResponse, InvoiceUploadFileResponse, InvoiceUserTitleResponse,
  InvoiceUserTitleUrlResponse,
};

impl WechatClient {
  /// `POST /v3/new-tax-control-fapiao/card-template` — create an e-fapiao card
  /// template.
  pub async fn invoice_card_template_create(&self, body: Value) -> Result<InvoiceCardTemplateResponse> {
    validate_invoice_body(&body, &["card_appid", "card_template_information"])?;
    let value = self
      .post("/v3/new-tax-control-fapiao/card-template", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PATCH /v3/new-tax-control-fapiao/merchant/development-config` — configure
  /// the merchant development options.
  pub async fn invoice_merchant_dev_config(&self, body: Value) -> Result<InvoiceMerchantDevConfig> {
    let value = self
      .patch("/v3/new-tax-control-fapiao/merchant/development-config", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/new-tax-control-fapiao/merchant/development-config` — query the
  /// merchant development options.
  pub async fn invoice_merchant_dev_config_query(&self) -> Result<InvoiceMerchantDevConfig> {
    let value = self
      .get("/v3/new-tax-control-fapiao/merchant/development-config")
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/new-tax-control-fapiao/fapiao-applications/{fapiao_apply_id}` —
  /// query an e-fapiao application.
  pub async fn invoice_query(
    &self,
    fapiao_apply_id: &str,
    query: &[(&str, &str)],
  ) -> Result<InvoiceQueryResponse> {
    require_non_empty(fapiao_apply_id, "fapiao_apply_id")?;
    let path = with_query(
      &format!("/v3/new-tax-control-fapiao/fapiao-applications/{fapiao_apply_id}"),
      query,
    );
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/new-tax-control-fapiao/user-title/title-url` — get the link for
  /// the user to fill in the invoice title.
  pub async fn invoice_user_title_url(&self, query: &[(&str, &str)]) -> Result<InvoiceUserTitleUrlResponse> {
    let path = with_query("/v3/new-tax-control-fapiao/user-title/title-url", query);
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/new-tax-control-fapiao/user-title` — get the invoice title filled
  /// in by the user.
  pub async fn invoice_user_title(&self, query: &[(&str, &str)]) -> Result<InvoiceUserTitleResponse> {
    let path = with_query("/v3/new-tax-control-fapiao/user-title", query);
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/new-tax-control-fapiao/merchant/base-information` — get the
  /// merchant's fapiao base information.
  pub async fn invoice_merchant_base_info(&self) -> Result<InvoiceMerchantBaseInfo> {
    let value = self
      .get("/v3/new-tax-control-fapiao/merchant/base-information")
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/new-tax-control-fapiao/merchant/tax-codes` — list the tax codes
  /// the merchant can issue.
  pub async fn invoice_merchant_tax_codes(
    &self,
    query: &[(&str, &str)],
  ) -> Result<InvoiceMerchantTaxCodesResponse> {
    let path = with_query("/v3/new-tax-control-fapiao/merchant/tax-codes", query);
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/new-tax-control-fapiao/fapiao-applications` — issue an
  /// e-fapiao (returns `202 Accepted`).
  pub async fn invoice_create(&self, body: Value) -> Result<()> {
    validate_invoice_body(
      &body,
      &[
        "scene",
        "fapiao_apply_id",
        "buyer_information",
        "fapiao_information",
      ],
    )?;
    self
      .post_accepted("/v3/new-tax-control-fapiao/fapiao-applications", body)
      .await
  }

  /// `POST /v3/new-tax-control-fapiao/fapiao-applications/{fapiao_apply_id}/reverse`
  /// — reverse (冲红) an e-fapiao.
  pub async fn invoice_reverse(&self, fapiao_apply_id: &str, body: Value) -> Result<()> {
    require_non_empty(fapiao_apply_id, "fapiao_apply_id")?;
    validate_invoice_body(&body, &["reverse_reason"])?;
    self
      .post_accepted(
        &format!("/v3/new-tax-control-fapiao/fapiao-applications/{fapiao_apply_id}/reverse"),
        body,
      )
      .await
  }

  /// `GET /v3/new-tax-control-fapiao/fapiao-applications/{fapiao_apply_id}/fapiao-files`
  /// — get fapiao file download information.
  pub async fn invoice_file_url(
    &self,
    fapiao_apply_id: &str,
    query: &[(&str, &str)],
  ) -> Result<InvoiceFileUrlResponse> {
    require_non_empty(fapiao_apply_id, "fapiao_apply_id")?;
    let path = with_query(
      &format!("/v3/new-tax-control-fapiao/fapiao-applications/{fapiao_apply_id}/fapiao-files"),
      query,
    );
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/new-tax-control-fapiao/fapiao-applications/upload-fapiao-file` —
  /// upload an e-fapiao file (multipart).
  ///
  /// `digest_algorithm` is e.g. `SHA1`, `digest` is the lowercase hex digest of
  /// the file.
  pub async fn invoice_upload_file(
    &self,
    sub_mchid: Option<&str>,
    file_type: &str,
    digest_algorithm: &str,
    digest: &str,
    file_name: &str,
    file_bytes: &[u8],
  ) -> Result<InvoiceUploadFileResponse> {
    require_non_empty(file_type, "file_type")?;
    require_non_empty(digest_algorithm, "digest_algorithm")?;
    require_non_empty(digest, "digest")?;
    require_non_empty(file_name, "file_name")?;
    if file_bytes.is_empty() {
      return Err(Error::invalid_param("file_bytes must not be empty"));
    }
    let mut meta = json!({
      "file_type": file_type,
      "digest_alogrithm": digest_algorithm,
      "digest": digest,
    });
    if let Some(sub_mchid) = sub_mchid.filter(|value| !value.trim().is_empty()) {
      meta["sub_mchid"] = json!(sub_mchid);
    }
    let value = self
      .post_multipart(
        "/v3/new-tax-control-fapiao/fapiao-applications/upload-fapiao-file",
        &meta,
        file_name,
        "application/pdf",
        file_bytes,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/new-tax-control-fapiao/fapiao-applications/{fapiao_apply_id}/insert-cards`
  /// — insert an e-fapiao into the user's WeChat card wallet.
  pub async fn invoice_insert_card(&self, fapiao_apply_id: &str, body: Value) -> Result<()> {
    require_non_empty(fapiao_apply_id, "fapiao_apply_id")?;
    validate_invoice_body(&body, &["scene", "buyer_information", "fapiao_card_information"])?;
    self
      .post_accepted(
        &format!("/v3/new-tax-control-fapiao/fapiao-applications/{fapiao_apply_id}/insert-cards"),
        body,
      )
      .await
  }
}

fn require_non_empty(value: &str, name: &str) -> Result<()> {
  if value.trim().is_empty() {
    return Err(Error::invalid_param(format!("{name} must not be empty")));
  }
  Ok(())
}

fn validate_invoice_body(body: &Value, required: &[&str]) -> Result<()> {
  let Some(map) = body.as_object() else {
    return Err(Error::invalid_param("request body must be a JSON object"));
  };
  for key in required {
    match map.get(*key) {
      None | Some(Value::Null) => {
        return Err(Error::invalid_param(format!("{key} must not be empty")));
      }
      Some(Value::String(value)) if value.trim().is_empty() => {
        return Err(Error::invalid_param(format!("{key} must not be empty")));
      }
      Some(Value::Array(values)) if values.is_empty() => {
        return Err(Error::invalid_param(format!("{key} must not be empty")));
      }
      _ => {}
    }
  }
  Ok(())
}

/// Append URL-encoded query parameters to `path`.
fn with_query(path: &str, query: &[(&str, &str)]) -> String {
  if query.is_empty() {
    return path.to_string();
  }
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (key, value) in query {
    serializer.append_pair(key, value);
  }
  format!("{path}?{}", serializer.finish())
}
