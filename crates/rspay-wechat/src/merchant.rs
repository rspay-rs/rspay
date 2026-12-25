//! WeChat Pay API v3 merchant (特约商户进件 / 结算账户) and transfer user
//! confirmation authorization (免确认收款授权) APIs.
//!
//! - Applyment: `POST /v3/applyment4sub/applyment/` and status queries
//! - Settlement account: modify / query / query modification application
//! - Transfer authorization: pre-transfer with authorization, standalone
//!   authorization, query and close

use rspay_core::{Error, Result};
use serde_json::{Value, json};

use crate::client::WechatClient;
use crate::models::{
  Apply4SubModifySettlementResponse, Apply4SubQueryResponse, Apply4SubQuerySettlementResponse,
  Apply4SubSettlementApplicationResponse, Apply4SubSubmitResponse, TransferPreTransferWithAuthResponse,
  TransferUserConfirmAuthCloseResponse, TransferUserConfirmAuthQueryResponse,
  TransferUserConfirmAuthResponse,
};

impl WechatClient {
  // ------------------------------------------------------------------
  // 特约商户进件 (applyment for sub-merchant)
  // ------------------------------------------------------------------

  /// `POST /v3/applyment4sub/applyment/` — submit a sub-merchant applyment.
  pub async fn apply4_sub_submit(&self, body: Value) -> Result<Apply4SubSubmitResponse> {
    validate_required(
      &body,
      &[
        "business_code",
        "contact_info",
        "subject_info",
        "business_info",
        "settlement_info",
        "bank_account_info",
      ],
    )?;
    let value = self.post("/v3/applyment4sub/applyment/", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/applyment4sub/applyment/business_code/{business_code}` — query an
  /// applyment by merchant business code.
  pub async fn apply4_sub_query_by_business_code(
    &self,
    business_code: &str,
  ) -> Result<Apply4SubQueryResponse> {
    require_non_empty(business_code, "business_code")?;
    let value = self
      .get(&format!(
        "/v3/applyment4sub/applyment/business_code/{business_code}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/applyment4sub/applyment/applyment_id/{applyment_id}` — query an
  /// applyment by WeChat application id.
  pub async fn apply4_sub_query_by_apply_id(&self, applyment_id: &str) -> Result<Apply4SubQueryResponse> {
    require_non_empty(applyment_id, "applyment_id")?;
    let value = self
      .get(&format!(
        "/v3/applyment4sub/applyment/applyment_id/{applyment_id}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/apply4sub/sub_merchants/{sub_mchid}/modify-settlement` — modify a
  /// sub-merchant's settlement account.
  ///
  /// In sync mode WeChat returns `204 No Content`; in async mode
  /// (`modify_mode = "ASYNC"`) it returns `200 OK` with `application_no`.
  pub async fn apply4_sub_modify_settlement(
    &self,
    sub_mchid: &str,
    body: Value,
  ) -> Result<Apply4SubModifySettlementResponse> {
    require_non_empty(sub_mchid, "sub_mchid")?;
    validate_required(&body, &["account_type", "account_bank", "account_number"])?;
    let async_mode = body.get("modify_mode").and_then(Value::as_str) == Some("ASYNC");
    let path = format!("/v3/apply4sub/sub_merchants/{sub_mchid}/modify-settlement");
    if async_mode {
      let value = self.post(&path, body).await?;
      Ok(serde_json::from_value(value)?)
    } else {
      self.post_no_content(&path, body).await?;
      Ok(Apply4SubModifySettlementResponse::default())
    }
  }

  /// `GET /v3/apply4sub/sub_merchants/{sub_mchid}/settlement` — query a
  /// sub-merchant's settlement account.
  pub async fn apply4_sub_query_settlement(
    &self,
    sub_mchid: &str,
  ) -> Result<Apply4SubQuerySettlementResponse> {
    require_non_empty(sub_mchid, "sub_mchid")?;
    let value = self
      .get(&format!("/v3/apply4sub/sub_merchants/{sub_mchid}/settlement"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/apply4sub/sub_merchants/{sub_mchid}/application/{application_no}`
  /// — query the status of a settlement modification application.
  pub async fn apply4_sub_query_settlement_application(
    &self,
    sub_mchid: &str,
    application_no: &str,
  ) -> Result<Apply4SubSettlementApplicationResponse> {
    require_non_empty(sub_mchid, "sub_mchid")?;
    require_non_empty(application_no, "application_no")?;
    let value = self
      .get(&format!(
        "/v3/apply4sub/sub_merchants/{sub_mchid}/application/{application_no}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // 免确认收款授权 (transfer user confirmation authorization)
  // ------------------------------------------------------------------

  /// `POST /v3/fund-app/mch-transfer/transfer-bills/pre-transfer-with-authorization`
  /// — initiate a transfer and the no-confirmation-receipt authorization in
  /// one step.
  pub async fn transfer_pre_transfer_with_auth(
    &self,
    body: Value,
  ) -> Result<TransferPreTransferWithAuthResponse> {
    validate_required(
      &body,
      &[
        "appid",
        "out_bill_no",
        "transfer_scene_id",
        "openid",
        "transfer_amount",
        "transfer_remark",
        "notify_url",
        "out_authorization_no",
        "user_display_name",
      ],
    )?;
    let value = self
      .post(
        "/v3/fund-app/mch-transfer/transfer-bills/pre-transfer-with-authorization",
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/fund-app/mch-transfer/user-confirm-authorization` — initiate a
  /// standalone no-confirmation-receipt authorization.
  pub async fn transfer_user_confirm_auth(&self, body: Value) -> Result<TransferUserConfirmAuthResponse> {
    validate_required(
      &body,
      &[
        "appid",
        "out_authorization_no",
        "openid",
        "transfer_scene_id",
        "user_display_name",
      ],
    )?;
    let value = self
      .post("/v3/fund-app/mch-transfer/user-confirm-authorization", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/fund-app/mch-transfer/user-confirm-authorization/out-authorization-no/{out_authorization_no}`
  /// — query an authorization result.
  pub async fn transfer_user_confirm_auth_query(
    &self,
    out_authorization_no: &str,
    is_display_authorization: bool,
  ) -> Result<TransferUserConfirmAuthQueryResponse> {
    require_non_empty(out_authorization_no, "out_authorization_no")?;
    let mut path = format!(
      "/v3/fund-app/mch-transfer/user-confirm-authorization/out-authorization-no/{out_authorization_no}"
    );
    if is_display_authorization {
      path.push_str("?is_display_authorization=true");
    }
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/fund-app/mch-transfer/user-confirm-authorization/out-authorization-no/{out_authorization_no}/close`
  /// — close an authorization.
  pub async fn transfer_user_confirm_auth_close(
    &self,
    out_authorization_no: &str,
  ) -> Result<TransferUserConfirmAuthCloseResponse> {
    require_non_empty(out_authorization_no, "out_authorization_no")?;
    let value = self
      .post(
        &format!(
          "/v3/fund-app/mch-transfer/user-confirm-authorization/out-authorization-no/{out_authorization_no}/close"
        ),
        json!({}),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }
}

fn require_non_empty(value: &str, name: &str) -> Result<()> {
  if value.trim().is_empty() {
    return Err(Error::invalid_param(format!("{name} must not be empty")));
  }
  Ok(())
}

fn validate_required(body: &Value, required: &[&str]) -> Result<()> {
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
