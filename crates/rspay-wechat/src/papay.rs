//! WeChat Pay API v3 papay scheduled deduction (委托代扣 / 扣费服务).
//!
//! - Pre-sign: `POST /v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/{mini-program,app,h5,jsapi}`
//! - Contract query / terminate:
//!   `GET /v3/papay/sign/contracts/plan-id/{plan_id}/out-contract-code/{out_contract_code}`,
//!   `POST /v3/papay/sign/contracts/plan-id/{plan_id}/out-contract-code/{out_contract_code}/terminate`
//! - Schedule create / query:
//!   `POST /v3/papay/pay/schedules/contract-id/{contract_id}/schedule`,
//!   `GET /v3/papay/pay/schedules/contract-id/{contract_id}`
//! - Apply deduction: `POST /v3/papay/pay/transactions/apply`

use rspay_core::{Error, Result};
use serde_json::{Value, json};

use crate::client::WechatClient;
use crate::models::{
  PapayApplyRequest, PapayApplyResponse, PapayContract, PapayPreSignAppResponse,
  PapayPreSignMiniProgramResponse, PapayPreSignRedirectResponse, PapayPreSignRequest, PapayScheduleRequest,
  PapayScheduleResponse,
};

impl WechatClient {
  /// `POST /v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/mini-program`
  /// — mini-program pre-sign.
  pub async fn papay_pre_sign_mini_program(
    &self,
    request: &PapayPreSignRequest,
  ) -> Result<PapayPreSignMiniProgramResponse> {
    validate_pre_sign(request, true)?;
    let body = self.pre_sign_body(request);
    let value = self
      .post(
        "/v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/mini-program",
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/jsapi`
  /// — JSAPI pre-sign.
  pub async fn papay_pre_sign_jsapi(
    &self,
    request: &PapayPreSignRequest,
  ) -> Result<PapayPreSignRedirectResponse> {
    validate_pre_sign(request, true)?;
    let body = self.pre_sign_body(request);
    let value = self
      .post(
        "/v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/jsapi",
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/app`
  /// — App pre-sign.
  pub async fn papay_pre_sign_app(&self, request: &PapayPreSignRequest) -> Result<PapayPreSignAppResponse> {
    validate_pre_sign(request, false)?;
    let body = self.pre_sign_body(request);
    let value = self
      .post(
        "/v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/app",
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/h5`
  /// — H5 pre-sign.
  pub async fn papay_pre_sign_h5(
    &self,
    request: &PapayPreSignRequest,
  ) -> Result<PapayPreSignRedirectResponse> {
    validate_pre_sign(request, false)?;
    let body = self.pre_sign_body(request);
    let value = self
      .post(
        "/v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/h5",
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/papay/sign/contracts/plan-id/{plan_id}/out-contract-code/{out_contract_code}`
  /// — query a contract by merchant contract code.
  pub async fn papay_contract_query(&self, plan_id: i64, out_contract_code: &str) -> Result<PapayContract> {
    if plan_id <= 0 {
      return Err(Error::invalid_param("plan_id must be positive"));
    }
    if out_contract_code.trim().is_empty() {
      return Err(Error::invalid_param("out_contract_code must not be empty"));
    }
    let value = self
      .get(&format!(
        "/v3/papay/sign/contracts/plan-id/{plan_id}/out-contract-code/{out_contract_code}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/papay/sign/contracts/plan-id/{plan_id}/out-contract-code/{out_contract_code}/terminate`
  /// — terminate a contract.
  pub async fn papay_contract_terminate(
    &self,
    plan_id: i64,
    out_contract_code: &str,
    remark: &str,
  ) -> Result<PapayContract> {
    if plan_id <= 0 {
      return Err(Error::invalid_param("plan_id must be positive"));
    }
    if out_contract_code.trim().is_empty() {
      return Err(Error::invalid_param("out_contract_code must not be empty"));
    }
    if remark.trim().is_empty() {
      return Err(Error::invalid_param(
        "contract_termination_remark must not be empty",
      ));
    }
    let body = json!({ "contract_termination_remark": remark });
    let value = self
      .post(
        &format!(
          "/v3/papay/sign/contracts/plan-id/{plan_id}/out-contract-code/{out_contract_code}/terminate"
        ),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/papay/pay/schedules/contract-id/{contract_id}/schedule` — create
  /// a scheduled deduction.
  pub async fn papay_schedule(
    &self,
    contract_id: &str,
    request: &PapayScheduleRequest,
  ) -> Result<PapayScheduleResponse> {
    if contract_id.trim().is_empty() {
      return Err(Error::invalid_param("contract_id must not be empty"));
    }
    if request.schedule_amount.total <= 0 {
      return Err(Error::invalid_param("schedule_amount.total must be positive"));
    }
    let mut body = serde_json::to_value(request)?;
    if let Value::Object(map) = &mut body {
      map
        .entry("appid".to_string())
        .or_insert_with(|| json!(self.config.app_id));
    }
    let value = self
      .post(
        &format!("/v3/papay/pay/schedules/contract-id/{contract_id}/schedule"),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/papay/pay/schedules/contract-id/{contract_id}` — query the
  /// scheduled deduction result.
  pub async fn papay_schedule_query(&self, contract_id: &str) -> Result<PapayScheduleResponse> {
    if contract_id.trim().is_empty() {
      return Err(Error::invalid_param("contract_id must not be empty"));
    }
    let value = self
      .get(&format!("/v3/papay/pay/schedules/contract-id/{contract_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/papay/pay/transactions/apply` — apply a deduction under a
  /// contract.
  pub async fn papay_apply(&self, request: &PapayApplyRequest) -> Result<PapayApplyResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.description.trim().is_empty() {
      return Err(Error::invalid_param("description must not be empty"));
    }
    if request.transaction_notify_url.trim().is_empty() {
      return Err(Error::invalid_param("transaction_notify_url must not be empty"));
    }
    if request.contract_id.trim().is_empty() {
      return Err(Error::invalid_param("contract_id must not be empty"));
    }
    if request.amount.total <= 0 {
      return Err(Error::invalid_param("amount.total must be positive"));
    }
    let mut body = serde_json::to_value(request)?;
    if let Value::Object(map) = &mut body {
      map
        .entry("appid".to_string())
        .or_insert_with(|| json!(self.config.app_id));
    }
    let value = self.post("/v3/papay/pay/transactions/apply", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  fn pre_sign_body(&self, request: &PapayPreSignRequest) -> Value {
    let mut body = serde_json::to_value(request).unwrap_or_else(|_| json!({}));
    if let Value::Object(map) = &mut body {
      map
        .entry("appid".to_string())
        .or_insert_with(|| json!(self.config.app_id));
    }
    body
  }
}

fn validate_pre_sign(request: &PapayPreSignRequest, requires_openid: bool) -> Result<()> {
  if request.plan_id <= 0 {
    return Err(Error::invalid_param("plan_id must be positive"));
  }
  if request.out_contract_code.trim().is_empty() {
    return Err(Error::invalid_param("out_contract_code must not be empty"));
  }
  if request.contract_display_account.trim().is_empty() {
    return Err(Error::invalid_param("contract_display_account must not be empty"));
  }
  if request.contract_notify_url.trim().is_empty() {
    return Err(Error::invalid_param("contract_notify_url must not be empty"));
  }
  if requires_openid && request.openid.as_deref().is_none_or(|s| s.trim().is_empty()) {
    return Err(Error::invalid_param(
      "openid must not be empty for JSAPI / mini-program signing",
    ));
  }
  if let Some(schedule) = &request.deduct_schedule {
    if schedule.estimated_deduct_date.trim().is_empty() {
      return Err(Error::invalid_param(
        "deduct_schedule.estimated_deduct_date must not be empty",
      ));
    }
    if schedule.estimated_deduct_amount.total <= 0 {
      return Err(Error::invalid_param(
        "deduct_schedule.estimated_deduct_amount.total must be positive",
      ));
    }
    if schedule.description.trim().is_empty() {
      return Err(Error::invalid_param(
        "deduct_schedule.description must not be empty",
      ));
    }
  }
  Ok(())
}
