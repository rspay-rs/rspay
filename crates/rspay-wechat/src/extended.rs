//! WeChat Pay API v3 extended service APIs.
//!
//! Covers payment extras (付款码支付 / 撤销 / 异常退款), partner pay-score,
//! discount card (先享卡), smart guide (支付即服务), business circle (智慧商圈),
//! vehicle parking (停车服务), partnerships (合作营销), violation notifications,
//! merchant limitations, media upload/download, bank search (银行组件), palm
//! service (掌纹支付), medical insurance (医保支付), profit-sharing extras,
//! bills and income records, partner transfers (服务商转账), and papay
//! contract pay notification.

use rand::RngExt;
use rspay_core::{Error, Result};
use serde_json::{Value, json};

use crate::client::WechatClient;
use crate::models::{
  AbnormalRefundRequest, BankCityListResponse, BankProvinceListResponse, BankSearchResponse,
  BillDownloadResponse, BillQuery, BusinessAuthPointsQueryResponse, BusinessPointsStatusQueryResponse,
  CodePayResponse, CodePayReverseResponse, DiscountCardApplyResponse, DiscountCardQueryResponse,
  EcommerceBillDetail, EcommerceFundFlowBillResponse, H5Response, MarketMediaUploadResponse,
  MedInsOrderResponse, MedInsQueryOrderResponse, MediaUploadResponse, MerchantIncomeRecordResponse,
  MerchantLimitationsResponse, PalmServiceOpenidQueryResponse, PalmServicePreAuthorizeResponse,
  PartnerCodePayResponse, PartnerCodePayReverseResponse, PartnerTransferDetailInfo,
  PartnerTransferQueryResponse, PartnerTransferResponse, PartnershipsBuildResponse, PartnershipsListResponse,
  PartnershipsTerminateResponse, ProfitSharingMerchantConfigsResponse, ProfitSharingUnsplitAmountResponse,
  RefundOrderResponse, ScoreOrderPartnerCompleteRequest, ScoreOrderPartnerCreateRequest, ScoreOrderResponse,
  SmartGuideQueryResponse, SmartGuideRegResponse, TransferElecsignQueryResponse, TransferElecsignRequest,
  TransferElecsignResponse, VehicleParkingInResponse, VehicleParkingOrderResponse,
  VehicleParkingQueryResponse, ViolationNotifyUrlResponse, WithdrawErrBillQuery, WithdrawErrBillResponse,
};
use crate::sign::{ScorePayParams, score_pay_params};

impl WechatClient {
  // ------------------------------------------------------------------
  // Payment extras (付款码支付 / 撤销 / 异常退款)
  // ------------------------------------------------------------------

  /// `POST /v3/pay/transactions/codepay` — barcode payment.
  ///
  /// `mchid` and `appid` default to the configured merchant values when absent.
  pub async fn code_pay(&self, body: Value) -> Result<CodePayResponse> {
    validate_body(&body, &["out_trade_no", "description", "auth_code", "amount"])?;
    let mut body = body;
    if let Value::Object(map) = &mut body {
      map
        .entry("mchid".to_string())
        .or_insert_with(|| json!(self.config.mch_id));
      map
        .entry("appid".to_string())
        .or_insert_with(|| json!(self.config.app_id));
    }
    let value = self.post("/v3/pay/transactions/codepay", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/pay/transactions/out-trade-no/{out_trade_no}/reverse` — reverse
  /// a barcode payment.
  pub async fn code_pay_reverse(&self, out_trade_no: &str, body: Value) -> Result<CodePayReverseResponse> {
    require_non_empty(out_trade_no, "out_trade_no")?;
    let mut body = body;
    if let Value::Object(map) = &mut body {
      map
        .entry("mchid".to_string())
        .or_insert_with(|| json!(self.config.mch_id));
      map
        .entry("appid".to_string())
        .or_insert_with(|| json!(self.config.app_id));
    }
    let value = self
      .post(
        &format!("/v3/pay/transactions/out-trade-no/{out_trade_no}/reverse"),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/pay/partner/transactions/codepay` — partner barcode payment.
  ///
  /// `sp_mchid` and `sp_appid` default to the configured merchant values when
  /// absent.
  pub async fn partner_code_pay(&self, body: Value) -> Result<PartnerCodePayResponse> {
    validate_body(
      &body,
      &["sub_mchid", "out_trade_no", "description", "auth_code", "amount"],
    )?;
    let mut body = body;
    if let Value::Object(map) = &mut body {
      map
        .entry("sp_mchid".to_string())
        .or_insert_with(|| json!(self.config.mch_id));
      map
        .entry("sp_appid".to_string())
        .or_insert_with(|| json!(self.config.app_id));
    }
    let value = self.post("/v3/pay/partner/transactions/codepay", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/pay/partner/transactions/out-trade-no/{out_trade_no}/reverse` —
  /// reverse a partner barcode payment.
  pub async fn partner_code_pay_reverse(
    &self,
    out_trade_no: &str,
    body: Value,
  ) -> Result<PartnerCodePayReverseResponse> {
    require_non_empty(out_trade_no, "out_trade_no")?;
    let mut body = body;
    if let Value::Object(map) = &mut body {
      map
        .entry("sp_mchid".to_string())
        .or_insert_with(|| json!(self.config.mch_id));
      map
        .entry("sp_appid".to_string())
        .or_insert_with(|| json!(self.config.app_id));
    }
    let value = self
      .post(
        &format!("/v3/pay/partner/transactions/out-trade-no/{out_trade_no}/reverse"),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/refund/domestic/refunds/{refund_id}/apply-abnormal-refund` —
  /// apply for an abnormal refund (异常退款).
  pub async fn abnormal_refund(
    &self,
    refund_id: &str,
    request: &AbnormalRefundRequest,
  ) -> Result<RefundOrderResponse> {
    require_non_empty(refund_id, "refund_id")?;
    require_non_empty(&request.refund_type, "type")?;
    if request.refund_type == "USER_BANK_CARD" {
      if request
        .bank_type
        .as_deref()
        .is_none_or(|value| value.trim().is_empty())
      {
        return Err(Error::invalid_param("bank_type must not be empty"));
      }
      if request
        .bank_account
        .as_deref()
        .is_none_or(|value| value.trim().is_empty())
      {
        return Err(Error::invalid_param("bank_account must not be empty"));
      }
      if request
        .real_name
        .as_deref()
        .is_none_or(|value| value.trim().is_empty())
      {
        return Err(Error::invalid_param("real_name must not be empty"));
      }
    }
    let body = serde_json::to_value(request)?;
    let value = self
      .post(
        &format!("/v3/refund/domestic/refunds/{refund_id}/apply-abnormal-refund"),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Partner pay score (服务商支付分)
  // ------------------------------------------------------------------

  /// `POST /v3/payscore/partner/serviceorder` — create a partner pay-score
  /// order.
  pub async fn score_order_partner_create(
    &self,
    request: &ScoreOrderPartnerCreateRequest,
  ) -> Result<ScoreOrderResponse> {
    require_non_empty(&request.service_id, "service_id")?;
    require_non_empty(&request.sub_mchid, "sub_mchid")?;
    require_non_empty(&request.out_order_no, "out_order_no")?;
    require_non_empty(&request.service_introduction, "service_introduction")?;
    if request.post_payments.is_empty() && request.total_amount.is_none() {
      return Err(Error::invalid_param(
        "post_payments must not be empty when total_amount is not provided",
      ));
    }
    let body = serde_json::to_value(request)?;
    let value = self.post("/v3/payscore/partner/serviceorder", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/payscore/partner/serviceorder` — query a partner pay-score order
  /// by `out_order_no` or `query_id`.
  pub async fn score_order_partner_query(
    &self,
    service_id: &str,
    sub_mchid: &str,
    order_no: &str,
    by_query_id: bool,
  ) -> Result<ScoreOrderResponse> {
    require_non_empty(service_id, "service_id")?;
    require_non_empty(sub_mchid, "sub_mchid")?;
    require_non_empty(order_no, "order_no")?;
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("service_id", service_id);
    serializer.append_pair("sub_mchid", sub_mchid);
    serializer.append_pair(if by_query_id { "query_id" } else { "out_order_no" }, order_no);
    let value = self
      .get(&format!(
        "/v3/payscore/partner/serviceorder?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/payscore/partner/serviceorder/{out_order_no}/cancel` — cancel a
  /// partner pay-score order.
  pub async fn score_order_partner_cancel(
    &self,
    out_order_no: &str,
    service_id: &str,
    sub_mchid: &str,
    reason: &str,
  ) -> Result<()> {
    require_non_empty(out_order_no, "out_order_no")?;
    require_non_empty(service_id, "service_id")?;
    require_non_empty(sub_mchid, "sub_mchid")?;
    require_non_empty(reason, "reason")?;
    self
      .post_no_content(
        &format!("/v3/payscore/partner/serviceorder/{out_order_no}/cancel"),
        json!({ "service_id": service_id, "sub_mchid": sub_mchid, "reason": reason }),
      )
      .await
  }

  /// `POST /v3/payscore/partner/serviceorder/{out_order_no}/complete` — complete
  /// a partner pay-score order.
  pub async fn score_order_partner_complete(
    &self,
    out_order_no: &str,
    request: &ScoreOrderPartnerCompleteRequest,
  ) -> Result<()> {
    require_non_empty(out_order_no, "out_order_no")?;
    require_non_empty(&request.service_id, "service_id")?;
    require_non_empty(&request.sub_mchid, "sub_mchid")?;
    if request.total_amount < 0 {
      return Err(Error::invalid_param("total_amount must be non-negative"));
    }
    let body = serde_json::to_value(request)?;
    self
      .post_no_content(
        &format!("/v3/payscore/partner/serviceorder/{out_order_no}/complete"),
        body,
      )
      .await
  }

  /// Build the signed parameters for WeChat Pay Score confirmation
  /// (`mch_id=..&nonce_str=..&package=..&sign_type=HMAC-SHA256&timestamp=..&key=APIv3Key`).
  ///
  /// `package` is the `package` string returned by the pay-score APIs (e.g.
  /// `prepay_id=...` or the mini-program package).
  pub fn score_pay_params(&self, package: &str) -> Result<ScorePayParams> {
    require_non_empty(package, "package")?;
    let timestamp = chrono::Utc::now().timestamp();
    let nonce = random_nonce();
    score_pay_params(
      self.config.api_v3_key_bytes(),
      &self.config.mch_id,
      package,
      timestamp,
      &nonce,
    )
  }

  // ------------------------------------------------------------------
  // Discount card (先享卡)
  // ------------------------------------------------------------------

  /// `POST /v3/discount-card/cards` — pre-apply for a discount card.
  pub async fn discount_card_apply(&self, body: Value) -> Result<DiscountCardApplyResponse> {
    validate_body(&body, &["out_card_code", "card_template_id"])?;
    let value = self.post("/v3/discount-card/cards", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/discount-card/cards/{out_card_code}/add-user-records` — add a
  /// user record (objective completion / reward usage) to a discount card.
  pub async fn discount_card_add_user(&self, out_card_code: &str, body: Value) -> Result<()> {
    require_non_empty(out_card_code, "out_card_code")?;
    self
      .post_no_content(
        &format!("/v3/discount-card/cards/{out_card_code}/add-user-records"),
        body,
      )
      .await
  }

  /// `GET /v3/discount-card/cards/{out_card_code}` — query a discount card.
  pub async fn discount_card_query(&self, out_card_code: &str) -> Result<DiscountCardQueryResponse> {
    require_non_empty(out_card_code, "out_card_code")?;
    let value = self
      .get(&format!("/v3/discount-card/cards/{out_card_code}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Smart guide (支付即服务)
  // ------------------------------------------------------------------

  /// `POST /v3/smartguide/guides` — register a service guide.
  pub async fn smart_guide_reg(&self, body: Value) -> Result<SmartGuideRegResponse> {
    validate_body(&body, &["store_id", "name", "mobile"])?;
    let value = self.post("/v3/smartguide/guides", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/smartguide/guides/{guide_id}/assign` — assign a service guide to
  /// an order.
  pub async fn smart_guide_assign(&self, guide_id: &str, out_trade_no: &str) -> Result<()> {
    require_non_empty(guide_id, "guide_id")?;
    require_non_empty(out_trade_no, "out_trade_no")?;
    self
      .post_no_content(
        &format!("/v3/smartguide/guides/{guide_id}/assign"),
        json!({ "out_trade_no": out_trade_no }),
      )
      .await
  }

  /// `GET /v3/smartguide/guides` — query service guides.
  pub async fn smart_guide_query(&self, query: &[(&str, &str)]) -> Result<SmartGuideQueryResponse> {
    let value = self.get(&with_query("/v3/smartguide/guides", query)).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PATCH /v3/smartguide/guides/{guide_id}` — update a service guide.
  pub async fn smart_guide_update(&self, guide_id: &str, body: Value) -> Result<()> {
    require_non_empty(guide_id, "guide_id")?;
    self
      .patch_no_content(&format!("/v3/smartguide/guides/{guide_id}"), body)
      .await
  }

  // ------------------------------------------------------------------
  // Business circle (智慧商圈)
  // ------------------------------------------------------------------

  /// `POST /v3/businesscircle/points/notify` — sync business-circle points.
  pub async fn business_points_sync(&self, body: Value) -> Result<()> {
    self
      .post_no_content("/v3/businesscircle/points/notify", body)
      .await
  }

  /// `GET /v3/businesscircle/user-authorizations/{openid}` — query a user's
  /// business-circle points authorization.
  pub async fn business_auth_points_query(
    &self,
    openid: &str,
    query: &[(&str, &str)],
  ) -> Result<BusinessAuthPointsQueryResponse> {
    require_non_empty(openid, "openid")?;
    let value = self
      .get(&with_query(
        &format!("/v3/businesscircle/user-authorizations/{openid}"),
        query,
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/businesscircle/users/{openid}/points/commit_status` — query a
  /// member's pending points commit status.
  pub async fn business_points_status_query(
    &self,
    openid: &str,
    query: &[(&str, &str)],
  ) -> Result<BusinessPointsStatusQueryResponse> {
    require_non_empty(openid, "openid")?;
    let value = self
      .get(&with_query(
        &format!("/v3/businesscircle/users/{openid}/points/commit_status"),
        query,
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/businesscircle/parkings` — sync business-circle parking status.
  pub async fn business_parking_sync(&self, body: Value) -> Result<()> {
    self.post_no_content("/v3/businesscircle/parkings", body).await
  }

  // ------------------------------------------------------------------
  // Vehicle parking (停车服务)
  // ------------------------------------------------------------------

  /// `GET /v3/vehicle/parking/services/find` — query plate parking service
  /// opening info.
  pub async fn vehicle_parking_query(&self, query: &[(&str, &str)]) -> Result<VehicleParkingQueryResponse> {
    let value = self
      .get(&with_query("/v3/vehicle/parking/services/find", query))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/vehicle/parking/parkings` — create a parking entry.
  pub async fn vehicle_parking_in(&self, body: Value) -> Result<VehicleParkingInResponse> {
    let value = self.post("/v3/vehicle/parking/parkings", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/vehicle/transactions/parking` — accept a parking fee.
  pub async fn vehicle_parking_fee(&self, body: Value) -> Result<VehicleParkingOrderResponse> {
    let value = self.post("/v3/vehicle/transactions/parking", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/vehicle/transactions/out-trade-no/{out_trade_no}` — query a
  /// parking fee order.
  pub async fn vehicle_parking_order(
    &self,
    out_trade_no: &str,
    query: &[(&str, &str)],
  ) -> Result<VehicleParkingOrderResponse> {
    require_non_empty(out_trade_no, "out_trade_no")?;
    let value = self
      .get(&with_query(
        &format!("/v3/vehicle/transactions/out-trade-no/{out_trade_no}"),
        query,
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Partnerships (合作营销)
  // ------------------------------------------------------------------

  /// `POST /v3/marketing/partnerships/build` — build a partnership.
  pub async fn partnerships_build(
    &self,
    idempotency_key: &str,
    body: Value,
  ) -> Result<PartnershipsBuildResponse> {
    require_non_empty(idempotency_key, "idempotency_key")?;
    let value = self
      .post_with_headers(
        "/v3/marketing/partnerships/build",
        body,
        &[("Idempotency-Key", idempotency_key)],
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/marketing/partnerships/terminate` — terminate a partnership.
  pub async fn partnerships_terminate(
    &self,
    idempotency_key: &str,
    body: Value,
  ) -> Result<PartnershipsTerminateResponse> {
    require_non_empty(idempotency_key, "idempotency_key")?;
    let value = self
      .post_with_headers(
        "/v3/marketing/partnerships/terminate",
        body,
        &[("Idempotency-Key", idempotency_key)],
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/marketing/partnerships` — list partnerships.
  pub async fn partnerships_list(&self, query: &[(&str, &str)]) -> Result<PartnershipsListResponse> {
    let value = self.get(&with_query("/v3/marketing/partnerships", query)).await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Violation notifications and merchant limitations
  // ------------------------------------------------------------------

  /// `POST /v3/merchant-risk-manage/violation-notifications` — create the
  /// merchant violation notification callback URL.
  pub async fn violation_notify_url_create(&self, url: &str) -> Result<ViolationNotifyUrlResponse> {
    require_non_empty(url, "url")?;
    let value = self
      .post(
        "/v3/merchant-risk-manage/violation-notifications",
        json!({ "notify_url": url }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchant-risk-manage/violation-notifications` — query the
  /// violation notification callback URL.
  pub async fn violation_notify_url_query(&self) -> Result<ViolationNotifyUrlResponse> {
    let value = self
      .get("/v3/merchant-risk-manage/violation-notifications")
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PUT /v3/merchant-risk-manage/violation-notifications` — update the
  /// violation notification callback URL.
  pub async fn violation_notify_url_update(&self, url: &str) -> Result<ViolationNotifyUrlResponse> {
    require_non_empty(url, "url")?;
    let value = self
      .put(
        "/v3/merchant-risk-manage/violation-notifications",
        json!({ "notify_url": url }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `DELETE /v3/merchant-risk-manage/violation-notifications` — delete the
  /// violation notification callback URL.
  pub async fn violation_notify_url_delete(&self) -> Result<()> {
    self
      .delete_no_content("/v3/merchant-risk-manage/violation-notifications")
      .await
  }

  /// `GET /v3/mch-operation-manage/merchant-limitations/sub-mchid/{sub_mchid}` —
  /// query the limitation (管控) list of a sub-merchant.
  pub async fn merchant_limitations(&self, sub_mchid: &str) -> Result<MerchantLimitationsResponse> {
    require_non_empty(sub_mchid, "sub_mchid")?;
    let value = self
      .get(&format!(
        "/v3/mch-operation-manage/merchant-limitations/sub-mchid/{sub_mchid}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Media upload / download
  // ------------------------------------------------------------------

  /// `POST /v3/merchant/media/upload` — upload an image (max 2 MB).
  pub async fn media_upload_image(
    &self,
    file_name: &str,
    sha256: &str,
    content_type: &str,
    image_bytes: &[u8],
  ) -> Result<MediaUploadResponse> {
    require_non_empty(file_name, "file_name")?;
    require_non_empty(sha256, "sha256")?;
    if image_bytes.is_empty() {
      return Err(Error::invalid_param("image_bytes must not be empty"));
    }
    let meta = json!({ "filename": file_name, "sha256": sha256 });
    let value = self
      .post_multipart(
        "/v3/merchant/media/upload",
        &meta,
        file_name,
        content_type,
        image_bytes,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/merchant/media/video_upload` — upload a video (max 5 MB).
  pub async fn media_upload_video(
    &self,
    file_name: &str,
    sha256: &str,
    content_type: &str,
    video_bytes: &[u8],
  ) -> Result<MediaUploadResponse> {
    require_non_empty(file_name, "file_name")?;
    require_non_empty(sha256, "sha256")?;
    if video_bytes.is_empty() {
      return Err(Error::invalid_param("video_bytes must not be empty"));
    }
    let meta = json!({ "filename": file_name, "sha256": sha256 });
    let value = self
      .post_multipart(
        "/v3/merchant/media/video_upload",
        &meta,
        file_name,
        content_type,
        video_bytes,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchant/media/...` — download a media file from a WeChat media
  /// URL (only the path and query are signed).
  pub async fn media_download_image(&self, media_url: &str) -> Result<Vec<u8>> {
    require_non_empty(media_url, "media_url")?;
    let parsed =
      reqwest::Url::parse(media_url).map_err(|e| Error::invalid_param(format!("invalid media url: {e}")))?;
    let mut path_and_query = parsed.path().to_string();
    if let Some(query) = parsed.query() {
      path_and_query.push('?');
      path_and_query.push_str(query);
    }
    let (_, _, body) = self
      .request_bytes(reqwest::Method::GET, &path_and_query, true)
      .await?;
    Ok(body)
  }

  /// `POST /v3/marketing/favor/media/image-upload` — upload a marketing image
  /// (max 2 MB).
  pub async fn favor_media_upload_image(
    &self,
    file_name: &str,
    sha256: &str,
    content_type: &str,
    image_bytes: &[u8],
  ) -> Result<MarketMediaUploadResponse> {
    require_non_empty(file_name, "file_name")?;
    require_non_empty(sha256, "sha256")?;
    if image_bytes.is_empty() {
      return Err(Error::invalid_param("image_bytes must not be empty"));
    }
    let meta = json!({ "filename": file_name, "sha256": sha256 });
    let value = self
      .post_multipart(
        "/v3/marketing/favor/media/image-upload",
        &meta,
        file_name,
        content_type,
        image_bytes,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Bank search (银行组件)
  // ------------------------------------------------------------------

  /// `GET /v3/capital/capitallhh/banks/search-banks-by-bank-account` — query
  /// the bank of a personal bank card number.
  ///
  /// `account_number` must be RSA-OAEP encrypted by the caller.
  pub async fn bank_search_bank(&self, account_number: &str) -> Result<BankSearchResponse> {
    require_non_empty(account_number, "account_number")?;
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("account_number", account_number);
    let value = self
      .get(&format!(
        "/v3/capital/capitallhh/banks/search-banks-by-bank-account?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/capital/capitallhh/banks/personal-banking` — list banks
  /// supporting personal accounts.
  pub async fn bank_search_personal_list(&self, limit: i64, offset: i64) -> Result<BankSearchResponse> {
    let limit = if limit <= 0 { 20 } else { limit };
    let query = [("limit", limit.to_string()), ("offset", offset.to_string())];
    let refs: Vec<(&str, &str)> = query.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let value = self
      .get(&with_query(
        "/v3/capital/capitallhh/banks/personal-banking",
        &refs,
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/capital/capitallhh/banks/corporate-banking` — list banks
  /// supporting corporate accounts.
  pub async fn bank_search_corporate_list(&self, limit: i64, offset: i64) -> Result<BankSearchResponse> {
    let limit = if limit <= 0 { 20 } else { limit };
    let query = [("limit", limit.to_string()), ("offset", offset.to_string())];
    let refs: Vec<(&str, &str)> = query.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let value = self
      .get(&with_query(
        "/v3/capital/capitallhh/banks/corporate-banking",
        &refs,
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/capital/capitallhh/areas/provinces` — list provinces.
  pub async fn bank_search_province_list(&self) -> Result<BankProvinceListResponse> {
    let value = self.get("/v3/capital/capitallhh/areas/provinces").await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/capital/capitallhh/areas/provinces/{province_code}/cities` —
  /// list cities of a province.
  pub async fn bank_search_city_list(&self, province_code: i64) -> Result<BankCityListResponse> {
    if province_code <= 0 {
      return Err(Error::invalid_param("province_code must be positive"));
    }
    let value = self
      .get(&format!(
        "/v3/capital/capitallhh/areas/provinces/{province_code}/cities"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/capital/capitallhh/banks/{bank_alias_code}/branches` — list bank
  /// branches.
  pub async fn bank_search_branch_list(
    &self,
    bank_alias_code: &str,
    city_code: i64,
    limit: i64,
    offset: i64,
  ) -> Result<BankSearchResponse> {
    require_non_empty(bank_alias_code, "bank_alias_code")?;
    let limit = if limit <= 0 { 20 } else { limit };
    let query = [
      ("city_code", city_code.to_string()),
      ("limit", limit.to_string()),
      ("offset", offset.to_string()),
    ];
    let refs: Vec<(&str, &str)> = query.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let value = self
      .get(&with_query(
        &format!("/v3/capital/capitallhh/banks/{bank_alias_code}/branches"),
        &refs,
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Palm service (掌纹支付)
  // ------------------------------------------------------------------

  /// `POST /v3/palmservice/authorization/preauthorize` — user palm enrollment
  /// and pre-authorization.
  pub async fn palm_service_pre_authorize(&self, body: Value) -> Result<PalmServicePreAuthorizeResponse> {
    let value = self
      .post("/v3/palmservice/authorization/preauthorize", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/palmservice/authorization/openid/{openid}` — query palm
  /// pre-authorization status.
  pub async fn palm_service_openid_query(
    &self,
    openid: &str,
    query: &[(&str, &str)],
  ) -> Result<PalmServiceOpenidQueryResponse> {
    require_non_empty(openid, "openid")?;
    let value = self
      .get(&with_query(
        &format!("/v3/palmservice/authorization/openid/{openid}"),
        query,
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Medical insurance (医保支付)
  // ------------------------------------------------------------------

  /// `POST /v3/med-ins/orders` — create a mixed medical-insurance / self-pay
  /// order.
  pub async fn med_ins_order(&self, body: Value) -> Result<MedInsOrderResponse> {
    let value = self.post("/v3/med-ins/orders", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/med-ins/orders/mix-trade-no/{mix_trade_no}` — query a medical
  /// insurance order by mixed trade number.
  pub async fn med_ins_order_query_by_mix_no(&self, mix_trade_no: &str) -> Result<MedInsQueryOrderResponse> {
    require_non_empty(mix_trade_no, "mix_trade_no")?;
    let value = self
      .get(&format!("/v3/med-ins/orders/mix-trade-no/{mix_trade_no}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/med-ins/orders/out-trade-no/{out_trade_no}` — query a medical
  /// insurance order by merchant order number.
  pub async fn med_ins_order_query_by_out_no(&self, out_trade_no: &str) -> Result<MedInsQueryOrderResponse> {
    require_non_empty(out_trade_no, "out_trade_no")?;
    let value = self
      .get(&format!("/v3/med-ins/orders/out-trade-no/{out_trade_no}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Profit sharing extras
  // ------------------------------------------------------------------

  /// `GET /v3/profitsharing/transactions/{transaction_id}/amounts` — query the
  /// remaining unsplit amount of a transaction.
  pub async fn profit_sharing_unsplit_amount(
    &self,
    transaction_id: &str,
  ) -> Result<ProfitSharingUnsplitAmountResponse> {
    require_non_empty(transaction_id, "transaction_id")?;
    let value = self
      .get(&format!(
        "/v3/profitsharing/transactions/{transaction_id}/amounts"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/profitsharing/merchant-configs/{sub_mchid}` — query the maximum
  /// profit-sharing ratio of a sub-merchant.
  pub async fn profit_sharing_merchant_configs(
    &self,
    sub_mchid: &str,
  ) -> Result<ProfitSharingMerchantConfigsResponse> {
    require_non_empty(sub_mchid, "sub_mchid")?;
    let value = self
      .get(&format!("/v3/profitsharing/merchant-configs/{sub_mchid}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Bills and income records
  // ------------------------------------------------------------------

  /// `GET /v3/ecommerce/bill/fundflowbill` — apply for a sub-merchant fund flow
  /// bill (特约商户资金账单).
  pub async fn ecommerce_fund_flow_bill(&self, query: &BillQuery) -> Result<EcommerceFundFlowBillResponse> {
    let path = format!("/v3/ecommerce/bill/fundflowbill{}", bill_query_string(query));
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/bill/sub-merchant-fundflowbill` — apply for a single
  /// sub-merchant fund flow bill.
  pub async fn sub_merchant_fund_flow_bill(&self, query: &BillQuery) -> Result<BillDownloadResponse> {
    let path = format!("/v3/bill/sub-merchant-fundflowbill{}", bill_query_string(query));
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchantfund/merchant/income-records` — query merchant bank
  /// income records.
  pub async fn merchant_income_records(
    &self,
    account_type: &str,
    income_record_type: Option<&str>,
    offset: Option<i64>,
    limit: Option<i64>,
  ) -> Result<MerchantIncomeRecordResponse> {
    require_non_empty(account_type, "account_type")?;
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("account_type", account_type);
    if let Some(income_record_type) = income_record_type.filter(|value| !value.trim().is_empty()) {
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
        "/v3/merchantfund/merchant/income-records?{}",
        serializer.finish()
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/merchant/fund/withdraw/bill-type/{bill_type}` — download the
  /// daily withdraw error bill (按日下载提现异常文件).
  pub async fn withdraw_download_err_bill(
    &self,
    bill_type: &str,
    query: &WithdrawErrBillQuery,
  ) -> Result<WithdrawErrBillResponse> {
    require_non_empty(bill_type, "bill_type")?;
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    if let Some(bill_date) = query
      .bill_date
      .as_deref()
      .filter(|value| !value.trim().is_empty())
    {
      serializer.append_pair("bill_date", bill_date);
    }
    let qs = serializer.finish();
    let path = if qs.is_empty() {
      format!("/v3/merchant/fund/withdraw/bill-type/{bill_type}")
    } else {
      format!("/v3/merchant/fund/withdraw/bill-type/{bill_type}?{qs}")
    };
    let value = self.get(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // New-version transfer electronic receipts (电子回单)
  // ------------------------------------------------------------------

  /// `POST /v3/fund-app/mch-transfer/elecsign/out-bill-no` — apply for a
  /// transfer electronic receipt by merchant bill number.
  pub async fn transfer_elecsign_merchant(&self, out_bill_no: &str) -> Result<TransferElecsignResponse> {
    require_non_empty(out_bill_no, "out_bill_no")?;
    let body = serde_json::to_value(TransferElecsignRequest {
      out_bill_no: out_bill_no.to_string(),
    })?;
    let value = self
      .post("/v3/fund-app/mch-transfer/elecsign/out-bill-no", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/fund-app/mch-transfer/elecsign/out-bill-no/{out_bill_no}` —
  /// query a transfer electronic receipt by merchant bill number.
  pub async fn transfer_elecsign_merchant_query(
    &self,
    out_bill_no: &str,
  ) -> Result<TransferElecsignQueryResponse> {
    require_non_empty(out_bill_no, "out_bill_no")?;
    let value = self
      .get(&format!(
        "/v3/fund-app/mch-transfer/elecsign/out-bill-no/{out_bill_no}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v3/fund-app/mch-transfer/elecsign/transfer-bill-no` — apply for a
  /// transfer electronic receipt by WeChat transfer bill number.
  pub async fn transfer_elecsign(&self, transfer_bill_no: &str) -> Result<TransferElecsignResponse> {
    require_non_empty(transfer_bill_no, "transfer_bill_no")?;
    let value = self
      .post(
        "/v3/fund-app/mch-transfer/elecsign/transfer-bill-no",
        json!({ "transfer_bill_no": transfer_bill_no }),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/fund-app/mch-transfer/elecsign/transfer-bill-no/{transfer_bill_no}`
  /// — query a transfer electronic receipt by WeChat transfer bill number.
  pub async fn transfer_elecsign_query(
    &self,
    transfer_bill_no: &str,
  ) -> Result<TransferElecsignQueryResponse> {
    require_non_empty(transfer_bill_no, "transfer_bill_no")?;
    let value = self
      .get(&format!(
        "/v3/fund-app/mch-transfer/elecsign/transfer-bill-no/{transfer_bill_no}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// Download a transfer electronic receipt PDF from the `download_url`
  /// returned by the query APIs (only path and query are signed).
  pub async fn transfer_elecsign_download(&self, download_url: &str) -> Result<Vec<u8>> {
    require_non_empty(download_url, "download_url")?;
    let parsed = reqwest::Url::parse(download_url)
      .map_err(|e| Error::invalid_param(format!("invalid download url: {e}")))?;
    let mut path_and_query = parsed.path().to_string();
    if let Some(query) = parsed.query() {
      path_and_query.push('?');
      path_and_query.push_str(query);
    }
    let (_, _, body) = self
      .request_bytes(reqwest::Method::GET, &path_and_query, true)
      .await?;
    Ok(body)
  }

  /// `POST /v3/papay/contracts/{contract_id}/notify` — send a pre-deduction
  /// notification for a papay contract.
  pub async fn entrust_pay_notify(&self, contract_id: &str, body: Value) -> Result<()> {
    require_non_empty(contract_id, "contract_id")?;
    self
      .post_no_content(&format!("/v3/papay/contracts/{contract_id}/notify"), body)
      .await
  }

  // ------------------------------------------------------------------
  // Partner transfers (服务商批量转账)
  // ------------------------------------------------------------------

  /// `POST /v3/partner-transfer/batches` — initiate a partner transfer batch.
  pub async fn partner_transfer(&self, body: Value) -> Result<PartnerTransferResponse> {
    validate_body(
      &body,
      &[
        "sp_appid",
        "sp_mchid",
        "out_batch_no",
        "batch_name",
        "batch_remark",
        "total_amount",
        "total_num",
        "transfer_detail_list",
      ],
    )?;
    let value = self.post("/v3/partner-transfer/batches", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/partner-transfer/batches/batch-id/{batch_id}` — query a partner
  /// transfer batch by WeChat batch id.
  pub async fn partner_transfer_query(
    &self,
    batch_id: &str,
    query: &[(&str, &str)],
  ) -> Result<PartnerTransferQueryResponse> {
    require_non_empty(batch_id, "batch_id")?;
    let value = self
      .get(&with_query(
        &format!("/v3/partner-transfer/batches/batch-id/{batch_id}"),
        query,
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/partner-transfer/batches/out-batch-no/{out_batch_no}` — query a
  /// partner transfer batch by merchant batch number.
  pub async fn partner_transfer_query_by_out_no(
    &self,
    out_batch_no: &str,
    query: &[(&str, &str)],
  ) -> Result<PartnerTransferQueryResponse> {
    require_non_empty(out_batch_no, "out_batch_no")?;
    let value = self
      .get(&with_query(
        &format!("/v3/partner-transfer/batches/out-batch-no/{out_batch_no}"),
        query,
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/partner-transfer/batches/batch-id/{batch_id}/details/detail-id/{detail_id}`
  /// — query a partner transfer detail by WeChat ids.
  pub async fn partner_transfer_detail(
    &self,
    batch_id: &str,
    detail_id: &str,
  ) -> Result<PartnerTransferDetailInfo> {
    require_non_empty(batch_id, "batch_id")?;
    require_non_empty(detail_id, "detail_id")?;
    let value = self
      .get(&format!(
        "/v3/partner-transfer/batches/batch-id/{batch_id}/details/detail-id/{detail_id}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/partner-transfer/batches/out-batch-no/{out_batch_no}/details/out-detail-no/{out_detail_no}`
  /// — query a partner transfer detail by merchant numbers.
  pub async fn partner_transfer_detail_by_out_no(
    &self,
    out_batch_no: &str,
    out_detail_no: &str,
  ) -> Result<PartnerTransferDetailInfo> {
    require_non_empty(out_batch_no, "out_batch_no")?;
    require_non_empty(out_detail_no, "out_detail_no")?;
    let value = self
      .get(&format!(
        "/v3/partner-transfer/batches/out-batch-no/{out_batch_no}/details/out-detail-no/{out_detail_no}"
      ))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // QQ mini-program H5 pay (QQ小程序H5下单)
  // ------------------------------------------------------------------

  /// QQ mini-program H5 pay.
  ///
  /// Sends `POST /wxpay/v3/pay/transactions/h5?appid=..&access_token=..&real_notify_url=..`
  /// to the QQ host (`api.q.qq.com`) while signing the canonical WeChat path
  /// `/v3/pay/transactions/h5`.
  pub async fn qq_transaction_h5(
    &self,
    qq_appid: &str,
    access_token: &str,
    real_notify_url: &str,
    body: Value,
  ) -> Result<H5Response> {
    require_non_empty(qq_appid, "qq_appid")?;
    require_non_empty(access_token, "access_token")?;
    require_non_empty(real_notify_url, "real_notify_url")?;
    let mut body = body;
    if let Value::Object(map) = &mut body {
      map
        .entry("mchid".to_string())
        .or_insert_with(|| json!(self.config.mch_id));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("appid", qq_appid);
    serializer.append_pair("access_token", access_token);
    serializer.append_pair("real_notify_url", real_notify_url);
    let send_path = format!("/wxpay/v3/pay/transactions/h5?{}", serializer.finish());
    let value = self
      .post_custom_host(
        "/v3/pay/transactions/h5",
        &send_path,
        &self.config.qq_base_url,
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// Combine QQ mini-program H5 pay (合单QQ小程序下单-H5).
  ///
  /// Sends `POST /wxpay/v3/combine-transactions/h5?...` to the QQ host while
  /// signing the canonical path `/v3/combine-transactions/h5`.
  pub async fn combine_qq_transaction_h5(
    &self,
    qq_appid: &str,
    access_token: &str,
    real_notify_url: &str,
    body: Value,
  ) -> Result<H5Response> {
    require_non_empty(qq_appid, "qq_appid")?;
    require_non_empty(access_token, "access_token")?;
    require_non_empty(real_notify_url, "real_notify_url")?;
    let mut body = body;
    if let Value::Object(map) = &mut body {
      map
        .entry("combine_mchid".to_string())
        .or_insert_with(|| json!(self.config.mch_id));
    }
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("appid", qq_appid);
    serializer.append_pair("access_token", access_token);
    serializer.append_pair("real_notify_url", real_notify_url);
    let send_path = format!("/wxpay/v3/combine-transactions/h5?{}", serializer.finish());
    let value = self
      .post_custom_host(
        "/v3/combine-transactions/h5",
        &send_path,
        &self.config.qq_base_url,
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }
}

/// Decrypt the AES key of an encrypted ecommerce bill detail using the
/// merchant private key (RSA-OAEP SHA-1), returning the 32-byte AES-256 key.
///
/// The downloaded bill file is encrypted with AES-256-GCM using this key and
/// the `nonce` from the bill detail.
pub fn decrypt_ecommerce_bill_detail_key(
  client: &WechatClient,
  detail: &EcommerceBillDetail,
) -> Result<Vec<u8>> {
  if detail.encrypt_key.trim().is_empty() {
    return Err(Error::invalid_param("encrypt_key must not be empty"));
  }
  let key = client.config.signer.decrypt_oaep_sha1(&detail.encrypt_key)?;
  if key.len() != 32 {
    return Err(Error::crypto(format!(
      "decrypted ecommerce bill key must be 32 bytes, got {}",
      key.len()
    )));
  }
  Ok(key)
}

fn require_non_empty(value: &str, name: &str) -> Result<()> {
  if value.trim().is_empty() {
    return Err(Error::invalid_param(format!("{name} must not be empty")));
  }
  Ok(())
}

fn validate_body(body: &Value, required: &[&str]) -> Result<()> {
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
      Some(Value::Object(map)) if map.is_empty() => {
        return Err(Error::invalid_param(format!("{key} must not be empty")));
      }
      _ => {}
    }
  }
  Ok(())
}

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

fn bill_query_string(query: &BillQuery) -> String {
  let mut parts: Vec<String> = Vec::new();
  if let Some(bill_date) = &query.bill_date {
    parts.push(format!("bill_date={bill_date}"));
  }
  if let Some(bill_type) = &query.bill_type {
    parts.push(format!("bill_type={bill_type}"));
  }
  if let Some(tar_type) = &query.tar_type {
    parts.push(format!("tar_type={tar_type}"));
  }
  if let Some(account_type) = &query.account_type {
    parts.push(format!("account_type={account_type}"));
  }
  if parts.is_empty() {
    String::new()
  } else {
    format!("?{}", parts.join("&"))
  }
}

fn random_nonce() -> String {
  const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
  let mut rng = rand::rng();
  (0..32)
    .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
    .collect()
}
