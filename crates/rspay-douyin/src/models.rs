//! Wire models for Douyin Pay APIs.

use serde::{Deserialize, Serialize};

use crate::sign::NotifyResource;

/// Error response body returned by Douyin Pay.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DouyinErrorResponse {
  /// Error code, e.g. `PARAM_ERROR`.
  #[serde(default)]
  pub code: String,
  /// Error message.
  #[serde(default)]
  pub message: String,
  /// Optional error detail.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub detail: Option<serde_json::Value>,
}

/// Response of the four order-creation endpoints.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PrepayResponse {
  /// Prepay id (App / JSAPI).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub prepay_id: Option<String>,
  /// H5 payment URL.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub h5_url: Option<String>,
  /// Native QR code URL.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub code_url: Option<String>,
}

/// Response of the order query endpoints.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderQueryResponse {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// App id.
  #[serde(default)]
  pub appid: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Douyin transaction id.
  #[serde(default)]
  pub transaction_id: Option<String>,
  /// Trade type.
  #[serde(default)]
  pub trade_type: Option<String>,
  /// Trade state: `SUCCESS`, `REFUND`, `NOTPAY`, `CLOSED`, `PAYERROR`.
  #[serde(default)]
  pub trade_state: String,
  /// Trade state description.
  #[serde(default)]
  pub trade_state_desc: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: Option<String>,
  /// Merchant attached data.
  #[serde(default)]
  pub attach: Option<String>,
  /// Payment success time.
  #[serde(default)]
  pub success_time: Option<String>,
  /// Payer info.
  #[serde(default)]
  pub payer: Option<Payer>,
  /// Amount info.
  #[serde(default)]
  pub amount: Option<AmountInfo>,
}

/// Payer info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Payer {
  /// User openid under the merchant app.
  #[serde(default)]
  pub openid: String,
}

/// Amount info in cents.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AmountInfo {
  /// Total amount in cents.
  #[serde(default)]
  pub total: i64,
  /// Payer paid amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payer_total: Option<i64>,
  /// Currency, `CNY`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub currency: Option<String>,
  /// Payer currency.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payer_currency: Option<String>,
}

/// Refund response (also used for refund query).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundResponse {
  /// Douyin refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Merchant refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// Douyin transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Channel.
  #[serde(default)]
  pub channel: Option<String>,
  /// User received account.
  #[serde(default)]
  pub user_received_account: Option<String>,
  /// Refund success time.
  #[serde(default)]
  pub success_time: Option<String>,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Refund status: `SUCCESS`, `CLOSED`, `PROCESSING`, `ABNORMAL`.
  #[serde(default)]
  pub status: String,
  /// Funds account.
  #[serde(default)]
  pub funds_account: Option<String>,
  /// Amount info.
  #[serde(default)]
  pub amount: Option<RefundAmountInfo>,
}

/// Refund amount info in cents.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundAmountInfo {
  /// Refund amount in cents.
  #[serde(default)]
  pub refund: i64,
  /// Original order total in cents.
  #[serde(default)]
  pub total: i64,
  /// Payer total in cents.
  #[serde(default)]
  pub payer_total: i64,
  /// Payer refund in cents.
  #[serde(default)]
  pub payer_refund: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
}

/// Bill application response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillResponse {
  /// Temporary download URL (valid for 5 minutes).
  #[serde(default)]
  pub download_url: String,
  /// Hash type, currently `SHA1`.
  #[serde(default)]
  pub hash_type: String,
  /// Hash of the decompressed bill file.
  #[serde(default)]
  pub hash_value: String,
}

/// A profit-sharing receiver in a request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitReceiverRequest {
  /// `MERCHANT_ID` or `PERSONAL_OPENID`.
  #[serde(rename = "type")]
  pub receiver_type: String,
  /// Receiver account.
  pub account: String,
  /// Receiver name (must be RSA-PKCS1v15 encrypted when required).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<String>,
  /// Amount in cents.
  pub amount: i64,
  /// Description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,
}

/// A profit-sharing receiver in a response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitReceiverResponse {
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Receiver type.
  #[serde(rename = "type", default)]
  pub receiver_type: Option<String>,
  /// Receiver account.
  #[serde(default)]
  pub account: Option<String>,
  /// `PENDING`, `SUCCESS`, `CLOSED`.
  #[serde(default)]
  pub result: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Detail id.
  #[serde(default)]
  pub detail_id: Option<String>,
  /// Creation time.
  #[serde(default)]
  pub create_time: Option<String>,
  /// Finish time.
  #[serde(default)]
  pub finish_time: Option<String>,
}

/// Request body of `POST /v1/trade/profitsharing/orders`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitOrderRequest {
  /// Merchant id.
  pub mchid: String,
  /// App id.
  pub appid: String,
  /// Douyin transaction id.
  pub transaction_id: String,
  /// Merchant profit-sharing order number.
  pub out_order_no: String,
  /// Receivers.
  pub receivers: Vec<ProfitReceiverRequest>,
  /// Whether to unfreeze the remaining amount.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub unfreeze_unsplit: Option<bool>,
  /// Notification URL.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
}

/// Response of profit-sharing order / query / complete.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitOrderResponse {
  /// Merchant id.
  #[serde(default)]
  pub mchid: Option<String>,
  /// Douyin transaction id.
  #[serde(default)]
  pub transaction_id: Option<String>,
  /// Merchant profit-sharing order number.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Douyin profit-sharing order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// `PROCESSING` or `FINISHED`.
  #[serde(default)]
  pub state: Option<String>,
  /// Receiver results.
  #[serde(default)]
  pub receivers: Vec<ProfitReceiverResponse>,
  /// Finished amount in cents.
  #[serde(default)]
  pub finish_amount: Option<i64>,
  /// Finish description.
  #[serde(default)]
  pub finish_description: Option<String>,
}

/// Request body of `POST /v1/trade/profitsharing/return-orders`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitReturnRequest {
  /// Merchant id.
  pub mchid: String,
  /// Douyin profit-sharing order id.
  pub order_id: String,
  /// Merchant profit-sharing order number.
  pub out_order_no: String,
  /// Merchant return order number.
  pub out_return_no: String,
  /// Merchant id receiving the returned amount.
  pub return_mchid: String,
  /// Amount in cents.
  pub amount: i64,
  /// Description.
  pub description: String,
}

/// Response of profit-sharing return / return query.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitReturnResponse {
  /// Douyin profit-sharing order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Merchant profit-sharing order number.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Merchant return order number.
  #[serde(default)]
  pub out_return_no: Option<String>,
  /// Douyin return order id.
  #[serde(default)]
  pub return_id: Option<String>,
  /// Merchant receiving the returned amount.
  #[serde(default)]
  pub return_mchid: Option<String>,
  /// Amount in cents.
  #[serde(default)]
  pub amount: Option<i64>,
  /// `SUCCESS`, `PROCESSING` or `FAIL`.
  #[serde(default)]
  pub result: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
}

/// Response of `GET /v1/trade/profitsharing/order/{transaction_id}/amounts`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitBalanceResponse {
  /// Merchant id.
  #[serde(default)]
  pub mchid: Option<String>,
  /// Douyin transaction id.
  #[serde(default)]
  pub transaction_id: Option<String>,
  /// Remaining unsplit amount in cents.
  #[serde(default)]
  pub unsplit_amount: i64,
}

/// Request body of profit-sharing receiver add / delete.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitReceiverInfoRequest {
  /// Merchant id.
  pub mchid: String,
  /// App id.
  pub appid: String,
  /// Receiver type.
  #[serde(rename = "type")]
  pub receiver_type: String,
  /// Receiver account.
  pub account: String,
  /// Receiver name (encrypted when required).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<String>,
  /// Relation type, e.g. `STORE`, `STAFF`, `STORE_OWNER`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub relation_type: Option<String>,
}

/// Response of profit-sharing receiver add / delete.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitReceiverInfoResponse {
  /// Merchant id.
  #[serde(default)]
  pub mchid: Option<String>,
  /// App id.
  #[serde(default)]
  pub appid: Option<String>,
  /// Receiver type.
  #[serde(rename = "type", default)]
  pub receiver_type: Option<String>,
  /// Receiver account.
  #[serde(default)]
  pub account: Option<String>,
  /// Receiver name.
  #[serde(default)]
  pub name: Option<String>,
  /// Relation type.
  #[serde(default)]
  pub relation_type: Option<String>,
}

/// Request body of `POST /v1/fund_trade/mch-transfer/transfer-bills`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferBillRequest {
  /// App id.
  pub appid: String,
  /// Merchant transfer bill number.
  pub out_bill_no: String,
  /// Transfer scene id.
  pub transfer_scene_id: String,
  /// Receiver openid.
  pub openid: String,
  /// Transfer amount in cents.
  pub transfer_amount: i64,
  /// Transfer remark.
  pub transfer_remark: String,
  /// Notification URL.
  pub notify_url: String,
  /// Receiver name (RSA-PKCS1v15 encrypted, required when amount >= 2000 CNY).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub user_name: Option<String>,
  /// Scene report info.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub transfer_scene_report_infos: Option<Vec<TransferSceneReportInfo>>,
}

/// Transfer scene report info entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferSceneReportInfo {
  /// Info type.
  pub info_type: String,
  /// Info content.
  pub info_content: String,
}

/// Response of transfer bill create / query.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferBillResponse {
  /// Merchant id.
  #[serde(default, rename = "mch_id")]
  pub mch_id: Option<String>,
  /// App id.
  #[serde(default)]
  pub appid: Option<String>,
  /// Merchant transfer bill number.
  #[serde(default)]
  pub out_bill_no: Option<String>,
  /// Douyin transfer bill number.
  #[serde(default)]
  pub transfer_bill_no: Option<String>,
  /// State: `ACCEPTED`, `TRANSFERING`, `SUCCESS`, `FAIL`.
  #[serde(default)]
  pub state: Option<String>,
  /// Transfer amount (integer cents in query responses, string in notifications).
  #[serde(default)]
  pub transfer_amount: Option<serde_json::Value>,
  /// Transfer remark.
  #[serde(default)]
  pub transfer_remark: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Receiver openid.
  #[serde(default)]
  pub openid: Option<String>,
  /// Receiver name (encrypted).
  #[serde(default)]
  pub user_name: Option<String>,
  /// Creation time.
  #[serde(default)]
  pub create_time: Option<String>,
  /// Update time.
  #[serde(default)]
  pub update_time: Option<String>,
}

/// Scene info attached to a payment notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SceneInfo {
  /// Payer client IP.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payer_client_ip: Option<String>,
  /// Device id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub device_id: Option<String>,
  /// Store info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub store_info: Option<StoreInfo>,
}

/// Store info inside [`SceneInfo`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoreInfo {
  /// Store id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub id: Option<String>,
  /// Store name.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub name: Option<String>,
  /// Store area code.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub area_code: Option<String>,
  /// Store address.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub address: Option<String>,
}

/// Coupon / promotion detail in a payment notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PromotionDetail {
  /// Coupon id.
  #[serde(default)]
  pub coupon_id: String,
  /// Coupon name.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub name: Option<String>,
  /// Scope.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub scope: Option<String>,
  /// Promotion type.
  #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
  pub promotion_type: Option<String>,
  /// Discount amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Stock id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub stock_id: Option<String>,
  /// Amount contributed by Douyin Pay in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub douyinpay_contribute: Option<i64>,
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
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub goods_detail: Option<Vec<GoodsDetail>>,
}

/// Goods detail inside [`PromotionDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GoodsDetail {
  /// Goods id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub goods_id: Option<String>,
  /// Quantity.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub quantity: Option<i64>,
  /// Unit price in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub unit_price: Option<i64>,
  /// Discount amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub discount_amount: Option<i64>,
  /// Goods remark.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub goods_remark: Option<String>,
}

/// Decrypted payment success notification (`event_type = TRANSACTION.SUCCESS`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptPayResult {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Douyin transaction id.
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
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub bank_type: Option<String>,
  /// Merchant attached data.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
  /// Payment success time.
  #[serde(default)]
  pub success_time: String,
  /// Payer info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payer: Option<Payer>,
  /// Amount info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub amount: Option<AmountInfo>,
  /// Scene info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub scene_info: Option<SceneInfo>,
  /// Promotion details.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub promotion_detail: Vec<PromotionDetail>,
}

/// Amount info in a refund notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundNotifyAmount {
  /// Original order total in cents.
  #[serde(default)]
  pub total: i64,
  /// Refund amount in cents.
  #[serde(default)]
  pub refund: i64,
  /// Payer total in cents.
  #[serde(default)]
  pub payer_total: i64,
  /// Payer refund in cents.
  #[serde(default)]
  pub payer_refund: i64,
}

/// Coupon / promotion detail in a refund notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundPromotionDetail {
  /// Promotion id.
  #[serde(default)]
  pub promotion_id: String,
  /// Promotion type.
  #[serde(default, rename = "type")]
  pub promotion_type: String,
  /// Promotion amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Refund amount in cents.
  #[serde(default)]
  pub refund_amount: i64,
  /// Scope.
  #[serde(default)]
  pub scope: String,
  /// Goods detail.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub goods_detail: Vec<RefundGoodsDetail>,
}

/// Goods detail inside [`RefundPromotionDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundGoodsDetail {
  /// Merchant goods id.
  #[serde(default)]
  pub merchant_goods_id: String,
  /// Douyin Pay goods id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub douyinpay_goods_id: Option<String>,
  /// Goods name.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub goods_name: Option<String>,
  /// Unit price in cents.
  #[serde(default)]
  pub unit_price: i64,
  /// Refund amount in cents.
  #[serde(default)]
  pub refund_amount: i64,
  /// Refund quantity.
  #[serde(default)]
  pub refund_quantity: i64,
}

/// Decrypted refund notification (`event_type = REFUND.*`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptRefundResult {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Douyin transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// Douyin refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Refund status.
  #[serde(default)]
  pub refund_status: String,
  /// Refund success time.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub success_time: Option<String>,
  /// User received account.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub user_received_account: Option<String>,
  /// Amount info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub amount: Option<RefundNotifyAmount>,
  /// Promotion details.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub promotion_detail: Vec<RefundPromotionDetail>,
}

/// Decrypted profit-sharing result notification (`event_type = ASYNC_SPLIT.FINISH`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptProfitResult {
  /// Merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub mchid: Option<String>,
  /// Douyin profit-sharing order id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub order_id: Option<String>,
  /// Merchant profit-sharing order number.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub out_order_no: Option<String>,
  /// Douyin transaction id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub transaction_id: Option<String>,
  /// `PROCESSING` or `FINISHED`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub state: Option<String>,
  /// Receiver results.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub receivers: Vec<ProfitReceiverResponse>,
  /// Finished amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub finish_amount: Option<i64>,
  /// Finish description.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub finish_description: Option<String>,
  /// Finish time (spelling used by Douyin docs).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub split_finish_time: Option<String>,
  /// Finish time (alternate spelling used by Douyin docs).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub spilt_finish_time: Option<String>,
}

/// Decrypted profit-sharing dynamic notification (`event_type = SPLIT.SUCCESS`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptProfitDynamic {
  /// Merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub mchid: Option<String>,
  /// Douyin transaction id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub transaction_id: Option<String>,
  /// Merchant profit-sharing order number.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub out_order_no: Option<String>,
  /// Douyin profit-sharing order id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub order_id: Option<String>,
  /// Receiver that received the share.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub receiver: Option<ProfitReceiverResponse>,
  /// Success time.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub success_time: Option<String>,
}

/// Decrypted transfer result notification (`event_type = TRANSFER.SUCCESS`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DecryptTransferResult {
  /// Merchant id.
  #[serde(default, rename = "mch_id", skip_serializing_if = "Option::is_none")]
  pub mch_id: Option<String>,
  /// Merchant transfer bill number.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub out_bill_no: Option<String>,
  /// Douyin transfer bill number.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub transfer_bill_no: Option<String>,
  /// State.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub state: Option<String>,
  /// Transfer amount (a string in notifications).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub transfer_amount: Option<String>,
  /// Receiver openid.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub openid: Option<String>,
  /// Creation time.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub create_time: Option<String>,
  /// Update time.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub update_time: Option<String>,
}

/// Parsed Douyin Pay notification envelope (before decrypting `resource`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DouyinNotify {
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
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub summary: Option<String>,
  /// Resource type, usually `encrypt-resource`.
  #[serde(default)]
  pub resource_type: String,
  /// Encrypted resource.
  #[serde(default)]
  pub resource: NotifyResource,
}
