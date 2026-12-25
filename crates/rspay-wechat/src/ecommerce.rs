//! WeChat Pay API v3 ecommerce (电商收付通) APIs.
//!
//! - Sub-merchant applyment: `POST /v3/ecommerce/applyments/` and status query
//! - Profit sharing: order / query / return / return query / finish / unsplit
//!   amount / receiver management
//! - Subsidies: create / return / cancel
//! - Refunds: apply / query by refund id or merchant refund no / advance return
//! - Balance: sub-merchant real-time and day-end balance, merchant account
//!   balance and sub-merchant bank income records
//! - Withdraw: sub-merchant balance withdraw and ecommerce platform withdraw
//!   with status queries

use rspay_core::{Error, Result};

use crate::client::WechatClient;
use crate::models::{
  EcommerceApplyRequest, EcommerceApplyResponse, EcommerceApplyStatusResponse, EcommerceBalanceResponse,
  EcommerceBalanceWithdrawRequest, EcommerceIncomeRecordResponse, EcommercePlatformWithdrawStatusResponse,
  EcommerceProfitShareFinishRequest, EcommerceProfitShareFinishResponse, EcommerceProfitShareRequest,
  EcommerceProfitShareResponse, EcommerceProfitShareReturnRequest, EcommerceProfitShareReturnResponse,
  EcommerceReceiverRequest2, EcommerceReceiverResponse, EcommerceRefundAdvanceResponse,
  EcommerceRefundQueryResponse, EcommerceRefundRequest, EcommerceRefundResponse,
  EcommerceSubsidiesCancelRequest, EcommerceSubsidiesCancelResponse, EcommerceSubsidiesRequest,
  EcommerceSubsidiesResponse, EcommerceSubsidiesReturnRequest, EcommerceSubsidiesReturnResponse,
  EcommerceUnsplitAmountResponse, EcommerceWithdrawCreateResponse, EcommerceWithdrawRequest,
  EcommerceWithdrawResponse, EcommerceWithdrawStatusResponse, MerchantBalanceResponse,
};

impl WechatClient {
  // ------------------------------------------------------------------
  // Sub-merchant applyment (二级商户进件)
  // ------------------------------------------------------------------

  /// `POST /v3/ecommerce/applyments/` — submit a sub-merchant applyment.
  pub async fn ecommerce_apply(&self, request: &EcommerceApplyRequest) -> Result<EcommerceApplyResponse> {
    if request.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    if request.organization_type.trim().is_empty() {
      return Err(Error::invalid_param("organization_type must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let value = self.post("/v3/ecommerce/applyments/", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/ecommerce/applyments/{applyment_id}` — query an applyment by
  /// WeChat application id.
  pub async fn ecommerce_apply_status_by_id(
    &self,
    applyment_id: i64,
  ) -> Result<EcommerceApplyStatusResponse> {
    if applyment_id <= 0 {
      return Err(Error::invalid_param("applyment_id must be positive"));
    }
    let value = self
      .get(&format!("/v3/ecommerce/applyments/{applyment_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/ecommerce/applyments/out-request-no/{out_request_no}` — query an
  /// applyment by merchant business application number.
  pub async fn ecommerce_apply_status_by_out_request_no(
    &self,
    out_request_no: &str,
  ) -> Result<EcommerceApplyStatusResponse> {
    if out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    let value = self
      .get(&format!(
        "/v3/ecommerce/applyments/out-request-no/{out_request_no}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Profit sharing (分账)
  // ------------------------------------------------------------------

  /// `POST /v3/ecommerce/profitsharing/orders` — request profit sharing for an
  /// ecommerce transaction.
  pub async fn ecommerce_profit_share(
    &self,
    request: &EcommerceProfitShareRequest,
  ) -> Result<EcommerceProfitShareResponse> {
    if request.sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param("sub_mchid must not be empty"));
    }
    if request.transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    if request.out_order_no.trim().is_empty() {
      return Err(Error::invalid_param("out_order_no must not be empty"));
    }
    if request.receivers.is_empty() {
      return Err(Error::invalid_param("receivers must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let value = self.post("/v3/ecommerce/profitsharing/orders", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/ecommerce/profitsharing/orders` — query a profit-sharing order.
  pub async fn ecommerce_profit_share_query(
    &self,
    sub_mchid: &str,
    transaction_id: &str,
    out_order_no: &str,
  ) -> Result<EcommerceProfitShareResponse> {
    if sub_mchid.trim().is_empty() || transaction_id.trim().is_empty() || out_order_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "sub_mchid, transaction_id and out_order_no must not be empty",
      ));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("sub_mchid", sub_mchid);
    serializer.append_pair("transaction_id", transaction_id);
    serializer.append_pair("out_order_no", out_order_no);
    let value = self
      .get(&format!(
        "/v3/ecommerce/profitsharing/orders?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/ecommerce/profitsharing/returnorders` — request a profit-sharing
  /// return.
  pub async fn ecommerce_profit_share_return(
    &self,
    request: &EcommerceProfitShareReturnRequest,
  ) -> Result<EcommerceProfitShareReturnResponse> {
    if request.sub_mchid.trim().is_empty()
      || request.order_id.trim().is_empty()
      || request.out_order_no.trim().is_empty()
      || request.out_return_no.trim().is_empty()
      || request.return_mchid.trim().is_empty()
    {
      return Err(Error::invalid_param(
        "sub_mchid, order_id, out_order_no, out_return_no and return_mchid must not be empty",
      ));
    }
    if request.amount <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let body = serde_json::to_value(request)?;
    let value = self
      .post("/v3/ecommerce/profitsharing/returnorders", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/ecommerce/profitsharing/returnorders` — query a profit-sharing
  /// return.
  pub async fn ecommerce_profit_share_return_query(
    &self,
    sub_mchid: &str,
    out_return_no: &str,
    out_order_no: &str,
  ) -> Result<EcommerceProfitShareReturnResponse> {
    if sub_mchid.trim().is_empty() || out_return_no.trim().is_empty() || out_order_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "sub_mchid, out_return_no and out_order_no must not be empty",
      ));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("sub_mchid", sub_mchid);
    serializer.append_pair("out_return_no", out_return_no);
    serializer.append_pair("out_order_no", out_order_no);
    let value = self
      .get(&format!(
        "/v3/ecommerce/profitsharing/returnorders?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/ecommerce/profitsharing/finish-order` — finish profit sharing
  /// and unfreeze the remaining amount.
  pub async fn ecommerce_profit_share_finish(
    &self,
    request: &EcommerceProfitShareFinishRequest,
  ) -> Result<EcommerceProfitShareFinishResponse> {
    if request.sub_mchid.trim().is_empty()
      || request.transaction_id.trim().is_empty()
      || request.out_order_no.trim().is_empty()
    {
      return Err(Error::invalid_param(
        "sub_mchid, transaction_id and out_order_no must not be empty",
      ));
    }
    let body = serde_json::to_value(request)?;
    let value = self
      .post("/v3/ecommerce/profitsharing/finish-order", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/ecommerce/profitsharing/orders/{transaction_id}/amounts` — query
  /// the remaining unsplit amount of a transaction.
  pub async fn ecommerce_unsplit_amount(
    &self,
    transaction_id: &str,
  ) -> Result<EcommerceUnsplitAmountResponse> {
    if transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    let value = self
      .get(&format!(
        "/v3/ecommerce/profitsharing/orders/{transaction_id}/amounts"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/ecommerce/profitsharing/receivers/add` — add a profit-sharing
  /// receiver.
  pub async fn ecommerce_receiver_add(
    &self,
    request: &EcommerceReceiverRequest2,
  ) -> Result<EcommerceReceiverResponse> {
    validate_receiver(request)?;
    let body = serde_json::to_value(request)?;
    let value = self
      .post("/v3/ecommerce/profitsharing/receivers/add", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/ecommerce/profitsharing/receivers/delete` — delete a
  /// profit-sharing receiver.
  pub async fn ecommerce_receiver_delete(
    &self,
    request: &EcommerceReceiverRequest2,
  ) -> Result<EcommerceReceiverResponse> {
    validate_receiver(request)?;
    let body = serde_json::to_value(request)?;
    let value = self
      .post("/v3/ecommerce/profitsharing/receivers/delete", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Subsidies (补差)
  // ------------------------------------------------------------------

  /// `POST /v3/ecommerce/subsidies/create` — request a subsidy (补差).
  pub async fn ecommerce_subsidies(
    &self,
    request: &EcommerceSubsidiesRequest,
  ) -> Result<EcommerceSubsidiesResponse> {
    if request.sub_mchid.trim().is_empty()
      || request.transaction_id.trim().is_empty()
      || request.out_order_no.trim().is_empty()
    {
      return Err(Error::invalid_param(
        "sub_mchid, transaction_id and out_order_no must not be empty",
      ));
    }
    if request.amount <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let body = serde_json::to_value(request)?;
    let value = self.post("/v3/ecommerce/subsidies/create", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/ecommerce/subsidies/return` — return a subsidy (补差回退).
  pub async fn ecommerce_subsidies_return(
    &self,
    request: &EcommerceSubsidiesReturnRequest,
  ) -> Result<EcommerceSubsidiesReturnResponse> {
    if request.sub_mchid.trim().is_empty()
      || request.transaction_id.trim().is_empty()
      || request.out_order_no.trim().is_empty()
    {
      return Err(Error::invalid_param(
        "sub_mchid, transaction_id and out_order_no must not be empty",
      ));
    }
    if request.amount <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let body = serde_json::to_value(request)?;
    let value = self.post("/v3/ecommerce/subsidies/return", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/ecommerce/subsidies/cancel` — cancel a subsidy (取消补差).
  pub async fn ecommerce_subsidies_cancel(
    &self,
    request: &EcommerceSubsidiesCancelRequest,
  ) -> Result<EcommerceSubsidiesCancelResponse> {
    if request.sub_mchid.trim().is_empty()
      || request.transaction_id.trim().is_empty()
      || request.out_order_no.trim().is_empty()
    {
      return Err(Error::invalid_param(
        "sub_mchid, transaction_id and out_order_no must not be empty",
      ));
    }
    let body = serde_json::to_value(request)?;
    let value = self.post("/v3/ecommerce/subsidies/cancel", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Refunds (电商退款)
  // ------------------------------------------------------------------

  /// `POST /v3/ecommerce/refunds/apply` — apply for an ecommerce refund.
  pub async fn ecommerce_refund(&self, request: &EcommerceRefundRequest) -> Result<EcommerceRefundResponse> {
    if request.sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param("sub_mchid must not be empty"));
    }
    if request.transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let value = self.post("/v3/ecommerce/refunds/apply", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/ecommerce/refunds/id/{refund_id}` — query a refund by WeChat
  /// refund id.
  pub async fn ecommerce_refund_query_by_id(
    &self,
    refund_id: &str,
    sub_mchid: &str,
  ) -> Result<EcommerceRefundQueryResponse> {
    if refund_id.trim().is_empty() || sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param("refund_id and sub_mchid must not be empty"));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("sub_mchid", sub_mchid);
    let value = self
      .get(&format!(
        "/v3/ecommerce/refunds/id/{refund_id}?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/ecommerce/refunds/out-refund-no/{out_refund_no}` — query a refund
  /// by merchant refund number.
  pub async fn ecommerce_refund_query_by_out_refund_no(
    &self,
    out_refund_no: &str,
    sub_mchid: &str,
  ) -> Result<EcommerceRefundQueryResponse> {
    if out_refund_no.trim().is_empty() || sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param(
        "out_refund_no and sub_mchid must not be empty",
      ));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("sub_mchid", sub_mchid);
    let value = self
      .get(&format!(
        "/v3/ecommerce/refunds/out-refund-no/{out_refund_no}?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/ecommerce/refunds/{refund_id}/return-advance` — request an
  /// advance refund return (垫付退款回补).
  pub async fn ecommerce_refund_advance(
    &self,
    refund_id: &str,
    sub_mchid: &str,
  ) -> Result<EcommerceRefundAdvanceResponse> {
    if refund_id.trim().is_empty() || sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param("refund_id and sub_mchid must not be empty"));
    }
    let value = self
      .post(
        &format!("/v3/ecommerce/refunds/{refund_id}/return-advance"),
        serde_json::json!({ "sub_mchid": sub_mchid }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/ecommerce/refunds/{refund_id}/return-advance` — query the result
  /// of an advance refund return.
  pub async fn ecommerce_refund_advance_query(
    &self,
    refund_id: &str,
    sub_mchid: &str,
  ) -> Result<EcommerceRefundAdvanceResponse> {
    if refund_id.trim().is_empty() || sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param("refund_id and sub_mchid must not be empty"));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("sub_mchid", sub_mchid);
    let value = self
      .get(&format!(
        "/v3/ecommerce/refunds/{refund_id}/return-advance?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Balance and income records (余额 / 来账)
  // ------------------------------------------------------------------

  /// `GET /v3/ecommerce/fund/balance/{sub_mchid}` — query a sub-merchant's
  /// real-time balance.
  pub async fn ecommerce_balance(
    &self,
    sub_mchid: &str,
    account_type: Option<&str>,
  ) -> Result<EcommerceBalanceResponse> {
    if sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param("sub_mchid must not be empty"));
    }
    let path = match account_type.filter(|value| !value.trim().is_empty()) {
      Some(account_type) => {
        let mut serializer = form_urlencoded::Serializer::new(String::new());
        serializer.append_pair("account_type", account_type);
        format!("/v3/ecommerce/fund/balance/{sub_mchid}?{}", serializer.finish())
      }
      None => format!("/v3/ecommerce/fund/balance/{sub_mchid}"),
    };
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/ecommerce/fund/enddaybalance/{sub_mchid}` — query a
  /// sub-merchant's day-end balance.
  pub async fn ecommerce_day_balance(&self, sub_mchid: &str, date: &str) -> Result<EcommerceBalanceResponse> {
    if sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param("sub_mchid must not be empty"));
    }
    if date.trim().is_empty() {
      return Err(Error::invalid_param("date must not be empty"));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("date", date);
    let value = self
      .get(&format!(
        "/v3/ecommerce/fund/enddaybalance/{sub_mchid}?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchant/fund/balance/{account_type}` — query the merchant's
  /// real-time account balance.
  pub async fn merchant_balance(&self, account_type: &str) -> Result<MerchantBalanceResponse> {
    if account_type.trim().is_empty() {
      return Err(Error::invalid_param("account_type must not be empty"));
    }
    let value = self
      .get(&format!("/v3/merchant/fund/balance/{account_type}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchant/fund/dayendbalance/{account_type}` — query the
  /// merchant's day-end account balance.
  pub async fn merchant_day_balance(
    &self,
    account_type: &str,
    date: &str,
  ) -> Result<MerchantBalanceResponse> {
    if account_type.trim().is_empty() {
      return Err(Error::invalid_param("account_type must not be empty"));
    }
    if date.trim().is_empty() {
      return Err(Error::invalid_param("date must not be empty"));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("date", date);
    let value = self
      .get(&format!(
        "/v3/merchant/fund/dayendbalance/{account_type}?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchantfund/partner/income-records` — query a sub-merchant's
  /// bank income records.
  pub async fn ecommerce_income_records(
    &self,
    sub_mchid: &str,
    account_type: &str,
    income_record_type: Option<&str>,
    offset: Option<i64>,
    limit: Option<i64>,
  ) -> Result<EcommerceIncomeRecordResponse> {
    if sub_mchid.trim().is_empty() || account_type.trim().is_empty() {
      return Err(Error::invalid_param(
        "sub_mchid and account_type must not be empty",
      ));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("sub_mchid", sub_mchid);
    serializer.append_pair("account_type", account_type);
    if let Some(income_record_type) = income_record_type {
      serializer.append_pair("income_record_type", income_record_type);
    }
    if let Some(offset) = offset {
      serializer.append_pair("offset", &offset.to_string());
    }
    if let Some(limit) = limit {
      serializer.append_pair("limit", &limit.to_string());
    }
    let value = self
      .get(&format!(
        "/v3/merchantfund/partner/income-records?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Withdraw (提现)
  // ------------------------------------------------------------------

  /// `POST /v3/ecommerce/fund/withdraw` — withdraw a sub-merchant's balance.
  pub async fn ecommerce_balance_withdraw(
    &self,
    request: &EcommerceBalanceWithdrawRequest,
  ) -> Result<EcommerceWithdrawResponse> {
    if request.sub_mchid.trim().is_empty() || request.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "sub_mchid and out_request_no must not be empty",
      ));
    }
    if request.amount <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let body = serde_json::to_value(request)?;
    let value = self.post("/v3/ecommerce/fund/withdraw", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/ecommerce/fund/withdraw/{withdraw_id}` — query a withdraw by
  /// WeChat withdraw id.
  pub async fn ecommerce_balance_withdraw_query_by_id(
    &self,
    withdraw_id: &str,
    sub_mchid: &str,
  ) -> Result<EcommerceWithdrawStatusResponse> {
    if withdraw_id.trim().is_empty() || sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param(
        "withdraw_id and sub_mchid must not be empty",
      ));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("sub_mchid", sub_mchid);
    let value = self
      .get(&format!(
        "/v3/ecommerce/fund/withdraw/{withdraw_id}?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/ecommerce/fund/withdraw/out-request-no/{out_request_no}` — query
  /// a withdraw by merchant request number.
  pub async fn ecommerce_balance_withdraw_query_by_out_request_no(
    &self,
    out_request_no: &str,
    sub_mchid: &str,
  ) -> Result<EcommerceWithdrawStatusResponse> {
    if out_request_no.trim().is_empty() || sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param(
        "out_request_no and sub_mchid must not be empty",
      ));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("sub_mchid", sub_mchid);
    let value = self
      .get(&format!(
        "/v3/ecommerce/fund/withdraw/out-request-no/{out_request_no}?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/merchant/fund/withdraw` — request an ecommerce platform
  /// withdraw (电商平台预约提现).
  pub async fn ecommerce_platform_withdraw(
    &self,
    request: &EcommerceWithdrawRequest,
  ) -> Result<EcommerceWithdrawCreateResponse> {
    if request.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    if request.amount <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    if request.account_type.trim().is_empty() {
      return Err(Error::invalid_param("account_type must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    let value = self.post("/v3/merchant/fund/withdraw", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchant/fund/withdraw/withdraw-id/{withdraw_id}` — query an
  /// ecommerce platform withdraw by WeChat withdraw id.
  pub async fn ecommerce_platform_withdraw_query_by_id(
    &self,
    withdraw_id: &str,
  ) -> Result<EcommercePlatformWithdrawStatusResponse> {
    if withdraw_id.trim().is_empty() {
      return Err(Error::invalid_param("withdraw_id must not be empty"));
    }
    let value = self
      .get(&format!("/v3/merchant/fund/withdraw/withdraw-id/{withdraw_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchant/fund/withdraw/out-request-no/{out_request_no}` — query
  /// an ecommerce platform withdraw by merchant request number.
  pub async fn ecommerce_platform_withdraw_query_by_out_request_no(
    &self,
    out_request_no: &str,
  ) -> Result<EcommercePlatformWithdrawStatusResponse> {
    if out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    let value = self
      .get(&format!(
        "/v3/merchant/fund/withdraw/out-request-no/{out_request_no}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }
}

fn validate_receiver(request: &EcommerceReceiverRequest2) -> Result<()> {
  if request.sub_mchid.trim().is_empty() {
    return Err(Error::invalid_param("sub_mchid must not be empty"));
  }
  if request.receiver_type.trim().is_empty() {
    return Err(Error::invalid_param("receiver type must not be empty"));
  }
  if request.receiver_account.trim().is_empty() {
    return Err(Error::invalid_param("receiver_account must not be empty"));
  }
  Ok(())
}
