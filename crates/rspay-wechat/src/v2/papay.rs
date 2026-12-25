//! WeChat Pay v2 papay (代扣 / 签约) APIs.
//!
//! - `GET /papay/entrustweb` — service-account pure contract signing URL (MD5)
//! - `POST /papay/preentrustweb` — App pure contract pre-signing
//! - `GET /papay/h5entrustweb` — H5 pure contract signing (HMAC-SHA256)
//! - `POST /pay/contractorder` — contract signing during payment
//! - `POST /pay/pappayapply` — apply a deduction under a contract
//! - `POST /papay/deletecontract` — terminate a contract
//! - `POST /papay/querycontract` — query a contract

use std::collections::BTreeMap;

use rspay_core::{Error, Result};
use serde_json::Value;

use crate::v2::client::{RequestOptions, WechatV2Client, endpoints};
use crate::v2::models::{
  EntrustAppPreResponse, EntrustApplyPayRequest, EntrustApplyPayResponse, EntrustDeleteRequest,
  EntrustDeleteResponse, EntrustH5Response, EntrustPayingRequest, EntrustPayingResponse, EntrustQueryRequest,
  EntrustQueryResponse, EntrustRequest,
};
use crate::v2::sign::{SignType, sign_params};

impl WechatV2Client {
  /// `GET /papay/entrustweb` — build the service-account pure contract signing
  /// URL.
  ///
  /// The returned URL carries the signed query string and can be opened in
  /// WeChat's in-app browser to let the user sign the contract.
  pub fn entrust_public_url(&self, request: &EntrustRequest) -> Result<String> {
    validate_entrust(request)?;
    let mut map = entrust_fields(request)?;
    map
      .entry("appid".to_string())
      .or_insert_with(|| self.config.app_id.clone());
    map
      .entry("mch_id".to_string())
      .or_insert_with(|| self.config.mch_id.clone());
    let sign = sign_params(&map, SignType::Md5, &self.config.api_key)?;
    map.insert("sign".to_string(), sign);
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    for (key, value) in &map {
      serializer.append_pair(key, value);
    }
    Ok(format!(
      "{}{}?{}",
      self.config.base_url,
      endpoints::ENTRUST_PUBLIC,
      serializer.finish()
    ))
  }

  /// `POST /papay/preentrustweb` — App pure contract pre-signing; returns a
  /// `pre_entrustweb_id` valid for 10 minutes.
  pub async fn entrust_app_pre(&self, request: &EntrustRequest) -> Result<EntrustAppPreResponse> {
    validate_entrust(request)?;
    let fields = entrust_fields(request)?;
    self
      .call(
        endpoints::ENTRUST_APP_PRE,
        Value::Object(fields.into_iter().map(|(k, v)| (k, Value::String(v))).collect()),
        RequestOptions::default().no_nonce_str(),
      )
      .await
  }

  /// `GET /papay/h5entrustweb` — H5 pure contract signing; returns the H5
  /// signing redirect URL.
  ///
  /// This endpoint uses HMAC-SHA256 signing and does not carry `nonce_str`.
  pub async fn entrust_h5(&self, request: &EntrustRequest) -> Result<EntrustH5Response> {
    validate_entrust(request)?;
    if request.clientip.as_deref().is_none_or(|s| s.trim().is_empty()) {
      return Err(Error::invalid_param(
        "clientip must not be empty for H5 pure signing",
      ));
    }
    let mut map = entrust_fields(request)?;
    map
      .entry("appid".to_string())
      .or_insert_with(|| self.config.app_id.clone());
    map
      .entry("mch_id".to_string())
      .or_insert_with(|| self.config.mch_id.clone());
    map.insert("sign_type".to_string(), SignType::HmacSha256.as_str().to_string());
    let sign = sign_params(&map, SignType::HmacSha256, &self.config.api_key)?;
    map.insert("sign".to_string(), sign);
    let parsed = self
      .send_get_xml(
        &self.config.base_url,
        endpoints::ENTRUST_H5,
        &map,
        SignType::HmacSha256,
      )
      .await?;
    Ok(serde_json::from_value(serde_json::to_value(&parsed)?)?)
  }

  /// `POST /pay/contractorder` — create an order and sign a contract at the
  /// same time.
  pub async fn entrust_paying(&self, request: &EntrustPayingRequest) -> Result<EntrustPayingResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.body.trim().is_empty() {
      return Err(Error::invalid_param("body must not be empty"));
    }
    if request.total_fee <= 0 {
      return Err(Error::invalid_param("total_fee must be positive"));
    }
    if request.trade_type.trim().is_empty() {
      return Err(Error::invalid_param("trade_type must not be empty"));
    }
    if request.plan_id.trim().is_empty()
      || request.contract_code.trim().is_empty()
      || request.request_serial.trim().is_empty()
      || request.contract_display_account.trim().is_empty()
    {
      return Err(Error::invalid_param(
        "plan_id, contract_code, request_serial and contract_display_account must not be empty",
      ));
    }
    if request.notify_url.trim().is_empty() || request.contract_notify_url.trim().is_empty() {
      return Err(Error::invalid_param(
        "notify_url and contract_notify_url must not be empty",
      ));
    }
    if request.contract_mchid.trim().is_empty() || request.contract_appid.trim().is_empty() {
      return Err(Error::invalid_param(
        "contract_mchid and contract_appid must not be empty",
      ));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(endpoints::ENTRUST_PAYING, fields, RequestOptions::default())
      .await
  }

  /// `POST /pay/pappayapply` — apply a deduction under a signed contract.
  pub async fn entrust_apply_pay(&self, request: &EntrustApplyPayRequest) -> Result<EntrustApplyPayResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.body.trim().is_empty() {
      return Err(Error::invalid_param("body must not be empty"));
    }
    if request.total_fee <= 0 {
      return Err(Error::invalid_param("total_fee must be positive"));
    }
    if request.notify_url.trim().is_empty() {
      return Err(Error::invalid_param("notify_url must not be empty"));
    }
    if request.trade_type.trim().is_empty() {
      return Err(Error::invalid_param("trade_type must not be empty"));
    }
    if request.contract_id.trim().is_empty() {
      return Err(Error::invalid_param("contract_id must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(endpoints::ENTRUST_APPLY_PAY, fields, RequestOptions::default())
      .await
  }

  /// `POST /papay/deletecontract` — terminate a contract.
  pub async fn entrust_delete(&self, request: &EntrustDeleteRequest) -> Result<EntrustDeleteResponse> {
    if request.contract_id.is_none() && request.contract_code.is_none() {
      return Err(Error::invalid_param(
        "contract_id and contract_code must not both be empty",
      ));
    }
    if request.contract_id.is_none() && request.plan_id.is_none() {
      return Err(Error::invalid_param(
        "plan_id is required when terminating by contract_code",
      ));
    }
    if request.contract_termination_remark.trim().is_empty() {
      return Err(Error::invalid_param(
        "contract_termination_remark must not be empty",
      ));
    }
    if request.version.trim().is_empty() {
      return Err(Error::invalid_param("version must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::ENTRUST_DELETE,
        fields,
        RequestOptions::default().no_nonce_str(),
      )
      .await
  }

  /// `POST /papay/querycontract` — query a contract by `contract_id` or
  /// `plan_id` + `contract_code`.
  pub async fn entrust_query(&self, request: &EntrustQueryRequest) -> Result<EntrustQueryResponse> {
    if request.contract_id.is_none() && request.contract_code.is_none() {
      return Err(Error::invalid_param(
        "contract_id and contract_code must not both be empty",
      ));
    }
    if request.contract_id.is_none() && request.plan_id.is_none() {
      return Err(Error::invalid_param(
        "plan_id is required when querying by contract_code",
      ));
    }
    if request.version.trim().is_empty() {
      return Err(Error::invalid_param("version must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::ENTRUST_QUERY,
        fields,
        RequestOptions::default().no_nonce_str(),
      )
      .await
  }
}

fn validate_entrust(request: &EntrustRequest) -> Result<()> {
  if request.plan_id.trim().is_empty() {
    return Err(Error::invalid_param("plan_id must not be empty"));
  }
  if request.contract_code.trim().is_empty() {
    return Err(Error::invalid_param("contract_code must not be empty"));
  }
  if request.request_serial.trim().is_empty() {
    return Err(Error::invalid_param("request_serial must not be empty"));
  }
  if request.contract_display_account.trim().is_empty() {
    return Err(Error::invalid_param("contract_display_account must not be empty"));
  }
  if request.notify_url.trim().is_empty() {
    return Err(Error::invalid_param("notify_url must not be empty"));
  }
  if request.version.trim().is_empty() {
    return Err(Error::invalid_param("version must not be empty"));
  }
  if request.timestamp <= 0 {
    return Err(Error::invalid_param("timestamp must be positive"));
  }
  Ok(())
}

/// Convert an [`EntrustRequest`] into the flat signing/XML field map.
fn entrust_fields(request: &EntrustRequest) -> Result<BTreeMap<String, String>> {
  let value = serde_json::to_value(request)?;
  Ok(crate::v2::client::value_to_fields(&value))
}
