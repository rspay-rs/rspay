//! WeChat Pay API v3 combine transactions (合单支付) and partner
//! (service-provider, 服务商) transactions.
//!
//! - Combine pay: `POST /v3/combine-transactions/{native,jsapi,app,h5}`
//! - Combine query / close:
//!   `GET /v3/combine-transactions/out-trade-no/{id}`,
//!   `POST /v3/combine-transactions/out-trade-no/{id}/close`
//! - Partner pay: `POST /v3/pay/partner/transactions/{native,jsapi,app,h5}`
//! - Partner query / close:
//!   `GET /v3/pay/partner/transactions/{id|out-trade-no}/{no}?sp_mchid=..&sub_mchid=..`,
//!   `POST /v3/pay/partner/transactions/out-trade-no/{no}/close`

use rspay_core::{Error, Result};
use serde_json::{Value, json};

use crate::client::WechatClient;
use crate::models::{
  CombineQueryResponse, CombineTransactionRequest, H5Response, NativeResponse, PartnerQueryResponse,
  PartnerTransactionRequest, PrepayResponse,
};

impl WechatClient {
  // ------------------------------------------------------------------
  // Combine transactions
  // ------------------------------------------------------------------

  /// `POST /v3/combine-transactions/native` — combine Native prepay.
  pub async fn combine_native(&self, request: &CombineTransactionRequest) -> Result<NativeResponse> {
    let body = self.combine_body(request)?;
    let value = self.post("/v3/combine-transactions/native", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/combine-transactions/jsapi` — combine JSAPI / mini-program
  /// prepay.
  pub async fn combine_jsapi(&self, request: &CombineTransactionRequest) -> Result<PrepayResponse> {
    if request.combine_payer_info.is_none() {
      return Err(Error::invalid_param(
        "combine_payer_info is required for combine JSAPI payments",
      ));
    }
    let body = self.combine_body(request)?;
    let value = self.post("/v3/combine-transactions/jsapi", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/combine-transactions/app` — combine App prepay.
  pub async fn combine_app(&self, request: &CombineTransactionRequest) -> Result<PrepayResponse> {
    let body = self.combine_body(request)?;
    let value = self.post("/v3/combine-transactions/app", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/combine-transactions/h5` — combine H5 prepay.
  pub async fn combine_h5(&self, request: &CombineTransactionRequest) -> Result<H5Response> {
    let body = self.combine_body(request)?;
    let value = self.post("/v3/combine-transactions/h5", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/combine-transactions/out-trade-no/{id}` — query a combine order.
  pub async fn combine_query(&self, combine_out_trade_no: &str) -> Result<CombineQueryResponse> {
    if combine_out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("combine_out_trade_no must not be empty"));
    }
    let value = self
      .get(&format!(
        "/v3/combine-transactions/out-trade-no/{combine_out_trade_no}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/combine-transactions/out-trade-no/{id}/close` — close a combine
  /// order.
  pub async fn combine_close(&self, combine_out_trade_no: &str) -> Result<()> {
    if combine_out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("combine_out_trade_no must not be empty"));
    }
    self
      .post(
        &format!("/v3/combine-transactions/out-trade-no/{combine_out_trade_no}/close"),
        json!({}),
      )
      .await?;
    Ok(())
  }

  fn combine_body(&self, request: &CombineTransactionRequest) -> Result<Value> {
    if request.combine_out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("combine_out_trade_no must not be empty"));
    }
    if request.sub_orders.is_empty() {
      return Err(Error::invalid_param("sub_orders must not be empty"));
    }
    for (index, sub) in request.sub_orders.iter().enumerate() {
      if sub.mchid.trim().is_empty() {
        return Err(Error::invalid_param(format!(
          "sub_orders[{index}].mchid must not be empty"
        )));
      }
      if sub.out_trade_no.trim().is_empty() {
        return Err(Error::invalid_param(format!(
          "sub_orders[{index}].out_trade_no must not be empty"
        )));
      }
      if sub.amount.total_amount <= 0 {
        return Err(Error::invalid_param(format!(
          "sub_orders[{index}].amount.total_amount must be positive"
        )));
      }
    }
    let mut body = serde_json::to_value(request)?;
    if let Value::Object(map) = &mut body {
      map
        .entry("combine_appid".to_string())
        .or_insert_with(|| json!(self.config.app_id));
      map
        .entry("combine_mchid".to_string())
        .or_insert_with(|| json!(self.config.mch_id));
    }
    Ok(body)
  }

  // ------------------------------------------------------------------
  // Partner (service-provider) transactions
  // ------------------------------------------------------------------

  /// `POST /v3/pay/partner/transactions/native` — partner Native prepay.
  pub async fn partner_native(&self, request: &PartnerTransactionRequest) -> Result<NativeResponse> {
    let body = self.partner_body(request)?;
    let value = self.post("/v3/pay/partner/transactions/native", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/pay/partner/transactions/jsapi` — partner JSAPI / mini-program
  /// prepay.
  pub async fn partner_jsapi(&self, request: &PartnerTransactionRequest) -> Result<PrepayResponse> {
    if request.payer.is_none() {
      return Err(Error::invalid_param(
        "payer is required for partner JSAPI payments",
      ));
    }
    let body = self.partner_body(request)?;
    let value = self.post("/v3/pay/partner/transactions/jsapi", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/pay/partner/transactions/app` — partner App prepay.
  pub async fn partner_app(&self, request: &PartnerTransactionRequest) -> Result<PrepayResponse> {
    let body = self.partner_body(request)?;
    let value = self.post("/v3/pay/partner/transactions/app", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/pay/partner/transactions/h5` — partner H5 prepay.
  pub async fn partner_h5(&self, request: &PartnerTransactionRequest) -> Result<H5Response> {
    let body = self.partner_body(request)?;
    let value = self.post("/v3/pay/partner/transactions/h5", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/pay/partner/transactions/id/{transaction_id}` — query a partner
  /// order by WeChat transaction id.
  pub async fn partner_query_by_transaction_id(
    &self,
    transaction_id: &str,
    sub_mchid: &str,
  ) -> Result<PartnerQueryResponse> {
    self
      .partner_query(
        &format!("/v3/pay/partner/transactions/id/{transaction_id}"),
        sub_mchid,
      )
      .await
  }

  /// `GET /v3/pay/partner/transactions/out-trade-no/{out_trade_no}` — query a
  /// partner order by merchant order number.
  pub async fn partner_query_by_out_trade_no(
    &self,
    out_trade_no: &str,
    sub_mchid: &str,
  ) -> Result<PartnerQueryResponse> {
    self
      .partner_query(
        &format!("/v3/pay/partner/transactions/out-trade-no/{out_trade_no}"),
        sub_mchid,
      )
      .await
  }

  /// `POST /v3/pay/partner/transactions/out-trade-no/{out_trade_no}/close` —
  /// close a partner order.
  pub async fn partner_close(&self, out_trade_no: &str, sub_mchid: &str) -> Result<()> {
    if out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param("sub_mchid must not be empty"));
    }
    let body = json!({
      "sp_mchid": self.config.mch_id,
      "sub_mchid": sub_mchid,
    });
    self
      .post(
        &format!("/v3/pay/partner/transactions/out-trade-no/{out_trade_no}/close"),
        body,
      )
      .await?;
    Ok(())
  }

  async fn partner_query(&self, path: &str, sub_mchid: &str) -> Result<PartnerQueryResponse> {
    if sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param("sub_mchid must not be empty"));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("sp_mchid", &self.config.mch_id);
    serializer.append_pair("sub_mchid", sub_mchid);
    let value = self.get(&format!("{path}?{}", serializer.finish())).await?;
    Ok(serde_json::from_value(value)?)
  }

  fn partner_body(&self, request: &PartnerTransactionRequest) -> Result<Value> {
    if request.sub_mchid.trim().is_empty() {
      return Err(Error::invalid_param("sub_mchid must not be empty"));
    }
    if request.description.trim().is_empty() {
      return Err(Error::invalid_param("description must not be empty"));
    }
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.amount.total <= 0 {
      return Err(Error::invalid_param("amount.total must be positive"));
    }
    let mut body = serde_json::to_value(request)?;
    if let Value::Object(map) = &mut body {
      map
        .entry("sp_appid".to_string())
        .or_insert_with(|| json!(self.config.app_id));
      map
        .entry("sp_mchid".to_string())
        .or_insert_with(|| json!(self.config.mch_id));
    }
    Ok(body)
  }
}
