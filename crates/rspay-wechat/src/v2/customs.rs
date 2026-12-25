//! WeChat Pay v2 customs declaration (海关申报) APIs.
//!
//! - `POST /cgi-bin/mch/customs/customdeclareorder` — submit customs
//!   declaration information
//! - `POST /cgi-bin/mch/customs/customdeclarequery` — query a declaration
//! - `POST /cgi-bin/mch/newcustoms/customdeclareredeclare` — re-declare an
//!   order rejected by customs

use std::collections::BTreeMap;

use rspay_core::{Error, Result};

use crate::v2::client::{RequestOptions, WechatV2Client, endpoints};
use crate::v2::models::{
  CustomsDeclareOrderRequest, CustomsDeclareOrderResponse, CustomsDeclareQueryRequest,
  CustomsDeclareQueryResponse, CustomsRedeclareRequest, CustomsRedeclareResponse, CustomsSubOrder,
};

impl WechatV2Client {
  /// `POST /cgi-bin/mch/customs/customdeclareorder` — submit customs
  /// declaration information for an order.
  pub async fn customs_declare_order(
    &self,
    request: &CustomsDeclareOrderRequest,
  ) -> Result<CustomsDeclareOrderResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.transaction_id.trim().is_empty() {
      return Err(Error::invalid_param("transaction_id must not be empty"));
    }
    if request.customs.trim().is_empty() {
      return Err(Error::invalid_param("customs must not be empty"));
    }
    if request.mch_customs_no.trim().is_empty() {
      return Err(Error::invalid_param("mch_customs_no must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::CUSTOMS_DECLARE_ORDER,
        fields,
        RequestOptions::default().no_nonce_str(),
      )
      .await
  }

  /// `POST /cgi-bin/mch/customs/customdeclarequery` — query the customs
  /// declaration state of an order.
  pub async fn customs_declare_query(
    &self,
    request: &CustomsDeclareQueryRequest,
  ) -> Result<CustomsDeclareQueryResponse> {
    if request.customs.trim().is_empty() {
      return Err(Error::invalid_param("customs must not be empty"));
    }
    if request.out_trade_no.is_none()
      && request.transaction_id.is_none()
      && request.sub_order_no.is_none()
      && request.sub_order_id.is_none()
    {
      return Err(Error::invalid_param(
        "one of out_trade_no, transaction_id, sub_order_no or sub_order_id is required",
      ));
    }
    let fields = serde_json::to_value(request)?;
    let map = self
      .send_xml(
        endpoints::CUSTOMS_DECLARE_QUERY,
        fields,
        RequestOptions::default().no_nonce_str(),
      )
      .await?;
    let mut response: CustomsDeclareQueryResponse = serde_json::from_value(serde_json::to_value(&map)?)?;
    response.sub_orders = parse_sub_orders(&map);
    Ok(response)
  }

  /// `POST /cgi-bin/mch/newcustoms/customdeclareredeclare` — re-declare an
  /// order rejected by customs.
  pub async fn customs_redeclare_order(
    &self,
    request: &CustomsRedeclareRequest,
  ) -> Result<CustomsRedeclareResponse> {
    if request.out_trade_no.is_none() && request.transaction_id.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and transaction_id must not both be empty",
      ));
    }
    if request.customs.trim().is_empty() {
      return Err(Error::invalid_param("customs must not be empty"));
    }
    if request.mch_customs_no.trim().is_empty() {
      return Err(Error::invalid_param("mch_customs_no must not be empty"));
    }
    let fields = serde_json::to_value(request)?;
    self
      .call(
        endpoints::CUSTOMS_REDECLARE_ORDER,
        fields,
        RequestOptions::default().no_nonce_str(),
      )
      .await
  }
}

/// Extract indexed `sub_order_no_{n}` / `state_{n}` fields into a list.
fn parse_sub_orders(map: &BTreeMap<String, String>) -> Vec<CustomsSubOrder> {
  let mut max_index: Option<usize> = None;
  for key in map.keys() {
    if let Some(rest) = key.strip_prefix("sub_order_no_")
      && let Ok(index) = rest.parse::<usize>()
    {
      max_index = Some(max_index.map_or(index, |current| current.max(index)));
    }
  }
  let count = map
    .get("count")
    .and_then(|s| s.parse::<usize>().ok())
    .unwrap_or(0);
  let limit = max_index.map_or(count, |index| index + 1);
  (0..limit)
    .map(|index| {
      let get = |name: &str| map.get(&format!("{name}_{index}")).cloned().unwrap_or_default();
      CustomsSubOrder {
        sub_order_no: get("sub_order_no"),
        sub_order_id: get("sub_order_id"),
        mch_customs_no: get("mch_customs_no"),
        customs: get("customs"),
        fee_type: get("fee_type"),
        order_fee: get("order_fee"),
        duty: get("duty"),
        transport_fee: get("transport_fee"),
        product_fee: get("product_fee"),
        state: get("state"),
        explanation: get("explanation"),
        modify_time: get("modify_time"),
        cert_check_result: get("cert_check_result"),
      }
    })
    .collect()
}
