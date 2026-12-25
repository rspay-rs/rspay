//! Typed WeChat Pay v3 notification parsing and decryption.
//!
//! WeChat Pay v3 notifications carry an AES-256-GCM encrypted `resource` whose
//! plaintext shape depends on `event_type`. [`WechatNotify`] is the parsed
//! outer envelope; the `decrypt_*` helpers on [`crate::WechatClient`] and
//! [`WechatNotify`] decrypt the resource into the matching typed payload,
//! mirroring gopay's `V3ParseNotify` and `Decrypt*CipherText` methods.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use rspay_core::Result;

use crate::models::{
  CombinePayerInfo, CombineSubOrderInfo, PartnerPayer, ScoreCollection, ScoreLocation, ScorePostDiscount,
  ScorePostPayment, ScoreRiskFund, ScoreTimeRange, VehicleParkingInfo, WxAmount,
};
use crate::sign::{NotifyResource, decrypt_notify_resource};

/// Parsed WeChat Pay v3 notification envelope (before decrypting `resource`).
///
/// Mirrors gopay's `V3NotifyReq`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WechatNotify {
  /// Notification id.
  #[serde(default)]
  pub id: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Event type, e.g. `TRANSACTION.SUCCESS`.
  #[serde(default)]
  pub event_type: String,
  /// Summary.
  #[serde(default)]
  pub summary: String,
  /// Resource type, usually `encrypt-resource`.
  #[serde(default)]
  pub resource_type: String,
  /// Encrypted resource.
  #[serde(default)]
  pub resource: NotifyResource,
}

impl WechatNotify {
  /// Decrypt the `resource` with `api_v3_key` and deserialize it into `T`.
  ///
  /// Mirrors gopay's `V3NotifyReq.DecryptCipherTextToStruct`.
  pub fn decrypt_to<T: DeserializeOwned>(&self, api_v3_key: &[u8]) -> Result<T> {
    decrypt_notify_resource_to(api_v3_key, &self.resource)
  }
}

/// Decrypt a notification resource and deserialize the plaintext into `T`.
pub fn decrypt_notify_resource_to<T: DeserializeOwned>(
  api_v3_key: &[u8],
  resource: &NotifyResource,
) -> Result<T> {
  let plaintext = decrypt_notify_resource(api_v3_key, resource)?;
  Ok(serde_json::from_slice(&plaintext)?)
}

/// Payer info in a direct-merchant notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyPayer {
  /// User openid under the merchant appid.
  #[serde(default)]
  pub openid: String,
  /// User openid under the sub appid (service-provider mode).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_openid: Option<String>,
}

/// Scene info in a notification (`scene_info`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifySceneInfo {
  /// Merchant device id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub device_id: Option<String>,
}

/// Coupon / promotion detail in a notification (`promotion_detail`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyPromotionDetail {
  /// Discount amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Batch id configured in the WeChat merchant console.
  #[serde(default)]
  pub activity_id: String,
  /// Coupon id.
  #[serde(default)]
  pub coupon_id: String,
  /// Coupon name.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub name: Option<String>,
  /// Scope: `GLOBAL` or `SINGLE`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub scope: Option<String>,
  /// Type: `CASH` or `NOCASH`.
  #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
  pub promotion_type: Option<String>,
  /// Stock id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub stock_id: Option<String>,
  /// Amount contributed by WeChat Pay in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub wechatpay_contribute: Option<i64>,
  /// Amount contributed by the merchant in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub merchant_contribute: Option<i64>,
  /// Amount contributed by other parties in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub other_contribute: Option<i64>,
  /// Currency.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub currency: Option<String>,
  /// Goods detail.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub goods_detail: Vec<NotifyGoodsDetail>,
}

/// Goods detail inside [`NotifyPromotionDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyGoodsDetail {
  /// Goods id.
  #[serde(default)]
  pub goods_id: String,
  /// Quantity.
  #[serde(default)]
  pub quantity: i64,
  /// Unit price in cents.
  #[serde(default)]
  pub unit_price: i64,
  /// Discount amount in cents.
  #[serde(default)]
  pub discount_amount: i64,
  /// Goods remark.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub goods_remark: Option<String>,
  /// Merchant-side goods id (absent in service-provider mode).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub merchant_goods_id: Option<String>,
}

/// Amount info in a refund notification (`amount`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyRefundAmount {
  /// Order total in cents.
  #[serde(default)]
  pub total: i64,
  /// Refund amount in cents.
  #[serde(default)]
  pub refund: i64,
  /// Payer-paid amount in cents.
  #[serde(default)]
  pub payer_total: i64,
  /// Refunded amount to the payer in cents.
  #[serde(default)]
  pub payer_refund: i64,
}

/// Receiver info in a profit-sharing notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyProfitReceiver {
  /// Receiver type.
  #[serde(default, rename = "type")]
  pub receiver_type: String,
  /// Receiver account.
  #[serde(default)]
  pub account: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Description.
  #[serde(default)]
  pub description: String,
}

/// Attach info in a busi-favor coupon event notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyBusifavorAttachInfo {
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Pay-gift activity code / marketing hall activity id.
  #[serde(default)]
  pub act_code: String,
  /// Marketing hall id.
  #[serde(default)]
  pub hall_code: String,
  /// Merchant id that owns the marketing hall.
  #[serde(default)]
  pub hall_belong_mch_id: i64,
  /// Member card id.
  #[serde(default)]
  pub card_id: String,
  /// Member card code.
  #[serde(default)]
  pub code: String,
  /// Member activity id.
  #[serde(default)]
  pub activity_id: String,
}

/// Single-item discount info in a coupon-use notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifySingleitemDiscountOff {
  /// Maximum single item price in cents.
  #[serde(default)]
  pub single_price_max: i64,
}

/// "Cut-to" discount info in a coupon-use notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyDiscountTo {
  /// Cut-to price in cents.
  #[serde(default)]
  pub cut_to_price: i64,
  /// Maximum price in cents.
  #[serde(default)]
  pub max_price: i64,
}

/// Normal coupon face value / threshold info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyNormalCouponInformation {
  /// Coupon amount in cents.
  #[serde(default)]
  pub coupon_amount: i64,
  /// Minimum transaction amount in cents.
  #[serde(default)]
  pub transaction_minimum: i64,
}

/// Goods detail inside [`NotifyConsumeInformation`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyCouponGoodsDetail {
  /// Goods id.
  #[serde(default)]
  pub goods_id: String,
  /// Quantity.
  #[serde(default)]
  pub quantity: i64,
  /// Unit price in cents.
  #[serde(default)]
  pub price: i64,
  /// Discount amount in cents.
  #[serde(default)]
  pub discount_amount: i64,
}

/// Coupon consumption info in a coupon-use notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyConsumeInformation {
  /// Consume time.
  #[serde(default)]
  pub consume_time: String,
  /// Consuming merchant id.
  #[serde(default)]
  pub consume_mchid: String,
  /// Consuming transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Goods detail.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub goods_detail: Vec<NotifyCouponGoodsDetail>,
}

/// Fapiao info in an invoice notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyFapiaoInformation {
  /// Fapiao id.
  #[serde(default)]
  pub fapiao_id: String,
  /// Fapiao status.
  #[serde(default)]
  pub fapiao_status: String,
  /// Card status.
  #[serde(default)]
  pub card_status: String,
}

/// Decrypted payment notification (`TRANSACTION.SUCCESS`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptPayResult {
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Trade type.
  #[serde(default)]
  pub trade_type: String,
  /// Trade state.
  #[serde(default)]
  pub trade_state: String,
  /// Trade state description.
  #[serde(default)]
  pub trade_state_desc: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Payment success time.
  #[serde(default)]
  pub success_time: String,
  /// Payer info.
  #[serde(default)]
  pub payer: Option<NotifyPayer>,
  /// Amount info.
  #[serde(default)]
  pub amount: Option<WxAmount>,
  /// Scene info.
  #[serde(default)]
  pub scene_info: Option<NotifySceneInfo>,
  /// Promotion detail.
  #[serde(default)]
  pub promotion_detail: Vec<NotifyPromotionDetail>,
}

/// Decrypted service-provider payment notification (`TRANSACTION.SUCCESS`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptPartnerPayResult {
  /// Service-provider app id.
  #[serde(default)]
  pub sp_appid: String,
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Sub-merchant app id.
  #[serde(default)]
  pub sub_appid: String,
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Trade type.
  #[serde(default)]
  pub trade_type: String,
  /// Trade state.
  #[serde(default)]
  pub trade_state: String,
  /// Trade state description.
  #[serde(default)]
  pub trade_state_desc: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Payment success time.
  #[serde(default)]
  pub success_time: String,
  /// Payer info.
  #[serde(default)]
  pub payer: Option<PartnerPayer>,
  /// Amount info.
  #[serde(default)]
  pub amount: Option<WxAmount>,
  /// Scene info.
  #[serde(default)]
  pub scene_info: Option<NotifySceneInfo>,
  /// Promotion detail.
  #[serde(default)]
  pub promotion_detail: Vec<NotifyPromotionDetail>,
}

/// Decrypted sub-merchant violation record notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptViolationResult {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Company name.
  #[serde(default)]
  pub company_name: String,
  /// Record id.
  #[serde(default)]
  pub record_id: String,
  /// Punish plan.
  #[serde(default)]
  pub punish_plan: String,
  /// Punish time.
  #[serde(default)]
  pub punish_time: String,
  /// Punish description.
  #[serde(default)]
  pub punish_description: String,
  /// Risk type.
  #[serde(default)]
  pub risk_type: String,
  /// Risk description.
  #[serde(default)]
  pub risk_description: String,
}

/// Decrypted refund notification (`REFUND.*`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptRefundResult {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// WeChat refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Refund status.
  #[serde(default)]
  pub refund_status: String,
  /// Refund success time.
  #[serde(default)]
  pub success_time: String,
  /// User received account.
  #[serde(default)]
  pub user_received_account: String,
  /// Amount info.
  #[serde(default)]
  pub amount: Option<NotifyRefundAmount>,
}

/// Decrypted service-provider refund notification (`REFUND.*`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptPartnerRefundResult {
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// WeChat refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Refund status.
  #[serde(default)]
  pub refund_status: String,
  /// Refund success time.
  #[serde(default)]
  pub success_time: String,
  /// User received account.
  #[serde(default)]
  pub user_received_account: String,
  /// Amount info.
  #[serde(default)]
  pub amount: Option<NotifyRefundAmount>,
}

/// Decrypted combine-transaction notification (`TRANSACTION.SUCCESS`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptCombineResult {
  /// Combine app id.
  #[serde(default)]
  pub combine_appid: String,
  /// Combine merchant id.
  #[serde(default)]
  pub combine_mchid: String,
  /// Combine order number.
  #[serde(default)]
  pub combine_out_trade_no: String,
  /// Scene info.
  #[serde(default)]
  pub scene_info: Option<NotifySceneInfo>,
  /// Sub-orders.
  #[serde(default)]
  pub sub_orders: Vec<CombineSubOrderInfo>,
  /// Payer info.
  #[serde(default)]
  pub combine_payer_info: Option<CombinePayerInfo>,
}

/// Decrypted pay-score order confirmation notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptScoreResult {
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Merchant service order number.
  #[serde(default)]
  pub out_order_no: String,
  /// Service id.
  #[serde(default)]
  pub service_id: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Service order state.
  #[serde(default)]
  pub state: String,
  /// State description.
  #[serde(default)]
  pub state_description: String,
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: i64,
  /// Service introduction.
  #[serde(default)]
  pub service_introduction: String,
  /// Post-payment items.
  #[serde(default)]
  pub post_payments: Vec<ScorePostPayment>,
  /// Post-payment discounts.
  #[serde(default)]
  pub post_discounts: Vec<ScorePostDiscount>,
  /// Risk fund.
  #[serde(default)]
  pub risk_fund: Option<ScoreRiskFund>,
  /// Service time range.
  #[serde(default)]
  pub time_range: Option<ScoreTimeRange>,
  /// Service location.
  #[serde(default)]
  pub location: Option<ScoreLocation>,
  /// Merchant data packet.
  #[serde(default)]
  pub attach: String,
  /// Notification URL.
  #[serde(default)]
  pub notify_url: String,
  /// WeChat service order id.
  #[serde(default)]
  pub order_id: String,
  /// Whether collection is needed.
  #[serde(default)]
  pub need_collection: bool,
  /// Collection info.
  #[serde(default)]
  pub collection: Option<ScoreCollection>,
}

/// Decrypted pay-score permission notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptScorePermissionResult {
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Merchant service order number.
  #[serde(default)]
  pub out_order_no: String,
  /// Service id.
  #[serde(default)]
  pub service_id: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// User service status.
  #[serde(default)]
  pub user_service_status: String,
  /// Open / close time.
  #[serde(default)]
  pub openorclose_time: String,
  /// Authorization code.
  #[serde(default)]
  pub authorization_code: String,
}

/// Decrypted profit-sharing / return notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptProfitShareResult {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// WeChat profit-sharing / return order id.
  #[serde(default)]
  pub order_id: String,
  /// Merchant profit-sharing / return order number.
  #[serde(default)]
  pub out_order_no: String,
  /// Receiver info.
  #[serde(default)]
  pub receiver: Option<NotifyProfitReceiver>,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
}

/// Decrypted busi-favor coupon event notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptBusifavorResult {
  /// Event type.
  #[serde(default)]
  pub event_type: String,
  /// Coupon code.
  #[serde(default)]
  pub coupon_code: String,
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Send time.
  #[serde(default)]
  pub send_time: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// User unionid.
  #[serde(default)]
  pub unionid: String,
  /// Send channel.
  #[serde(default)]
  pub send_channel: String,
  /// Merchant id that sent the coupon.
  #[serde(default)]
  pub send_merchant: String,
  /// Attach info.
  #[serde(default)]
  pub attach_info: Option<NotifyBusifavorAttachInfo>,
}

/// Decrypted parking entry state notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptParkingInResult {
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Parking entry id.
  #[serde(default)]
  pub parking_id: String,
  /// Merchant entry id.
  #[serde(default)]
  pub out_parking_no: String,
  /// Plate number.
  #[serde(default)]
  pub plate_number: String,
  /// Plate color.
  #[serde(default)]
  pub plate_color: String,
  /// Entry time.
  #[serde(default)]
  pub start_time: String,
  /// Parking lot name.
  #[serde(default)]
  pub parking_name: String,
  /// Free parking duration in seconds.
  #[serde(default)]
  pub free_duration: i64,
  /// Parking service state.
  #[serde(default)]
  pub parking_state: String,
  /// Blocked state description.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub blocked_state_description: Option<String>,
  /// State update time.
  #[serde(default)]
  pub state_update_time: String,
}

/// Decrypted parking payment result notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptParkingPayResult {
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Description.
  #[serde(default)]
  pub description: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Trade state.
  #[serde(default)]
  pub trade_state: String,
  /// Trade state description.
  #[serde(default)]
  pub trade_state_description: String,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// User repaid amount.
  #[serde(default)]
  pub user_repaid: String,
  /// Trade scene.
  #[serde(default)]
  pub trade_scene: String,
  /// Parking info.
  #[serde(default)]
  pub parking_info: Option<VehicleParkingInfo>,
  /// Payer info.
  #[serde(default)]
  pub payer: Option<NotifyPayer>,
  /// Amount info.
  #[serde(default)]
  pub amount: Option<WxAmount>,
  /// Promotion detail.
  #[serde(default)]
  pub promotion_detail: Vec<NotifyPromotionDetail>,
}

/// Decrypted coupon-use notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptCouponResult {
  /// Merchant id that created the stock.
  #[serde(default)]
  pub stock_creator_mchid: String,
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Coupon id.
  #[serde(default)]
  pub coupon_id: String,
  /// Single-item discount info.
  #[serde(default)]
  pub singleitem_discount_off: Option<NotifySingleitemDiscountOff>,
  /// Cut-to discount info.
  #[serde(default)]
  pub discount_to: Option<NotifyDiscountTo>,
  /// Coupon name.
  #[serde(default)]
  pub coupon_name: String,
  /// Coupon status.
  #[serde(default)]
  pub status: String,
  /// Usage description.
  #[serde(default)]
  pub description: String,
  /// Receive time.
  #[serde(default)]
  pub create_time: String,
  /// Coupon type.
  #[serde(default)]
  pub coupon_type: String,
  /// Whether there is no fund flow.
  #[serde(default)]
  pub no_cash: bool,
  /// Available start time.
  #[serde(default)]
  pub available_begin_time: String,
  /// Available end time.
  #[serde(default)]
  pub available_end_time: String,
  /// Whether single-item discount.
  #[serde(default)]
  pub singleitem: bool,
  /// Normal coupon info.
  #[serde(default)]
  pub normal_coupon_information: Option<NotifyNormalCouponInformation>,
  /// Consumption info.
  #[serde(default)]
  pub consume_information: Option<NotifyConsumeInformation>,
}

/// Decrypted invoice title filled notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptInvoiceTitleResult {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Fapiao apply id.
  #[serde(default)]
  pub fapiao_apply_id: String,
  /// Apply time.
  #[serde(default)]
  pub apply_time: String,
}

/// Decrypted invoice notification (void / issued / reversed / inserted into card pack).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptInvoiceResult {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Fapiao apply id.
  #[serde(default)]
  pub fapiao_apply_id: String,
  /// Fapiao information.
  #[serde(default)]
  pub fapiao_information: Vec<NotifyFapiaoInformation>,
}

/// Decrypted consumer complaint notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptComplaintResult {
  /// Complaint id.
  #[serde(default)]
  pub complaint_id: String,
  /// Action type.
  #[serde(default)]
  pub action_type: String,
}

/// Decrypted transfer batch notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptTransferBatchResult {
  /// Merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub mchid: Option<String>,
  /// Merchant batch number.
  #[serde(default)]
  pub out_batch_no: String,
  /// WeChat batch id.
  #[serde(default)]
  pub batch_id: String,
  /// Batch status.
  #[serde(default)]
  pub batch_status: String,
  /// Total number of details.
  #[serde(default)]
  pub total_num: i64,
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: i64,
  /// Successful amount in cents.
  #[serde(default)]
  pub success_amount: i64,
  /// Successful count.
  #[serde(default)]
  pub success_num: i64,
  /// Failed amount in cents.
  #[serde(default)]
  pub fail_amount: i64,
  /// Failed count.
  #[serde(default)]
  pub fail_num: i64,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
  /// Close reason.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub close_reason: Option<String>,
}

/// Decrypted new-version merchant transfer bill notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptTransferBillsResult {
  /// Merchant transfer bill number.
  #[serde(default)]
  pub out_bill_no: String,
  /// WeChat transfer bill number.
  #[serde(default)]
  pub transfer_bill_no: String,
  /// State.
  #[serde(default)]
  pub state: String,
  /// Merchant id.
  #[serde(default, rename = "mch_id")]
  pub mch_id: String,
  /// Transfer amount in cents.
  #[serde(default)]
  pub transfer_amount: i64,
  /// Receiver openid.
  #[serde(default)]
  pub openid: String,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
}
