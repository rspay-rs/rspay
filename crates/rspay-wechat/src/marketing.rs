//! WeChat Pay API v3 marketing (营销) APIs.
//!
//! - 代金券 (favor coupons): batch create / start / pause / restart / list /
//!   detail / grant, coupon detail, available merchants / items, user coupons,
//!   use / refund flow download, callback URL
//! - 商家券 (busi-favor coupons): batch create / detail / budget update / info
//!   update, use, user coupons / detail, code upload, callback URL, associate /
//!   disassociate, send / return / deactivate, subsidy pay / detail
//! - 点金计划 (gold plan): status / bill page / industry filter / ad show

use rspay_core::{Error, Result};
use serde_json::{Value, json};

use crate::client::WechatClient;
use crate::models::{
  BusiFavorAssociateResponse, BusiFavorBatchDetail, BusiFavorBatchUpdateResponse,
  BusiFavorCallbackUrlResponse, BusiFavorCallbackUrlSetResponse, BusiFavorCodeUploadResponse,
  BusiFavorSendResponse, BusiFavorSubsidyPayResponse, BusiFavorTimeResponse, BusiFavorUseResponse,
  BusiFavorUserCoupon, BusiFavorUserCouponsResponse, FavorBatch, FavorBatchCreateResponse,
  FavorBatchGrantResponse, FavorBatchListResponse, FavorBatchStartResponse, FavorBatchTimeResponse,
  FavorCallbackUrlResponse, FavorCallbackUrlSetResponse, FavorDetail, FavorFlowDownloadResponse,
  FavorListResponse, FavorUserCouponsResponse, GoldPlanManageResponse, PayGiftActivityCreateResponse,
  PayGiftActivityDetailResponse, PayGiftActivityGoodsResponse, PayGiftActivityListResponse,
  PayGiftActivityMerchantAddResponse, PayGiftActivityMerchantDeleteResponse, PayGiftActivityMerchantResponse,
  PayGiftActivityTerminateResponse,
};

impl WechatClient {
  // ------------------------------------------------------------------
  // 代金券 (favor coupons)
  // ------------------------------------------------------------------

  /// `POST /v3/marketing/favor/coupon-stocks` — create a favor coupon batch.
  pub async fn favor_batch_create(&self, body: Value) -> Result<FavorBatchCreateResponse> {
    validate_marketing_body(
      &body,
      &[
        "stock_name",
        "stock_use_rule",
        "available_begin_time",
        "available_end_time",
      ],
    )?;
    let value = self.post("/v3/marketing/favor/coupon-stocks", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/favor/stocks/{stock_id}/start` — activate a favor
  /// coupon batch.
  pub async fn favor_batch_start(
    &self,
    stock_id: &str,
    stock_creator_mchid: &str,
  ) -> Result<FavorBatchStartResponse> {
    require_non_empty(stock_id, "stock_id")?;
    require_non_empty(stock_creator_mchid, "stock_creator_mchid")?;
    let value = self
      .post(
        &format!("/v3/marketing/favor/stocks/{stock_id}/start"),
        json!({ "stock_creator_mchid": stock_creator_mchid }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/favor/users/{openid}/coupons` — grant a favor coupon
  /// to a user.
  pub async fn favor_batch_grant(&self, openid: &str, body: Value) -> Result<FavorBatchGrantResponse> {
    require_non_empty(openid, "openid")?;
    validate_marketing_body(&body, &["stock_id", "stock_creator_mchid", "out_request_no"])?;
    let value = self
      .post(&format!("/v3/marketing/favor/users/{openid}/coupons"), body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/favor/stocks/{stock_id}/pause` — pause a favor coupon
  /// batch.
  pub async fn favor_batch_pause(
    &self,
    stock_id: &str,
    stock_creator_mchid: &str,
  ) -> Result<FavorBatchTimeResponse> {
    require_non_empty(stock_id, "stock_id")?;
    require_non_empty(stock_creator_mchid, "stock_creator_mchid")?;
    let value = self
      .post(
        &format!("/v3/marketing/favor/stocks/{stock_id}/pause"),
        json!({ "stock_creator_mchid": stock_creator_mchid }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/favor/stocks/{stock_id}/restart` — restart a favor
  /// coupon batch.
  pub async fn favor_batch_restart(
    &self,
    stock_id: &str,
    stock_creator_mchid: &str,
  ) -> Result<FavorBatchTimeResponse> {
    require_non_empty(stock_id, "stock_id")?;
    require_non_empty(stock_creator_mchid, "stock_creator_mchid")?;
    let value = self
      .post(
        &format!("/v3/marketing/favor/stocks/{stock_id}/restart"),
        json!({ "stock_creator_mchid": stock_creator_mchid }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/favor/stocks` — list favor coupon batches.
  pub async fn favor_batch_list(&self, query: &[(&str, &str)]) -> Result<FavorBatchListResponse> {
    let path = with_query("/v3/marketing/favor/stocks", query);
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/favor/stocks/{stock_id}` — show a favor coupon batch.
  pub async fn favor_batch_detail(&self, stock_id: &str, stock_creator_mchid: &str) -> Result<FavorBatch> {
    require_non_empty(stock_id, "stock_id")?;
    require_non_empty(stock_creator_mchid, "stock_creator_mchid")?;
    let path = with_query(
      &format!("/v3/marketing/favor/stocks/{stock_id}"),
      &[("stock_creator_mchid", stock_creator_mchid)],
    );
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/favor/users/{openid}/coupons/{coupon_id}` — show a
  /// favor coupon detail.
  pub async fn favor_detail(&self, appid: &str, coupon_id: &str, openid: &str) -> Result<FavorDetail> {
    require_non_empty(appid, "appid")?;
    require_non_empty(coupon_id, "coupon_id")?;
    require_non_empty(openid, "openid")?;
    let path = with_query(
      &format!("/v3/marketing/favor/users/{openid}/coupons/{coupon_id}"),
      &[("appid", appid)],
    );
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/favor/stocks/{stock_id}/merchants` — list merchants
  /// where the coupon batch is available.
  pub async fn favor_merchants(
    &self,
    stock_id: &str,
    stock_creator_mchid: &str,
    limit: i64,
    offset: i64,
  ) -> Result<FavorListResponse> {
    require_non_empty(stock_id, "stock_id")?;
    require_non_empty(stock_creator_mchid, "stock_creator_mchid")?;
    let path = with_query(
      &format!("/v3/marketing/favor/stocks/{stock_id}/merchants"),
      &[
        ("stock_creator_mchid", stock_creator_mchid),
        ("limit", &limit.to_string()),
        ("offset", &offset.to_string()),
      ],
    );
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/favor/stocks/{stock_id}/items` — list items where the
  /// coupon batch is available.
  pub async fn favor_items(
    &self,
    stock_id: &str,
    stock_creator_mchid: &str,
    limit: i64,
    offset: i64,
  ) -> Result<FavorListResponse> {
    require_non_empty(stock_id, "stock_id")?;
    require_non_empty(stock_creator_mchid, "stock_creator_mchid")?;
    let path = with_query(
      &format!("/v3/marketing/favor/stocks/{stock_id}/items"),
      &[
        ("stock_creator_mchid", stock_creator_mchid),
        ("limit", &limit.to_string()),
        ("offset", &offset.to_string()),
      ],
    );
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/favor/users/{openid}/coupons` — list a user's favor
  /// coupons.
  pub async fn favor_user_coupons(
    &self,
    openid: &str,
    query: &[(&str, &str)],
  ) -> Result<FavorUserCouponsResponse> {
    require_non_empty(openid, "openid")?;
    let path = with_query(&format!("/v3/marketing/favor/users/{openid}/coupons"), query);
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/favor/stocks/{stock_id}/use-flow` — download the
  /// coupon use flow file.
  pub async fn favor_use_flow(&self, stock_id: &str) -> Result<FavorFlowDownloadResponse> {
    require_non_empty(stock_id, "stock_id")?;
    let value = self
      .get(&format!("/v3/marketing/favor/stocks/{stock_id}/use-flow"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/favor/stocks/{stock_id}/refund-flow` — download the
  /// coupon refund flow file.
  pub async fn favor_refund_flow(&self, stock_id: &str) -> Result<FavorFlowDownloadResponse> {
    require_non_empty(stock_id, "stock_id")?;
    let value = self
      .get(&format!("/v3/marketing/favor/stocks/{stock_id}/refund-flow"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/favor/callbacks` — query the favor notification
  /// callback URL.
  pub async fn favor_callback_url(&self, mchid: &str) -> Result<FavorCallbackUrlResponse> {
    require_non_empty(mchid, "mchid")?;
    let path = with_query("/v3/marketing/favor/callbacks", &[("mchid", mchid)]);
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/favor/callbacks` — set the favor notification callback
  /// URL.
  pub async fn favor_callback_url_set(&self, body: Value) -> Result<FavorCallbackUrlSetResponse> {
    validate_marketing_body(&body, &["mchid", "notify_url"])?;
    let value = self.post("/v3/marketing/favor/callbacks", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // 商家券 (busi-favor coupons)
  // ------------------------------------------------------------------

  /// `POST /v3/marketing/busifavor/stocks` — create a busi-favor coupon batch.
  pub async fn busi_favor_batch_create(&self, body: Value) -> Result<FavorBatchCreateResponse> {
    validate_marketing_body(
      &body,
      &[
        "stock_name",
        "belong_merchant",
        "coupon_use_rule",
        "stock_send_rule",
        "coupon_code_mode",
      ],
    )?;
    let value = self.post("/v3/marketing/busifavor/stocks", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/busifavor/stocks/{stock_id}` — show a busi-favor batch.
  pub async fn busi_favor_batch_detail(&self, stock_id: &str) -> Result<BusiFavorBatchDetail> {
    require_non_empty(stock_id, "stock_id")?;
    let value = self
      .get(&format!("/v3/marketing/busifavor/stocks/{stock_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/busifavor/coupons/use` — redeem a user coupon.
  pub async fn busi_favor_use(&self, body: Value) -> Result<BusiFavorUseResponse> {
    validate_marketing_body(&body, &["stock_id", "coupon_code", "openid"])?;
    let value = self.post("/v3/marketing/busifavor/coupons/use", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/busifavor/users/{openid}/coupons` — list a user's
  /// busi-favor coupons.
  pub async fn busi_favor_user_coupons(
    &self,
    openid: &str,
    query: &[(&str, &str)],
  ) -> Result<BusiFavorUserCouponsResponse> {
    require_non_empty(openid, "openid")?;
    let path = with_query(&format!("/v3/marketing/busifavor/users/{openid}/coupons"), query);
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/busifavor/users/{openid}/coupons/{coupon_code}/appids/{appid}`
  /// — show a single user busi-favor coupon.
  pub async fn busi_favor_user_coupon_detail(
    &self,
    openid: &str,
    coupon_code: &str,
    appid: &str,
  ) -> Result<BusiFavorUserCoupon> {
    require_non_empty(openid, "openid")?;
    require_non_empty(coupon_code, "coupon_code")?;
    require_non_empty(appid, "appid")?;
    let value = self
      .get(&format!(
        "/v3/marketing/busifavor/users/{openid}/coupons/{coupon_code}/appids/{appid}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/busifavor/stocks/{stock_id}/couponcodes` — upload
  /// pre-generated coupon codes.
  pub async fn busi_favor_code_upload(
    &self,
    stock_id: &str,
    body: Value,
  ) -> Result<BusiFavorCodeUploadResponse> {
    require_non_empty(stock_id, "stock_id")?;
    validate_marketing_body(&body, &["coupon_code_list"])?;
    let value = self
      .post(
        &format!("/v3/marketing/busifavor/stocks/{stock_id}/couponcodes"),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/busifavor/callbacks` — set the busi-favor event
  /// notification callback URL.
  pub async fn busi_favor_callback_url_set(&self, body: Value) -> Result<BusiFavorCallbackUrlSetResponse> {
    validate_marketing_body(&body, &["mchid", "notify_url"])?;
    let value = self.post("/v3/marketing/busifavor/callbacks", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/busifavor/callbacks` — query the busi-favor event
  /// notification callback URL.
  pub async fn busi_favor_callback_url(&self, mchid: &str) -> Result<BusiFavorCallbackUrlResponse> {
    require_non_empty(mchid, "mchid")?;
    let path = with_query("/v3/marketing/busifavor/callbacks", &[("mchid", mchid)]);
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/busifavor/coupons/associate` — associate a coupon
  /// with an order.
  pub async fn busi_favor_associate(&self, body: Value) -> Result<BusiFavorAssociateResponse> {
    validate_marketing_body(&body, &["stock_id", "coupon_code", "out_trade_no"])?;
    let value = self
      .post("/v3/marketing/busifavor/coupons/associate", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/busifavor/coupons/disassociate` — disassociate a
  /// coupon from an order.
  pub async fn busi_favor_disassociate(&self, body: Value) -> Result<BusiFavorAssociateResponse> {
    validate_marketing_body(&body, &["stock_id", "coupon_code", "out_trade_no"])?;
    let value = self
      .post("/v3/marketing/busifavor/coupons/disassociate", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PATCH /v3/marketing/busifavor/stocks/{stock_id}/budget` — update a
  /// batch's budget.
  pub async fn busi_favor_batch_update(
    &self,
    stock_id: &str,
    body: Value,
  ) -> Result<BusiFavorBatchUpdateResponse> {
    require_non_empty(stock_id, "stock_id")?;
    let value = self
      .patch(&format!("/v3/marketing/busifavor/stocks/{stock_id}/budget"), body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PATCH /v3/marketing/busifavor/stocks/{stock_id}` — update a batch's
  /// basic info.
  pub async fn busi_favor_info_update(&self, stock_id: &str, body: Value) -> Result<()> {
    require_non_empty(stock_id, "stock_id")?;
    self
      .patch_no_content(&format!("/v3/marketing/busifavor/stocks/{stock_id}"), body)
      .await
  }

  /// `POST /v3/marketing/busifavor/coupons/{card_id}/send` — send a
  /// consumption card.
  pub async fn busi_favor_send(&self, card_id: &str, body: Value) -> Result<BusiFavorSendResponse> {
    require_non_empty(card_id, "card_id")?;
    validate_marketing_body(&body, &["openid", "stock_id"])?;
    let value = self
      .post(&format!("/v3/marketing/busifavor/coupons/{card_id}/send"), body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/busifavor/coupons/return` — return a coupon.
  pub async fn busi_favor_return(&self, body: Value) -> Result<BusiFavorTimeResponse> {
    validate_marketing_body(&body, &["stock_id", "coupon_code", "openid"])?;
    let value = self.post("/v3/marketing/busifavor/coupons/return", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/busifavor/coupons/deactivate` — deactivate a coupon.
  pub async fn busi_favor_deactivate(&self, body: Value) -> Result<BusiFavorTimeResponse> {
    validate_marketing_body(&body, &["stock_id", "coupon_code", "openid"])?;
    let value = self
      .post("/v3/marketing/busifavor/coupons/deactivate", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/busifavor/subsidy/pay-receipts` — pay a marketing
  /// subsidy.
  pub async fn busi_favor_subsidy_pay(&self, body: Value) -> Result<BusiFavorSubsidyPayResponse> {
    validate_marketing_body(
      &body,
      &[
        "subsidy_receipt_id",
        "stock_id",
        "coupon_code",
        "transaction_id",
        "payer_merchant",
        "payee_merchant",
        "amount",
      ],
    )?;
    let value = self
      .post("/v3/marketing/busifavor/subsidy/pay-receipts", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/busifavor/subsidy/pay-receipts/{subsidy_receipt_id}` —
  /// show a marketing subsidy payment.
  pub async fn busi_favor_subsidy_pay_detail(
    &self,
    subsidy_receipt_id: &str,
  ) -> Result<BusiFavorSubsidyPayResponse> {
    require_non_empty(subsidy_receipt_id, "subsidy_receipt_id")?;
    let value = self
      .get(&format!(
        "/v3/marketing/busifavor/subsidy/pay-receipts/{subsidy_receipt_id}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // 支付有礼 (pay-gift activity)
  // ------------------------------------------------------------------

  /// `POST /v3/marketing/paygiftactivity/unique-threshold-activity` — create a
  /// full-amount pay-gift activity (支付有礼).
  pub async fn pay_gift_activity_create(&self, body: Value) -> Result<PayGiftActivityCreateResponse> {
    validate_marketing_body(&body, &["activity_base_info", "award_send_rule"])?;
    let value = self
      .post("/v3/marketing/paygiftactivity/unique-threshold-activity", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/paygiftactivity/activities` — list pay-gift activities.
  pub async fn pay_gift_activity_list(&self, query: &[(&str, &str)]) -> Result<PayGiftActivityListResponse> {
    let path = with_query("/v3/marketing/paygiftactivity/activities", query);
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/paygiftactivity/activities/{activity_id}` — show a
  /// pay-gift activity.
  pub async fn pay_gift_activity_detail(&self, activity_id: &str) -> Result<PayGiftActivityDetailResponse> {
    require_non_empty(activity_id, "activity_id")?;
    let value = self
      .get(&format!("/v3/marketing/paygiftactivity/activities/{activity_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/paygiftactivity/activities/{activity_id}/goods` — list
  /// the goods of a pay-gift activity.
  pub async fn pay_gift_activity_goods(
    &self,
    activity_id: &str,
    query: &[(&str, &str)],
  ) -> Result<PayGiftActivityGoodsResponse> {
    require_non_empty(activity_id, "activity_id")?;
    let path = with_query(
      &format!("/v3/marketing/paygiftactivity/activities/{activity_id}/goods"),
      query,
    );
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/paygiftactivity/activities/{activity_id}/terminate` —
  /// terminate a pay-gift activity.
  pub async fn pay_gift_activity_terminate(
    &self,
    activity_id: &str,
  ) -> Result<PayGiftActivityTerminateResponse> {
    require_non_empty(activity_id, "activity_id")?;
    let value = self
      .post(
        &format!("/v3/marketing/paygiftactivity/activities/{activity_id}/terminate"),
        json!({}),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/paygiftactivity/activities/{activity_id}/merchants` —
  /// list the merchants of a pay-gift activity.
  pub async fn pay_gift_activity_merchants(
    &self,
    activity_id: &str,
    query: &[(&str, &str)],
  ) -> Result<PayGiftActivityMerchantResponse> {
    require_non_empty(activity_id, "activity_id")?;
    let path = with_query(
      &format!("/v3/marketing/paygiftactivity/activities/{activity_id}/merchants"),
      query,
    );
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/paygiftactivity/activities/{activity_id}/merchants/add`
  /// — add merchants to a pay-gift activity.
  pub async fn pay_gift_activity_merchant_add(
    &self,
    activity_id: &str,
    body: Value,
  ) -> Result<PayGiftActivityMerchantAddResponse> {
    require_non_empty(activity_id, "activity_id")?;
    validate_marketing_body(&body, &["merchant_id_list", "add_request_no"])?;
    let value = self
      .post(
        &format!("/v3/marketing/paygiftactivity/activities/{activity_id}/merchants/add"),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/paygiftactivity/activities/{activity_id}/merchants/delete`
  /// — remove merchants from a pay-gift activity.
  pub async fn pay_gift_activity_merchant_delete(
    &self,
    activity_id: &str,
    body: Value,
  ) -> Result<PayGiftActivityMerchantDeleteResponse> {
    require_non_empty(activity_id, "activity_id")?;
    validate_marketing_body(&body, &["merchant_id_list", "delete_request_no"])?;
    let value = self
      .post(
        &format!("/v3/marketing/paygiftactivity/activities/{activity_id}/merchants/delete"),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // 点金计划 (gold plan)
  // ------------------------------------------------------------------

  /// `POST /v3/goldplan/merchants/changegoldplanstatus` — enable or disable the
  /// gold plan for a sub-merchant.
  pub async fn gold_plan_manage(&self, body: Value) -> Result<GoldPlanManageResponse> {
    validate_marketing_body(&body, &["sub_mchid", "operation_type"])?;
    let value = self
      .post("/v3/goldplan/merchants/changegoldplanstatus", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/goldplan/merchants/changecustompagestatus` — enable or disable
  /// the custom bill page for a sub-merchant.
  pub async fn gold_plan_bill_manage(&self, body: Value) -> Result<GoldPlanManageResponse> {
    validate_marketing_body(&body, &["sub_mchid", "operation_type"])?;
    let value = self
      .post("/v3/goldplan/merchants/changecustompagestatus", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/goldplan/merchants/set-advertising-industry-filter` — set the
  /// industry filter for ad display.
  pub async fn gold_plan_filter_manage(&self, body: Value) -> Result<()> {
    validate_marketing_body(&body, &["sub_mchid", "ad_industry_id"])?;
    self
      .post_no_content("/v3/goldplan/merchants/set-advertising-industry-filter", body)
      .await
  }

  /// `PATCH /v3/goldplan/merchants/open-advertising-show` — enable ad display
  /// for a sub-merchant.
  pub async fn gold_plan_open_ad_show(&self, body: Value) -> Result<()> {
    validate_marketing_body(&body, &["sub_mchid"])?;
    self
      .patch_no_content("/v3/goldplan/merchants/open-advertising-show", body)
      .await
  }

  /// `PATCH /v3/goldplan/merchants/close-advertising-show` — disable ad display
  /// for a sub-merchant.
  pub async fn gold_plan_close_ad_show(&self, body: Value) -> Result<()> {
    validate_marketing_body(&body, &["sub_mchid"])?;
    self
      .patch_no_content("/v3/goldplan/merchants/close-advertising-show", body)
      .await
  }
}

fn require_non_empty(value: &str, name: &str) -> Result<()> {
  if value.trim().is_empty() {
    return Err(Error::invalid_param(format!("{name} must not be empty")));
  }
  Ok(())
}

fn validate_marketing_body(body: &Value, required: &[&str]) -> Result<()> {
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
