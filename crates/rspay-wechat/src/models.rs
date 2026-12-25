//! Wire models for WeChat Pay v3 APIs.

use serde::{Deserialize, Serialize};

use rspay_core::Amount;

/// A profit-sharing receiver in a `POST /v3/profitsharing/orders` request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitSharingReceiver {
  /// Receiver type, e.g. `MERCHANT_ID`, `PERSONAL_OPENID`.
  #[serde(rename = "type")]
  pub receiver_type: String,
  /// Receiver account (merchant id or openid).
  pub account: String,
  /// Sharing amount in cents.
  pub amount: i64,
  /// Sharing description.
  pub description: String,
}

/// Request body of `POST /v3/profitsharing/orders`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitSharingOrderRequest {
  /// Merchant appid.
  pub appid: String,
  /// WeChat Pay transaction id of the paid order.
  pub transaction_id: String,
  /// Merchant profit-sharing order number.
  pub out_order_no: String,
  /// Receiver list.
  pub receivers: Vec<ProfitSharingReceiver>,
  /// Whether to unfreeze the remaining amount after sharing.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub unfreeze_unsplit: Option<bool>,
}

/// Response of `POST /v3/profitsharing/orders`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitSharingOrderResponse {
  /// Sub merchant id (service-provider mode).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_mchid: Option<String>,
  /// WeChat Pay transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant profit-sharing order number.
  #[serde(default)]
  pub out_order_no: String,
  /// WeChat profit-sharing order id.
  #[serde(default)]
  pub order_id: String,
  /// `PROCESSING` or `FINISHED`.
  #[serde(default)]
  pub state: String,
  /// Receiver results.
  #[serde(default)]
  pub receivers: Vec<ProfitSharingReceiverResult>,
}

/// Per-receiver result inside a profit-sharing response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitSharingReceiverResult {
  /// Receiver type.
  #[serde(rename = "type", default)]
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
  /// `PENDING`, `SUCCESS` or `CLOSED`.
  #[serde(default)]
  pub result: String,
  /// Failure reason.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub fail_reason: Option<String>,
  /// Detail id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub detail_id: Option<String>,
}

impl ProfitSharingOrderResponse {
  /// Total amount shared to receivers, in cents.
  pub fn total_shared(&self) -> Amount {
    Amount::from_cents(self.receivers.iter().map(|r| r.amount).sum())
  }
}

/// Request body of `POST /v3/profitsharing/return-orders`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitSharingReturnRequest {
  /// Sub merchant id (service-provider mode).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sub_mchid: Option<String>,
  /// Original profit-sharing order id.
  pub order_id: String,
  /// Original merchant profit-sharing order number.
  pub out_order_no: String,
  /// Merchant return order number.
  pub out_return_no: String,
  /// Merchant id receiving the returned amount.
  pub return_mchid: String,
  /// Amount to return in cents.
  pub amount: i64,
  /// Return description.
  pub description: String,
}

/// Response of `POST /v3/profitsharing/return-orders`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitSharingReturnResponse {
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_mchid: Option<String>,
  /// Original profit-sharing order id.
  #[serde(default)]
  pub order_id: String,
  /// Merchant profit-sharing order number.
  #[serde(default)]
  pub out_order_no: String,
  /// Merchant return order number.
  #[serde(default)]
  pub out_return_no: String,
  /// WeChat return order id.
  #[serde(default)]
  pub return_id: String,
  /// Merchant receiving the returned amount.
  #[serde(default)]
  pub return_mchid: String,
  /// Returned amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// `PROCESSING`, `SUCCESS` or `FAILED`.
  #[serde(default)]
  pub result: String,
  /// Failure reason.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub fail_reason: Option<String>,
}

/// Request body of `POST /v3/profitsharing/orders/unfreeze`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitSharingUnfreezeRequest {
  /// Sub merchant id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sub_mchid: Option<String>,
  /// WeChat Pay transaction id.
  pub transaction_id: String,
  /// Merchant unfreeze order number.
  pub out_order_no: String,
  /// Unfreeze description.
  pub description: String,
}

/// Response of `POST /v3/profitsharing/orders/unfreeze`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitSharingUnfreezeResponse {
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_mchid: Option<String>,
  /// WeChat Pay transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant unfreeze order number.
  #[serde(default)]
  pub out_order_no: String,
  /// WeChat profit-sharing order id.
  #[serde(default)]
  pub order_id: String,
  /// `PROCESSING` or `FINISHED`.
  #[serde(default)]
  pub state: String,
}

/// Request body of `POST /v3/profitsharing/receivers/add`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitSharingAddReceiverRequest {
  /// Sub merchant id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sub_mchid: Option<String>,
  /// Receiver type.
  #[serde(rename = "type")]
  pub receiver_type: String,
  /// Receiver account.
  pub account: String,
  /// Receiver name.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<String>,
  /// Relation type, e.g. `STORE`, `STAFF`, `USER`.
  pub relation_type: String,
  /// Custom relation description when `relation_type == "CUSTOM"`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub custom_relation: Option<String>,
}

/// Response of `POST /v3/profitsharing/receivers/add` and `/delete`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitSharingReceiverResponse {
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_mchid: Option<String>,
  /// Receiver type.
  #[serde(rename = "type", default)]
  pub receiver_type: String,
  /// Receiver account.
  #[serde(default)]
  pub account: String,
  /// Relation type.
  #[serde(default)]
  pub relation_type: String,
  /// Custom relation.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub custom_relation: Option<String>,
}

/// A single transfer detail inside `POST /v3/transfer/batches`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferDetailInput {
  /// Merchant detail number, unique per batch.
  pub out_detail_no: String,
  /// Transfer amount in cents.
  pub transfer_amount: i64,
  /// Transfer remark shown to the receiver.
  pub transfer_remark: String,
  /// Receiver openid under the merchant appid.
  pub openid: String,
  /// Receiver real name, encrypted with WeChat Pay public key when required.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub user_name: Option<String>,
}

/// Request body of `POST /v3/transfer/batches`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferBatchRequest {
  /// Merchant appid.
  pub appid: String,
  /// Merchant batch number.
  pub out_batch_no: String,
  /// Batch name.
  pub batch_name: String,
  /// Batch remark.
  pub batch_remark: String,
  /// Total amount in cents (must equal the sum of detail amounts).
  pub total_amount: i64,
  /// Total number of details.
  pub total_num: i64,
  /// Detail list.
  pub transfer_detail_list: Vec<TransferDetailInput>,
  /// Transfer scene id, e.g. `1000` (cash), `1001` (withdraw).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub transfer_scene_id: Option<String>,
}

/// Response of `POST /v3/transfer/batches`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferBatchResponse {
  /// Merchant batch number.
  #[serde(default)]
  pub out_batch_no: String,
  /// WeChat batch id.
  #[serde(default)]
  pub batch_id: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
}

/// A transfer batch returned by the query APIs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferBatchInfo {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Merchant batch number.
  #[serde(default)]
  pub out_batch_no: String,
  /// WeChat batch id.
  #[serde(default)]
  pub batch_id: String,
  /// Appid.
  #[serde(default)]
  pub appid: String,
  /// Batch status, e.g. `ACCEPTED`, `PROCESSING`, `FINISHED`, `CLOSED`.
  #[serde(default)]
  pub batch_status: String,
  /// Batch type.
  #[serde(default)]
  pub batch_type: Option<String>,
  /// Batch name.
  #[serde(default)]
  pub batch_name: Option<String>,
  /// Batch remark.
  #[serde(default)]
  pub batch_remark: Option<String>,
  /// Close reason.
  #[serde(default)]
  pub close_reason: Option<String>,
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: i64,
  /// Total number of details.
  #[serde(default)]
  pub total_num: i64,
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
  /// Creation time.
  #[serde(default)]
  pub create_time: Option<String>,
  /// Update time.
  #[serde(default)]
  pub update_time: Option<String>,
}

/// A transfer detail returned by the query APIs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferDetailInfo {
  /// WeChat detail id.
  #[serde(default)]
  pub detail_id: String,
  /// Merchant detail number.
  #[serde(default)]
  pub out_detail_no: String,
  /// `PROCESSING`, `SUCCESS` or `FAIL`.
  #[serde(default)]
  pub detail_status: String,
  /// Transfer amount in cents.
  #[serde(default)]
  pub transfer_amount: i64,
  /// Transfer remark.
  #[serde(default)]
  pub transfer_remark: String,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Receiver openid.
  #[serde(default)]
  pub openid: String,
  /// Initiate time.
  #[serde(default)]
  pub initiate_time: Option<String>,
  /// Update time.
  #[serde(default)]
  pub update_time: Option<String>,
}

/// Response of the transfer batch query APIs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferBatchQueryResponse {
  /// Batch info.
  pub transfer_batch: TransferBatchInfo,
  /// Detail list (present when the batch is finished).
  #[serde(default)]
  pub transfer_detail_list: Vec<TransferDetailInfo>,
}

// ============================================================================
// Bill (对账单) models
// ============================================================================

/// Request to apply for a daily bill (`GET /v3/bill/tradebill` etc.).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillQuery {
  /// Bill date in `YYYY-MM-DD` format (defaults to yesterday when omitted).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub bill_date: Option<String>,
  /// Bill type, e.g. `ALL`, `SUCCESS`, `REFUND`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub bill_type: Option<String>,
  /// Tar type, e.g. `GZIP`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub tar_type: Option<String>,
  /// Account type for fund flow bills (`ALL`, `Basic`, `Operation`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub account_type: Option<String>,
}

/// Response of the bill application APIs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillDownloadResponse {
  /// Hash algorithm, e.g. `SHA1`.
  #[serde(default)]
  pub hash_type: String,
  /// Hash value of the decompressed bill file.
  #[serde(default)]
  pub hash_value: String,
  /// Temporary download URL.
  #[serde(default)]
  pub download_url: String,
}

// ============================================================================
// Merchant transfer bills (新版商家转账 /v3/fund-app/mch-transfer/...)
// ============================================================================

/// Request body of `POST /v3/fund-app/mch-transfer/transfer-bills`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferBillRequest {
  /// Merchant appid.
  pub appid: String,
  /// Merchant transfer bill number.
  pub out_bill_no: String,
  /// Transfer scene id, e.g. `1000`.
  pub transfer_scene_id: String,
  /// Receiver openid.
  pub openid: String,
  /// Transfer amount in cents.
  pub transfer_amount: i64,
  /// Transfer remark.
  pub transfer_remark: String,
  /// Asynchronous notification URL.
  pub notify_url: String,
  /// Receiver name, encrypted with the WeChat Pay public key when required.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub user_name: Option<String>,
  /// Scene report info list.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub transfer_scene_report_infos: Option<Vec<TransferSceneReportInfo>>,
}

/// Scene report info entry for transfer bills.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferSceneReportInfo {
  /// Info type.
  pub info_type: String,
  /// Info content.
  pub info_content: String,
}

/// Response of `POST /v3/fund-app/mch-transfer/transfer-bills`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferBillResponse {
  /// Merchant transfer bill number.
  #[serde(default)]
  pub out_bill_no: String,
  /// WeChat transfer bill number.
  #[serde(default)]
  pub transfer_bill_no: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// State: `ACCEPTED`, `TRANSFERING`, `SUCCESS`, `FAIL`.
  #[serde(default)]
  pub state: String,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Package info for the mini-program confirmation page.
  #[serde(default)]
  pub package_info: Option<String>,
}

/// Response of `POST /v3/fund-app/mch-transfer/transfer-bills/out-bill-no/{out_bill_no}/cancel`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferBillCancelResponse {
  /// Merchant transfer bill number.
  #[serde(default)]
  pub out_bill_no: String,
  /// WeChat transfer bill number.
  #[serde(default)]
  pub transfer_bill_no: String,
  /// State.
  #[serde(default)]
  pub state: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
}

/// Response of the transfer bill query APIs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferBillQueryResponse {
  /// Merchant id.
  #[serde(default, rename = "mch_id")]
  pub mch_id: String,
  /// Merchant transfer bill number.
  #[serde(default)]
  pub out_bill_no: String,
  /// WeChat transfer bill number.
  #[serde(default)]
  pub transfer_bill_no: String,
  /// Appid.
  #[serde(default)]
  pub appid: String,
  /// State: `ACCEPTED`, `TRANSFERING`, `SUCCESS`, `FAIL`, `CANCELING`, `CANCELLED`.
  #[serde(default)]
  pub state: String,
  /// Transfer amount in cents.
  #[serde(default)]
  pub transfer_amount: i64,
  /// Transfer remark.
  #[serde(default)]
  pub transfer_remark: String,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Receiver openid.
  #[serde(default)]
  pub openid: String,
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

// ============================================================================
// Transfer electronic receipts (转账电子回单)
// ============================================================================

/// Request body of `POST /v3/transfer/bill-receipt` (batch receipt).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferReceiptRequest {
  /// Merchant batch number.
  pub out_batch_no: String,
}

/// Request body of `POST /v3/transfer-detail/electronic-receipts` (detail receipt).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferDetailReceiptRequest {
  /// Receipt acceptance type, e.g. `BATCH` or `DETAIL`.
  pub accept_type: String,
  /// Merchant batch number.
  pub out_batch_no: String,
  /// Merchant detail number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_detail_no: Option<String>,
}

/// Response of the transfer electronic receipt APIs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferReceiptResponse {
  /// Receipt acceptance type (detail receipts only).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub accept_type: Option<String>,
  /// Merchant batch number.
  #[serde(default)]
  pub out_batch_no: String,
  /// Merchant detail number (detail receipts only).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub out_detail_no: Option<String>,
  /// Receipt application number.
  #[serde(default)]
  pub signature_no: String,
  /// `ACCEPTED` or `FINISHED`.
  #[serde(default)]
  pub signature_status: String,
  /// Hash algorithm.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub hash_type: Option<String>,
  /// Hash value.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub hash_value: Option<String>,
  /// Receipt download URL (present when finished).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub download_url: Option<String>,
  /// Creation time.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub create_time: Option<String>,
  /// Update time.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub update_time: Option<String>,
}

// ============================================================================
// Combine transactions (合单支付) and partner transactions (服务商) models
// ============================================================================

/// Amount object used by WeChat Pay v3 payment APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WxAmount {
  /// Total amount in cents.
  #[serde(default)]
  pub total: i64,
  /// Payer-paid amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payer_total: Option<i64>,
  /// Discount total in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub discount_total: Option<i64>,
  /// ISO-4217 currency code (defaults to `CNY`).
  #[serde(default = "default_cny")]
  pub currency: String,
  /// Payer currency.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payer_currency: Option<String>,
}

impl WxAmount {
  /// Build a `CNY` amount from cents.
  pub fn cny(total: i64) -> Self {
    Self {
      total,
      currency: "CNY".to_string(),
      ..Self::default()
    }
  }
}

fn default_cny() -> String {
  "CNY".to_string()
}

/// Response carrying a `prepay_id` (JSAPI / App prepay).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PrepayResponse {
  /// Prepay id valid for 2 hours.
  #[serde(default)]
  pub prepay_id: String,
}

/// Response carrying a `code_url` (Native prepay).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NativeResponse {
  /// QR code URL.
  #[serde(default)]
  pub code_url: String,
}

/// Response carrying an `h5_url` (H5 prepay).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct H5Response {
  /// H5 payment URL valid for 5 minutes.
  #[serde(default)]
  pub h5_url: String,
}

/// Payer info of a direct-merchant order query / notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderPayer {
  /// User openid under the merchant appid.
  #[serde(default)]
  pub openid: String,
  /// User openid under the sub appid (service-provider mode).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_openid: Option<String>,
}

/// Response of `GET /v3/pay/transactions/id/{transaction_id}` and
/// `GET /v3/pay/transactions/out-trade-no/{out_trade_no}` (direct merchant).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryOrderResponse {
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
  /// Trade type (`JSAPI`, `NATIVE`, `APP`, `MICROPAY`, `MWEB`, `FACEPAY`).
  #[serde(default)]
  pub trade_type: String,
  /// Trade state (`SUCCESS`, `REFUND`, `NOTPAY`, `CLOSED`, `REVOKED`,
  /// `USERPAYING`, `PAYERROR`).
  #[serde(default)]
  pub trade_state: String,
  /// Trade state description.
  #[serde(default)]
  pub trade_state_desc: String,
  /// Bank type.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub bank_type: Option<String>,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Payment success time (RFC 3339).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub success_time: Option<String>,
  /// Payer info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payer: Option<OrderPayer>,
  /// Amount info (present when paid).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub amount: Option<WxAmount>,
  /// Scene info (raw JSON).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub scene_info: Option<serde_json::Value>,
  /// Promotion detail (raw JSON).
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub promotion_detail: Vec<serde_json::Value>,
}

/// Amount object used by combine transactions (`total_amount` / `payer_amount`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CombineAmount {
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: i64,
  /// Currency code (defaults to `CNY`).
  #[serde(default = "default_cny")]
  pub currency: String,
  /// Payer-paid amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payer_amount: Option<i64>,
  /// Payer currency.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payer_currency: Option<String>,
  /// Settlement exchange rate.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub settlement_rate: Option<i64>,
}

impl CombineAmount {
  /// Build a `CNY` amount from cents.
  pub fn cny(total_amount: i64) -> Self {
    Self {
      total_amount,
      currency: "CNY".to_string(),
      ..Self::default()
    }
  }
}

/// One sub-order of a combine transaction request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CombineSubOrderRequest {
  /// Sub-merchant id that initiates the sub-order.
  pub mchid: String,
  /// Sub-merchant order number.
  pub out_trade_no: String,
  /// Sub-merchant id (service-provider mode).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sub_mchid: Option<String>,
  /// Attached data returned in queries and notifications.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
  /// Sub-order description.
  pub description: String,
  /// Sub-order amount.
  pub amount: CombineAmount,
  /// Sub-order payer.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub payer: Option<CombinePayerInfo>,
  /// Settlement info (raw JSON).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub settle_info: Option<serde_json::Value>,
  /// Goods detail (raw JSON).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub goods_detail: Option<Vec<serde_json::Value>>,
}

/// Payer info of a combine transaction.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CombinePayerInfo {
  /// User openid under the combine appid.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub openid: Option<String>,
  /// User openid under the sub appid.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_openid: Option<String>,
}

/// Request body shared by the combine transaction endpoints
/// (`/v3/combine-transactions/{native,jsapi,app,h5}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CombineTransactionRequest {
  /// Combine appid (defaults to the configured app id).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub combine_appid: Option<String>,
  /// Combine merchant id (defaults to the configured merchant id).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub combine_mchid: Option<String>,
  /// Combine order number.
  pub combine_out_trade_no: String,
  /// Sub-orders (up to 50).
  pub sub_orders: Vec<CombineSubOrderRequest>,
  /// Scene info (raw JSON, e.g. `payer_client_ip`).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub scene_info: Option<serde_json::Value>,
  /// Payer info for JSAPI / mini-program payments.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub combine_payer_info: Option<CombinePayerInfo>,
  /// Order start time (RFC 3339).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_start: Option<String>,
  /// Order expiry time (RFC 3339).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_expire: Option<String>,
  /// Asynchronous notification URL.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// Settlement info (raw JSON).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub settle_info: Option<serde_json::Value>,
}

/// Sub-order state returned by the combine query API.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CombineSubOrderInfo {
  /// Sub-merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Trade type.
  #[serde(default)]
  pub trade_type: String,
  /// Trade state (`SUCCESS`, `REFUND`, `NOTPAY`, `CLOSED`, ...).
  #[serde(default)]
  pub trade_state: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Payment success time.
  #[serde(default)]
  pub success_time: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Sub-merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Amount (present when paid).
  #[serde(default)]
  pub amount: Option<CombineAmount>,
}

/// Response of `GET /v3/combine-transactions/out-trade-no/{combine_out_trade_no}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CombineQueryResponse {
  /// Combine appid.
  #[serde(default)]
  pub combine_appid: String,
  /// Combine merchant id.
  #[serde(default)]
  pub combine_mchid: String,
  /// Combine order number.
  #[serde(default)]
  pub combine_out_trade_no: String,
  /// Scene info (raw JSON).
  #[serde(default)]
  pub scene_info: Option<serde_json::Value>,
  /// Sub-orders.
  #[serde(default)]
  pub sub_orders: Vec<CombineSubOrderInfo>,
  /// Payer info.
  #[serde(default)]
  pub combine_payer_info: Option<CombinePayerInfo>,
}

/// Payer info of a partner (service-provider) transaction.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnerPayer {
  /// User openid under the service-provider appid.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sp_openid: Option<String>,
  /// User openid under the sub-merchant appid.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_openid: Option<String>,
}

/// Request body shared by the partner transaction endpoints
/// (`/v3/pay/partner/transactions/{native,jsapi,app,h5}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnerTransactionRequest {
  /// Service-provider appid (defaults to the configured app id).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sp_appid: Option<String>,
  /// Service-provider merchant id (defaults to the configured merchant id).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sp_mchid: Option<String>,
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// Sub-merchant appid.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_appid: Option<String>,
  /// Order description.
  pub description: String,
  /// Merchant order number.
  pub out_trade_no: String,
  /// Order expiry time (RFC 3339).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_expire: Option<String>,
  /// Attached data.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
  /// Asynchronous notification URL.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// Goods tag.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub goods_tag: Option<String>,
  /// Settlement info (raw JSON).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub settle_info: Option<serde_json::Value>,
  /// Order amount.
  pub amount: WxAmount,
  /// Payer info (JSAPI / mini-program).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payer: Option<PartnerPayer>,
  /// Order detail (raw JSON).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub detail: Option<serde_json::Value>,
  /// Scene info (raw JSON).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub scene_info: Option<serde_json::Value>,
}

/// Response of the partner order query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnerQueryResponse {
  /// Service-provider appid.
  #[serde(default)]
  pub sp_appid: String,
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Sub-merchant appid.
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
  /// Trade state (`SUCCESS`, `REFUND`, `NOTPAY`, `CLOSED`, ...).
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
  /// Amount (present when paid).
  #[serde(default)]
  pub amount: Option<WxAmount>,
  /// Scene info (raw JSON).
  #[serde(default)]
  pub scene_info: Option<serde_json::Value>,
  /// Promotion detail (raw JSON).
  #[serde(default)]
  pub promotion_detail: Vec<serde_json::Value>,
}

// ============================================================================
// Papay scheduled deduction (委托代扣 / 扣费服务 v3) models
// ============================================================================

/// Amount used by papay APIs (`total` in cents + optional `currency`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayAmount {
  /// Amount in cents.
  pub total: i64,
  /// Currency, defaults to `CNY`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub currency: Option<String>,
}

/// Deduction schedule attached to a pre-sign request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayDeductSchedule {
  /// Estimated deduction date (`yyyy-MM-DD`).
  pub estimated_deduct_date: String,
  /// Estimated deduction amount.
  pub estimated_deduct_amount: PapayAmount,
  /// Product description shown to the user.
  pub description: String,
}

/// Request body shared by the four pre-sign endpoints
/// (`/v3/papay/scheduled-deduct-sign/contracts/pre-entrust-sign/{mini-program,app,h5,jsapi}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayPreSignRequest {
  /// Merchant appid (defaults to the configured app id).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub appid: Option<String>,
  /// User openid (required for JSAPI and mini-program signing).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub openid: Option<String>,
  /// Withholding template id.
  pub plan_id: i64,
  /// Merchant contract code.
  pub out_contract_code: String,
  /// Account name shown on the signing page.
  pub contract_display_account: String,
  /// HTTPS callback URL for signing results.
  pub contract_notify_url: String,
  /// Merchant user code (multi-account scenarios).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub out_user_code: Option<String>,
  /// Deduction schedule (required for scheduled-deduction templates).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub deduct_schedule: Option<PapayDeductSchedule>,
  /// H5 return navigation settings (raw JSON).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub jump_control: Option<serde_json::Value>,
}

/// Response of the mini-program pre-sign endpoint.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayPreSignMiniProgramResponse {
  /// Pre-sign id valid for 10 minutes.
  #[serde(default)]
  pub pre_entrustweb_id: String,
  /// Appid of the signing mini-program.
  #[serde(default)]
  pub redirect_appid: String,
  /// Path of the signing mini-program.
  #[serde(default)]
  pub redirect_path: String,
}

/// Response of the App pre-sign endpoint.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayPreSignAppResponse {
  /// Pre-sign id valid for 10 minutes.
  #[serde(default)]
  pub pre_entrustweb_id: String,
  /// Signing mini-program username.
  #[serde(default)]
  pub miniprogram_username: String,
  /// Signing mini-program path.
  #[serde(default)]
  pub miniprogram_path: String,
}

/// Response of the H5 / JSAPI pre-sign endpoints.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayPreSignRedirectResponse {
  /// Signing redirect URL valid for 10 minutes.
  #[serde(default)]
  pub redirect_url: String,
}

/// Termination info of a contract (present when `contract_state == "TERMINATED"`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayContractTerminateInfo {
  /// `USER_TERMINATE`, `MCH_API_TERMINATE`, `WEPAY_WEB_TERMINATE`,
  /// `CUSTOMER_SERVICE_TERMINATE` or `SYSTEM_TERMINATE`.
  #[serde(default)]
  pub contract_termination_mode: String,
  /// Termination time (RFC 3339).
  #[serde(default)]
  pub contract_terminated_time: String,
  /// Termination remark.
  #[serde(default)]
  pub contract_termination_remark: Option<String>,
}

/// Deduction schedule details returned by the contract query API.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayDeductScheduleDetail {
  /// Estimated deduction date (`yyyy-MM-DD`).
  #[serde(default)]
  pub estimated_deduct_date: String,
  /// Estimated deduction amount.
  #[serde(default)]
  pub estimated_deduct_amount: Option<PapayAmount>,
  /// `NO_SCHEDULED`, `SCHEDULED`, `PAID` or `EXPIRED`.
  #[serde(default)]
  pub schedule_state: String,
  /// Scheduled amount.
  #[serde(default)]
  pub scheduled_amount: Option<PapayAmount>,
  /// Actual deducted amount.
  #[serde(default)]
  pub deduct_amount: Option<PapayAmount>,
  /// Actual deduction date (`yyyy-MM-DD`).
  #[serde(default)]
  pub deduct_date: Option<String>,
}

/// Contract returned by the query and terminate APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayContract {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Contract id.
  #[serde(default)]
  pub contract_id: String,
  /// Appid.
  #[serde(default)]
  pub appid: String,
  /// Withholding template id.
  #[serde(default)]
  pub plan_id: i64,
  /// Merchant contract code.
  #[serde(default)]
  pub out_contract_code: String,
  /// Account name shown on the signing page.
  #[serde(default)]
  pub contract_display_account: String,
  /// `SIGNED`, `TERMINATED`, `SIGN_FAILED` or `TO_BE_RENEWED`.
  #[serde(default)]
  pub contract_state: String,
  /// Signing time (RFC 3339).
  #[serde(default)]
  pub contract_signed_time: Option<String>,
  /// Expiry time (RFC 3339).
  #[serde(default)]
  pub contract_expired_time: Option<String>,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Termination info.
  #[serde(default)]
  pub contract_terminate_info: Option<PapayContractTerminateInfo>,
  /// Merchant user code.
  #[serde(default)]
  pub out_user_code: Option<String>,
  /// Deduction schedule details.
  #[serde(default)]
  pub deduct_schedule: Option<PapayDeductScheduleDetail>,
}

/// Request body of `POST /v3/papay/pay/schedules/contract-id/{contract_id}/schedule`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayScheduleRequest {
  /// Merchant appid (defaults to the configured app id).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub appid: Option<String>,
  /// Scheduled amount.
  pub schedule_amount: PapayAmount,
}

/// Response of the schedule create and query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayScheduleResponse {
  /// `NO_SCHEDULED`, `SCHEDULED`, `PAID` or `EXPIRED`.
  #[serde(default)]
  pub schedule_state: String,
  /// Deduction start date (`yyyy-MM-DD`).
  #[serde(default)]
  pub deduct_start_date: Option<String>,
  /// Deduction end date (`yyyy-MM-DD`).
  #[serde(default)]
  pub deduct_end_date: Option<String>,
  /// Scheduled amount.
  #[serde(default)]
  pub scheduled_amount: Option<PapayAmount>,
  /// Actual deducted amount.
  #[serde(default)]
  pub deduct_amount: Option<PapayAmount>,
  /// Actual deduction date (`yyyy-MM-DD`).
  #[serde(default)]
  pub deduct_date: Option<String>,
}

/// Request body of `POST /v3/papay/pay/transactions/apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayApplyRequest {
  /// Merchant appid (defaults to the configured app id).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub appid: Option<String>,
  /// Merchant order number.
  pub out_trade_no: String,
  /// Order description.
  pub description: String,
  /// Asynchronous notification URL.
  pub transaction_notify_url: String,
  /// Contract id.
  pub contract_id: String,
  /// Deduction amount (must equal the reserved amount).
  pub amount: PapayAmount,
  /// Goods tag.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub goods_tag: Option<String>,
  /// Attached data.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
}

/// Response of `POST /v3/papay/pay/transactions/apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayApplyResponse {
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Actual deduction amount.
  #[serde(default)]
  pub amount: Option<PapayAmount>,
}

// ============================================================================
// Ecommerce (电商收付通) models: applyment, profit sharing, subsidies, refund,
// balance and withdraw
// ============================================================================

/// Request body of `POST /v3/ecommerce/applyments/` (二级商户进件).
///
/// The request contains nested business documents whose schemas vary by
/// subject type and merchant category; pass them as JSON values.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceApplyRequest {
  /// Merchant business application number.
  pub out_request_no: String,
  /// Organization type: `2401` enterprise, `2500` individual business,
  /// `4` personal seller, `2` government, `3` organization.
  pub organization_type: String,
  /// Whether the merchant has a business license (`true` / `false`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub need_account_info: Option<bool>,
  /// Business license info (`business_license_info`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub business_license_info: Option<serde_json::Value>,
  /// Organization certificate info (`organization_cert_info`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub organization_cert_info: Option<serde_json::Value>,
  /// Merchant name (`merchant_shortname`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub merchant_shortname: Option<String>,
  /// Legal representative / responsible person info (`id_holder_info`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub id_holder_info: Option<serde_json::Value>,
  /// Super administrator info (`admin_info`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub admin_info: Option<serde_json::Value>,
  /// Settlement account info (`account_info`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub account_info: Option<serde_json::Value>,
  /// Contact info (`contact_info`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub contact_info: Option<serde_json::Value>,
  /// Sales scene info (`sales_scene_info`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sales_scene_info: Option<serde_json::Value>,
  /// Merchant category and qualification info (`business_info`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub business_info: Option<serde_json::Value>,
  /// Additional materials (`additional_info`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub additional_info: Option<serde_json::Value>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /v3/ecommerce/applyments/`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceApplyResponse {
  /// WeChat application id.
  #[serde(default)]
  pub applyment_id: i64,
  /// Merchant business application number.
  #[serde(default)]
  pub out_request_no: String,
}

/// Audit detail of an application.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceAuditDetail {
  /// Rejected field name.
  #[serde(default)]
  pub param_name: String,
  /// Reject reason.
  #[serde(default)]
  pub reject_reason: String,
}

/// Account validation info returned while the application is being reviewed.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceAccountValidation {
  /// Account name.
  #[serde(default)]
  pub account_name: String,
  /// Account number.
  #[serde(default)]
  pub account_no: String,
  /// Verification amount in cents.
  #[serde(default)]
  pub pay_amount: i64,
  /// Destination account number.
  #[serde(default)]
  pub destination_account_number: String,
  /// Destination account name.
  #[serde(default)]
  pub destination_account_name: String,
  /// Destination bank.
  #[serde(default)]
  pub destination_account_bank: String,
  /// City.
  #[serde(default)]
  pub city: String,
  /// Remark.
  #[serde(default)]
  pub remark: String,
  /// Deadline.
  #[serde(default)]
  pub deadline: String,
}

/// Response of the ecommerce applyment status query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceApplyStatusResponse {
  /// Application state, e.g. `AUDITING`, `REJECTED`, `NEED_SIGN`, `FINISH`.
  #[serde(default)]
  pub applyment_state: String,
  /// State description.
  #[serde(default)]
  pub applyment_state_desc: String,
  /// Sign state.
  #[serde(default)]
  pub sign_state: String,
  /// Sign URL.
  #[serde(default)]
  pub sign_url: String,
  /// Assigned sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Account validation info.
  #[serde(default)]
  pub account_validation: Option<EcommerceAccountValidation>,
  /// Audit details.
  #[serde(default)]
  pub audit_detail: Vec<EcommerceAuditDetail>,
  /// Legal validation URL.
  #[serde(default)]
  pub legal_validation_url: String,
  /// Merchant business application number.
  #[serde(default)]
  pub out_request_no: String,
  /// WeChat application id.
  #[serde(default)]
  pub applyment_id: i64,
}

/// One receiver in an ecommerce profit-sharing request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceReceiverRequest {
  /// Receiver type: `MERCHANT_ID`, `PERSONAL_OPENID`, `PERSONAL_SUB_OPENID`.
  #[serde(rename = "type")]
  pub receiver_type: String,
  /// Receiver account.
  pub receiver_account: String,
  /// Receiver description.
  pub description: String,
  /// Sharing amount in cents.
  pub amount: i64,
}

/// Request body of `POST /v3/ecommerce/profitsharing/orders`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceProfitShareRequest {
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// WeChat Pay transaction id.
  pub transaction_id: String,
  /// Merchant profit-sharing order number.
  pub out_order_no: String,
  /// Receivers.
  pub receivers: Vec<EcommerceReceiverRequest>,
  /// Whether to unfreeze the remaining amount after sharing.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub unfreeze_unsplit: Option<bool>,
}

/// Per-receiver result in an ecommerce profit-sharing response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceReceiverResult {
  /// Receiver amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Description.
  #[serde(default)]
  pub description: String,
  /// Receiver type.
  #[serde(rename = "type", default)]
  pub receiver_type: String,
  /// Receiver account.
  #[serde(default)]
  pub receiver_account: String,
  /// Receiver merchant id.
  #[serde(default)]
  pub receiver_mchid: String,
  /// `PENDING`, `SUCCESS` or `CLOSED`.
  #[serde(default)]
  pub result: String,
  /// Detail id.
  #[serde(default)]
  pub detail_id: String,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Finish time.
  #[serde(default)]
  pub finish_time: String,
}

/// Response of `POST /v3/ecommerce/profitsharing/orders` and the query API.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceProfitShareResponse {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant profit-sharing order number.
  #[serde(default)]
  pub out_order_no: String,
  /// WeChat profit-sharing order id.
  #[serde(default)]
  pub order_id: String,
  /// `PROCESSING` or `FINISHED`.
  #[serde(default)]
  pub status: String,
  /// Receiver results.
  #[serde(default)]
  pub receivers: Vec<EcommerceReceiverResult>,
  /// Finished amount (finish query only).
  #[serde(default)]
  pub finish_amount: i64,
  /// Finish description (finish query only).
  #[serde(default)]
  pub finish_description: Option<String>,
}

/// Request body of `POST /v3/ecommerce/profitsharing/returnorders`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceProfitShareReturnRequest {
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// WeChat profit-sharing order id.
  pub order_id: String,
  /// Merchant profit-sharing order number.
  pub out_order_no: String,
  /// Merchant return order number.
  pub out_return_no: String,
  /// Merchant receiving the returned amount.
  pub return_mchid: String,
  /// Return amount in cents.
  pub amount: i64,
  /// Return description.
  pub description: String,
}

/// Response of the ecommerce profit-sharing return create and query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceProfitShareReturnResponse {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// WeChat profit-sharing order id.
  #[serde(default)]
  pub order_id: String,
  /// Merchant profit-sharing order number.
  #[serde(default)]
  pub out_order_no: String,
  /// Merchant return order number.
  #[serde(default)]
  pub out_return_no: String,
  /// WeChat return order number.
  #[serde(default)]
  pub return_no: String,
  /// Merchant receiving the returned amount.
  #[serde(default)]
  pub return_mchid: String,
  /// Return amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// `PROCESSING`, `SUCCESS` or `FAILED`.
  #[serde(default)]
  pub result: String,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Finish time.
  #[serde(default)]
  pub finish_time: String,
}

/// Request body of `POST /v3/ecommerce/profitsharing/finish-order`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceProfitShareFinishRequest {
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// WeChat transaction id.
  pub transaction_id: String,
  /// Merchant profit-sharing order number.
  pub out_order_no: String,
  /// Description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,
}

/// Response of `POST /v3/ecommerce/profitsharing/finish-order`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceProfitShareFinishResponse {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant profit-sharing order number.
  #[serde(default)]
  pub out_order_no: String,
  /// WeChat profit-sharing order id.
  #[serde(default)]
  pub order_id: String,
}

/// Response of `GET /v3/ecommerce/profitsharing/orders/{transaction_id}/amounts`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceUnsplitAmountResponse {
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Remaining unsplit amount in cents.
  #[serde(default)]
  pub unsplit_amount: i64,
}

/// Request body of `POST /v3/ecommerce/profitsharing/receivers/{add,delete}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceReceiverRequest2 {
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// Receiver type.
  #[serde(rename = "type")]
  pub receiver_type: String,
  /// Receiver account.
  pub receiver_account: String,
  /// Receiver name (encrypted when required).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub receiver_name: Option<String>,
  /// Relation type, e.g. `STORE`, `STAFF`, `USER`, `PARTNER`, `OTHER`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub relation_type: Option<String>,
}

/// Response of the ecommerce receiver add/delete APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceReceiverResponse {
  /// Receiver type.
  #[serde(rename = "type", default)]
  pub receiver_type: String,
  /// Receiver account.
  #[serde(default)]
  pub receiver_account: String,
  /// Receiver name (encrypted).
  #[serde(default)]
  pub receiver_name: Option<String>,
}

/// Request body of `POST /v3/ecommerce/subsidies/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceSubsidiesRequest {
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// WeChat Pay transaction id.
  pub transaction_id: String,
  /// Merchant subsidy order number.
  pub out_order_no: String,
  /// Subsidy amount in cents.
  pub amount: i64,
  /// Subsidy description.
  pub description: String,
}

/// Response of `POST /v3/ecommerce/subsidies/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceSubsidiesResponse {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// WeChat subsidy id.
  #[serde(default)]
  pub subsidy_id: String,
  /// Description.
  #[serde(default)]
  pub description: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Result.
  #[serde(default)]
  pub result: String,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
}

/// Request body of `POST /v3/ecommerce/subsidies/return`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceSubsidiesReturnRequest {
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// WeChat transaction id.
  pub transaction_id: String,
  /// Merchant subsidy return order number.
  pub out_order_no: String,
  /// Return amount in cents.
  pub amount: i64,
  /// Return description.
  pub description: String,
}

/// Response of `POST /v3/ecommerce/subsidies/return`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceSubsidiesReturnResponse {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// WeChat subsidy return id.
  #[serde(default)]
  pub subsidy_refund_id: String,
  /// WeChat refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Merchant subsidy return order number.
  #[serde(default)]
  pub out_order_no: String,
  /// Return amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Return description.
  #[serde(default)]
  pub description: String,
  /// Result.
  #[serde(default)]
  pub result: String,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
}

/// Request body of `POST /v3/ecommerce/subsidies/cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceSubsidiesCancelRequest {
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// WeChat transaction id.
  pub transaction_id: String,
  /// Original merchant subsidy order number.
  pub out_order_no: String,
  /// Cancel description.
  pub description: String,
}

/// Response of `POST /v3/ecommerce/subsidies/cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceSubsidiesCancelResponse {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Result.
  #[serde(default)]
  pub result: String,
  /// Description.
  #[serde(default)]
  pub description: String,
}

/// Request body of `POST /v3/ecommerce/refunds/apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceRefundRequest {
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// WeChat Pay transaction id.
  pub transaction_id: String,
  /// Merchant refund number.
  pub out_refund_no: String,
  /// Refund reason.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub reason: Option<String>,
  /// Asynchronous notification URL.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// Refund amount info (`refund` / `from` / `currency`).
  pub amount: serde_json::Value,
}

/// Response of `POST /v3/ecommerce/refunds/apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceRefundResponse {
  /// WeChat refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Merchant refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Refund account.
  #[serde(default)]
  pub refund_account: String,
  /// Amount info.
  #[serde(default)]
  pub amount: Option<EcommerceRefundAmount>,
  /// Promotion refund details.
  #[serde(default)]
  pub promotion_detail: Vec<serde_json::Value>,
}

/// Refund amount info for ecommerce refunds.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceRefundAmount {
  /// Refund amount in cents.
  #[serde(default)]
  pub refund: i64,
  /// Payer refund amount in cents.
  #[serde(default)]
  pub payer_refund: i64,
  /// Discount refund amount in cents.
  #[serde(default)]
  pub discount_refund: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
}

/// Response of the ecommerce refund query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceRefundQueryResponse {
  /// WeChat refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Merchant refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Refund channel.
  #[serde(default)]
  pub channel: String,
  /// User received account.
  #[serde(default)]
  pub user_received_account: String,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Refund status.
  #[serde(default)]
  pub status: String,
  /// Refund account.
  #[serde(default)]
  pub refund_account: Option<String>,
  /// Funds account.
  #[serde(default)]
  pub funds_account: String,
  /// Amount info.
  #[serde(default)]
  pub amount: Option<EcommerceRefundAmount>,
  /// Promotion refund details.
  #[serde(default)]
  pub promotion_detail: Vec<serde_json::Value>,
}

/// Response of the ecommerce refund advance return APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceRefundAdvanceResponse {
  /// WeChat refund id.
  #[serde(default)]
  pub refund_id: String,
  /// WeChat advance return id.
  #[serde(default)]
  pub advance_return_id: String,
  /// Return amount in cents.
  #[serde(default)]
  pub return_amount: i64,
  /// Payer merchant id.
  #[serde(default)]
  pub payer_mchid: String,
  /// Payer account.
  #[serde(default)]
  pub payer_account: String,
  /// Payee merchant id.
  #[serde(default)]
  pub payee_mchid: String,
  /// Payee account.
  #[serde(default)]
  pub payee_account: String,
  /// Result.
  #[serde(default)]
  pub result: String,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
}

/// Request body of `POST /v3/ecommerce/fund/withdraw`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceBalanceWithdrawRequest {
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// Merchant withdraw request number.
  pub out_request_no: String,
  /// Withdraw amount in cents.
  pub amount: i64,
  /// Account type: `BASIC`, `OPERATION`, `FEES`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub account_type: Option<String>,
  /// Withdraw remark.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub remark: Option<String>,
  /// Bank memo.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub bank_memo: Option<String>,
}

/// Response of `POST /v3/ecommerce/fund/withdraw`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceWithdrawResponse {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// WeChat withdraw id.
  #[serde(default)]
  pub withdraw_id: String,
  /// Account type.
  #[serde(default)]
  pub account_type: String,
}

/// Response of the withdraw status query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceWithdrawStatusResponse {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Status: `CREATE_SUCCESS`, `SUCCESS`, `FAIL`, `REFUND`, `CLOSE`, `INIT`.
  #[serde(default)]
  pub status: String,
  /// WeChat withdraw id.
  #[serde(default)]
  pub withdraw_id: String,
  /// Merchant withdraw request number.
  #[serde(default)]
  pub out_request_no: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
  /// Failure reason.
  #[serde(default)]
  pub reason: String,
  /// Remark.
  #[serde(default)]
  pub remark: String,
  /// Bank memo.
  #[serde(default)]
  pub bank_memo: String,
  /// Account type.
  #[serde(default)]
  pub account_type: String,
  /// Account number (last 4 digits).
  #[serde(default)]
  pub account_number: String,
  /// Account bank.
  #[serde(default)]
  pub account_bank: String,
  /// Bank name.
  #[serde(default)]
  pub bank_name: String,
  /// Failure solution.
  #[serde(default)]
  pub solution: String,
}

/// Request body of `POST /v3/merchant/fund/withdraw` (电商平台预约提现).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceWithdrawRequest {
  /// Merchant withdraw request number.
  pub out_request_no: String,
  /// Withdraw amount in cents.
  pub amount: i64,
  /// Account type: `BASIC`, `OPERATION`, `FEES`.
  pub account_type: String,
  /// Withdraw remark.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub remark: Option<String>,
  /// Bank memo.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub bank_memo: Option<String>,
  /// Account info (raw JSON, e.g. `account_type` / `account_number`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub account_info: Option<serde_json::Value>,
}

/// Response of `POST /v3/merchant/fund/withdraw`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceWithdrawCreateResponse {
  /// WeChat withdraw id.
  #[serde(default)]
  pub withdraw_id: String,
  /// Merchant withdraw request number.
  #[serde(default)]
  pub out_request_no: String,
}

/// Response of the ecommerce platform withdraw status query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommercePlatformWithdrawStatusResponse {
  /// Status: `CREATE_SUCCESS`, `SUCCESS`, `FAIL`, `REFUND`, `CLOSE`, `INIT`.
  #[serde(default)]
  pub status: String,
  /// WeChat withdraw id.
  #[serde(default)]
  pub withdraw_id: String,
  /// Merchant withdraw request number.
  #[serde(default)]
  pub out_request_no: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
  /// Failure reason.
  #[serde(default)]
  pub reason: String,
  /// Remark.
  #[serde(default)]
  pub remark: String,
  /// Bank memo.
  #[serde(default)]
  pub bank_memo: String,
  /// Account type.
  #[serde(default)]
  pub account_type: String,
  /// Account number (last 4 digits).
  #[serde(default)]
  pub account_number: String,
  /// Account bank.
  #[serde(default)]
  pub account_bank: String,
  /// Bank name.
  #[serde(default)]
  pub bank_name: String,
  /// Failure solution.
  #[serde(default)]
  pub solution: String,
}

/// Response of the ecommerce real-time balance query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceBalanceResponse {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Account type.
  #[serde(default)]
  pub account_type: String,
  /// Available amount in cents.
  #[serde(default)]
  pub available_amount: i64,
  /// Pending (unavailable) amount in cents.
  #[serde(default)]
  pub pending_amount: i64,
}

/// Response of the merchant balance query APIs (`/v3/merchant/fund/balance/...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantBalanceResponse {
  /// Available amount in cents.
  #[serde(default)]
  pub available_amount: i64,
  /// Pending (unavailable) amount in cents.
  #[serde(default)]
  pub pending_amount: i64,
}

/// One bank income record of a sub-merchant.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceIncomeRecord {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Account type: `BASIC`, `OPERATION`, `FEES`.
  #[serde(default)]
  pub account_type: String,
  /// Income record type.
  #[serde(default)]
  pub income_record_type: String,
  /// WeChat income record id.
  #[serde(default)]
  pub income_record_id: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
  /// Payer bank name.
  #[serde(default)]
  pub bank_name: String,
  /// Payer account name.
  #[serde(default)]
  pub bank_account_name: String,
  /// Payer account number (masked).
  #[serde(default)]
  pub bank_account_number: String,
  /// Recharge remark.
  #[serde(default)]
  pub recharge_remark: String,
}

/// Response of `GET /v3/merchantfund/partner/income-records`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceIncomeRecordResponse {
  /// Income records.
  #[serde(default)]
  pub data: Vec<EcommerceIncomeRecord>,
  /// Pagination links.
  #[serde(default)]
  pub links: Option<serde_json::Value>,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Limit.
  #[serde(default)]
  pub limit: i64,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
}

// ============================================================================
// Pay score (支付分) models
// ============================================================================

/// Post-payment item of a pay-score order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScorePostPayment {
  /// Item name.
  pub name: String,
  /// Amount in cents.
  pub amount: i64,
  /// Billing rule description.
  pub description: String,
  /// Item count.
  pub count: i64,
}

/// Post-payment discount of a pay-score order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScorePostDiscount {
  /// Discount name.
  pub name: String,
  /// Discount description.
  pub description: String,
  /// Discount amount in cents.
  pub amount: i64,
  /// Discount count.
  pub count: i64,
}

/// Risk fund of a pay-score order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreRiskFund {
  /// Risk fund name: `DEPOSIT`, `ADVANCE`, `CASH_DEPOSIT` or `ESTIMATE_ORDER_COST`.
  pub name: String,
  /// Risk description.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,
  /// Risk amount in cents.
  pub amount: i64,
}

/// Service time range of a pay-score order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreTimeRange {
  /// Service start time (`yyyyMMddHHmmss`).
  pub start_time: String,
  /// Start time remark.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub start_time_remark: Option<String>,
  /// Expected service end time (`yyyyMMddHHmmss`).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub end_time: Option<String>,
  /// End time remark.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub end_time_remark: Option<String>,
}

/// Service location of a pay-score order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreLocation {
  /// Start location.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub start_location: Option<String>,
  /// End location.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub end_location: Option<String>,
}

/// Request body of `POST /v3/payscore/serviceorder` (create pay-score order)
/// and `POST /v3/payscore/serviceorder/direct-complete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreOrderCreateRequest {
  /// Service id.
  pub service_id: String,
  /// Merchant service order number.
  pub out_order_no: String,
  /// Service introduction.
  pub service_introduction: String,
  /// Post-payment items.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_payments: Vec<ScorePostPayment>,
  /// Post-payment discounts.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_discounts: Vec<ScorePostDiscount>,
  /// Risk fund.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub risk_fund: Option<ScoreRiskFund>,
  /// Service time range.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_range: Option<ScoreTimeRange>,
  /// Service location.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub location: Option<ScoreLocation>,
  /// Merchant data packet (URL-encoded, max 256 chars).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
  /// Notification URL.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// User openid (required for some modes).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub openid: Option<String>,
  /// Total amount in cents (used by direct-complete).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub total_amount: Option<i64>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Payment collection detail of a pay-score order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreCollectionDetail {
  /// Collection sequence.
  #[serde(default)]
  pub seq: i64,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Paid channel (`NEWTON` / `MCH`).
  #[serde(default)]
  pub paid_type: String,
  /// Paid time.
  #[serde(default)]
  pub paid_time: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Promotion detail (raw JSON).
  #[serde(default)]
  pub promotion_detail: Vec<serde_json::Value>,
}

/// Payment collection info of a pay-score order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreCollection {
  /// `USER_PAYING` or `USER_PAID`.
  #[serde(default)]
  pub state: String,
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: i64,
  /// Paying amount in cents.
  #[serde(default)]
  pub paying_amount: i64,
  /// Paid amount in cents.
  #[serde(default)]
  pub paid_amount: i64,
  /// Collection details.
  #[serde(default)]
  pub details: Vec<ScoreCollectionDetail>,
}

/// Pay-score service order returned by create / query / modify / complete /
/// pay / sync / direct-complete APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreOrderResponse {
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Service id.
  #[serde(default)]
  pub service_id: String,
  /// Merchant service order number.
  #[serde(default)]
  pub out_order_no: String,
  /// Service introduction.
  #[serde(default)]
  pub service_introduction: String,
  /// `CREATED`, `DOING`, `DONE`, `REVOKED` or `EXPIRED`.
  #[serde(default)]
  pub state: String,
  /// State description.
  #[serde(default)]
  pub state_description: String,
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: i64,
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
  /// Mini-program order package (confirm mode).
  #[serde(default)]
  pub package: String,
  /// Whether collection is needed.
  #[serde(default)]
  pub need_collection: bool,
  /// Collection info.
  #[serde(default)]
  pub collection: Option<ScoreCollection>,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Sub app id (service-provider mode).
  #[serde(default)]
  pub sub_appid: String,
  /// Sub merchant id (service-provider mode).
  #[serde(default)]
  pub sub_mchid: String,
  /// Sub openid (service-provider mode).
  #[serde(default)]
  pub sub_openid: String,
}

/// Request body of `POST /v3/payscore/permissions` (merchant pre-authorization).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScorePermissionRequest {
  /// Service id.
  pub service_id: String,
  /// App id (defaults to the configured app id).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub appid: Option<String>,
  /// Authorization notification URL.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// User openid (required in some scenes).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub openid: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /v3/payscore/permissions`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScorePermissionResponse {
  /// Token used to open the WeChat authorization mini-program (valid 1 hour).
  #[serde(default)]
  pub apply_permissions_token: String,
}

/// Response of the pay-score authorization query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScorePermissionQueryResponse {
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Service id.
  #[serde(default)]
  pub service_id: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Authorization code.
  #[serde(default)]
  pub authorization_code: String,
  /// `UNAVAILABLE`, `AVAILABLE` or `UNBINDUSER`.
  #[serde(default)]
  pub authorization_state: String,
  /// Notification URL.
  #[serde(default)]
  pub notify_url: String,
  /// Last cancellation time.
  #[serde(default)]
  pub cancel_authorization_time: String,
  /// Last authorization success time.
  #[serde(default)]
  pub authorization_success_time: String,
}

/// Request body of `POST /v3/payscore/serviceorder/{out_order_no}/complete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreOrderCompleteRequest {
  /// Service id.
  pub service_id: String,
  /// Service introduction.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub service_introduction: Option<String>,
  /// Service time range.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_range: Option<ScoreTimeRange>,
  /// Total amount in cents.
  pub total_amount: i64,
  /// Post-payment items.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_payments: Vec<ScorePostPayment>,
  /// Post-payment discounts.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_discounts: Vec<ScorePostDiscount>,
  /// Risk fund.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub risk_fund: Option<ScoreRiskFund>,
  /// Service location.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub location: Option<ScoreLocation>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /v3/payscore/serviceorder/{out_order_no}/modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreOrderModifyRequest {
  /// Service id.
  pub service_id: String,
  /// Service introduction.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub service_introduction: Option<String>,
  /// Total amount in cents.
  pub total_amount: i64,
  /// Post-payment items.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_payments: Vec<ScorePostPayment>,
  /// Post-payment discounts.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_discounts: Vec<ScorePostDiscount>,
  /// Risk fund.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub risk_fund: Option<ScoreRiskFund>,
  /// Service time range.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_range: Option<ScoreTimeRange>,
  /// Service location.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub location: Option<ScoreLocation>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /v3/payscore/serviceorder/{out_order_no}/sync`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreOrderSyncRequest {
  /// Service id.
  pub service_id: String,
  /// Service introduction.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub service_introduction: Option<String>,
  /// Total amount in cents.
  pub total_amount: i64,
  /// Post-payment items.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_payments: Vec<ScorePostPayment>,
  /// Post-payment discounts.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_discounts: Vec<ScorePostDiscount>,
  /// Risk fund.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub risk_fund: Option<ScoreRiskFund>,
  /// Service time range.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_range: Option<ScoreTimeRange>,
  /// Service location.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub location: Option<ScoreLocation>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

// ============================================================================
// Consumer complaint (消费者投诉) models
// ============================================================================

/// Order info attached to a complaint.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintOrderInfo {
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Order amount in cents.
  #[serde(default)]
  pub amount: i64,
}

/// Service order info attached to a complaint.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintServiceOrderInfo {
  /// WeChat service order id.
  #[serde(default)]
  pub order_id: String,
  /// Merchant service order number.
  #[serde(default)]
  pub out_order_no: String,
  /// Service order state.
  #[serde(default)]
  pub state: String,
}

/// Complaint media (evidence) entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintMedia {
  /// Media type (image / video).
  #[serde(default)]
  pub media_type: String,
  /// Media URLs.
  #[serde(default)]
  pub media_url: Vec<String>,
}

/// Return address info for shared power bank complaints.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintReturnAddressInfo {
  /// Whether the user returned the item to the same machine.
  #[serde(default)]
  pub is_returned_to_same_machine: bool,
}

/// Share power info for shared power bank complaints.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintSharePowerInfo {
  /// Return time.
  #[serde(default)]
  pub return_time: String,
  /// Return address info.
  #[serde(default)]
  pub return_address_info: Option<ComplaintReturnAddressInfo>,
}

/// Additional info of a complaint.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintAdditionalInfo {
  /// Info type (`SHARE_POWER_TYPE`).
  #[serde(default, rename = "type")]
  pub info_type: String,
  /// Share power info.
  #[serde(default)]
  pub share_power_info: Option<ComplaintSharePowerInfo>,
}

/// One complaint in a complaint list.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintItem {
  /// Complaint id.
  #[serde(default)]
  pub complaint_id: String,
  /// Complaint time (RFC 3339).
  #[serde(default)]
  pub complaint_time: String,
  /// Complaint description.
  #[serde(default)]
  pub complaint_detail: String,
  /// `PENDING`, `PROCESSING` or `PROCESSED`.
  #[serde(default)]
  pub complaint_state: String,
  /// Payer phone (encrypted).
  #[serde(default)]
  pub payer_phone: String,
  /// Related order info.
  #[serde(default)]
  pub complaint_order_info: Vec<ComplaintOrderInfo>,
  /// Related service order info.
  #[serde(default)]
  pub service_order_info: Vec<ComplaintServiceOrderInfo>,
  /// Whether all orders under the complaint are fully refunded.
  #[serde(default)]
  pub complaint_full_refunded: bool,
  /// Whether there is an unanswered user message.
  #[serde(default)]
  pub incoming_user_response: bool,
  /// User complaint count.
  #[serde(default)]
  pub user_complaint_times: i64,
  /// Complaint media list.
  #[serde(default)]
  pub complaint_media_list: Vec<ComplaintMedia>,
  /// Problem description.
  #[serde(default)]
  pub problem_description: String,
  /// Problem type.
  #[serde(default)]
  pub problem_type: String,
  /// Requested refund amount in cents.
  #[serde(default)]
  pub apply_refund_amount: i64,
  /// User tags.
  #[serde(default)]
  pub user_tag_list: Vec<String>,
  /// Additional info.
  #[serde(default)]
  pub additional_info: Option<ComplaintAdditionalInfo>,
  /// Whether the complaint is in platform assistance.
  #[serde(default)]
  pub in_platform_service: bool,
  /// Whether an immediate response is required.
  #[serde(default)]
  pub need_immediate_service: bool,
}

/// Response of `GET /v3/merchant-service/complaints-v2`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintListResponse {
  /// Complaint items.
  #[serde(default)]
  pub data: Vec<ComplaintItem>,
  /// Page size.
  #[serde(default)]
  pub limit: i64,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Total count (returned when `offset == 0`).
  #[serde(default)]
  pub total_count: i64,
}

/// Response of `GET /v3/merchant-service/complaints-v2/{complaint_id}`.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintDetailResponse {
  /// Complaint id.
  #[serde(default)]
  pub complaint_id: String,
  /// Complaint time (RFC 3339).
  #[serde(default)]
  pub complaint_time: String,
  /// Complaint description.
  #[serde(default)]
  pub complaint_detail: String,
  /// Complained merchant id.
  #[serde(default, rename = "complainted_mchid")]
  pub complained_mchid: String,
  /// `PENDING`, `PROCESSING` or `PROCESSED`.
  #[serde(default)]
  pub complaint_state: String,
  /// Payer phone (encrypted).
  #[serde(default)]
  pub payer_phone: String,
  /// Payer openid.
  #[serde(default)]
  pub payer_openid: String,
  /// Related order info.
  #[serde(default)]
  pub complaint_order_info: Vec<ComplaintOrderInfo>,
  /// Complaint media list.
  #[serde(default)]
  pub complaint_media_list: Vec<ComplaintMedia>,
  /// Related service order info.
  #[serde(default)]
  pub service_order_info: Vec<ComplaintServiceOrderInfo>,
  /// Whether all orders under the complaint are fully refunded.
  #[serde(default)]
  pub complaint_full_refunded: bool,
  /// Whether there is an unanswered user message.
  #[serde(default)]
  pub incoming_user_response: bool,
  /// User complaint count.
  #[serde(default)]
  pub user_complaint_times: i64,
  /// Problem description.
  #[serde(default)]
  pub problem_description: String,
  /// Problem type.
  #[serde(default)]
  pub problem_type: String,
  /// Requested refund amount in cents.
  #[serde(default)]
  pub apply_refund_amount: i64,
  /// User tags.
  #[serde(default)]
  pub user_tag_list: Vec<String>,
  /// Additional info.
  #[serde(default)]
  pub additional_info: Option<ComplaintAdditionalInfo>,
  /// Whether the complaint is in platform assistance.
  #[serde(default)]
  pub in_platform_service: bool,
  /// Whether an immediate response is required.
  #[serde(default)]
  pub need_immediate_service: bool,
}

/// One negotiation history record.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintNegotiationHistoryItem {
  /// Complaint media list.
  #[serde(default)]
  pub complaint_media_list: Option<ComplaintMedia>,
  /// Operation log id.
  #[serde(default)]
  pub log_id: String,
  /// Operator.
  #[serde(default)]
  pub operator: String,
  /// Operation time.
  #[serde(default)]
  pub operate_time: String,
  /// Operation type.
  #[serde(default)]
  pub operate_type: String,
  /// Operation details.
  #[serde(default)]
  pub operate_details: String,
  /// Image URLs.
  #[serde(default)]
  pub image_list: Vec<String>,
}

/// Response of `GET /v3/merchant-service/complaints-v2/{complaint_id}/negotiation-historys`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintNegotiationHistoryResponse {
  /// History items.
  #[serde(default)]
  pub data: Vec<ComplaintNegotiationHistoryItem>,
  /// Page size.
  #[serde(default)]
  pub limit: i64,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
}

/// Response of the complaint notification callback URL APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintNotifyUrlResponse {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Callback URL.
  #[serde(default)]
  pub url: String,
}

/// Request body of `POST /v3/merchant-service/complaints-v2/{complaint_id}/response`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintResponseRequest {
  /// Complained merchant id.
  #[serde(rename = "complainted_mchid")]
  pub complained_mchid: String,
  /// Response content (max 500 chars).
  pub response_content: String,
  /// Response images (media ids).
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub response_images: Vec<String>,
  /// Whether the user should be contacted via phone.
  #[serde(default)]
  pub customer_pending: bool,
  /// Response type (`MINI_PROGRAM` / ...).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub response_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /v3/merchant-service/complaints-v2/{complaint_id}/complete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintCompleteRequest {
  /// Complained merchant id.
  #[serde(rename = "complainted_mchid")]
  pub complained_mchid: String,
  /// Complete type (`REFUND` / `NOT_REFUND` / ...).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub complete_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /v3/merchant-service/complaints-v2/{complaint_id}/update-refund-progress`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintUpdateRefundProgressRequest {
  /// Action: `APPROVE` or `REJECT`.
  pub action: String,
  /// Reject reason (required when `action == REJECT`).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub reject_reason: Option<String>,
  /// Refund amount in cents (required when `action == APPROVE`).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub refund_amount: Option<i64>,
  /// Refund description.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub launch_refund_reason: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /v3/merchant-service/complaints-v2/{complaint_id}/response-immediate-service`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintImmediateServiceRequest {
  /// Complained merchant id.
  #[serde(rename = "complainted_mchid")]
  pub complained_mchid: String,
  /// Message blocks (raw JSON; TEXT / IMAGE / LINK / FAQ_LIST / BUTTON ...).
  pub message: serde_json::Value,
  /// Message sender identity (`MCH` / `SERVICE_PROVIDER`).
  pub message_sender_identity: String,
  /// Idempotent id.
  pub idempotent_id: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /v3/merchant-service/complaints-v2/{complaint_id}/response-immediate-service`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintImmediateServiceResponse {
  /// Operation log id.
  #[serde(default)]
  pub log_id: String,
}

/// Response of `POST /v3/merchant-service/images/upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintMediaUploadResponse {
  /// Media id.
  #[serde(default)]
  pub media_id: String,
}

// ============================================================================
// Marketing (营销) models: 商家券 (busi-favor), 代金券 (favor), 点金计划 (gold plan)
// ============================================================================

/// Stock usage rule of a favor coupon batch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorStockUseRule {
  /// Maximum number of coupons to issue.
  #[serde(default)]
  pub max_coupons: i64,
  /// Total budget in cents.
  #[serde(default)]
  pub max_amount: i64,
  /// Daily budget in cents.
  #[serde(default)]
  pub max_amount_by_day: i64,
  /// Fixed normal coupon rule.
  #[serde(default)]
  pub fixed_normal_coupon: Option<FavorFixedNormalCoupon>,
  /// Maximum coupons per user.
  #[serde(default)]
  pub max_coupons_per_user: i64,
  /// Coupon type.
  #[serde(default)]
  pub coupon_type: String,
  /// Goods tags.
  #[serde(default)]
  pub goods_tag: Vec<String>,
  /// Supported trade types.
  #[serde(default)]
  pub trade_type: Vec<String>,
  /// Whether combinable with other discounts.
  #[serde(default)]
  pub combine_use: bool,
}

/// Fixed normal coupon amount and threshold.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorFixedNormalCoupon {
  /// Coupon amount in cents.
  #[serde(default)]
  pub coupon_amount: i64,
  /// Minimum transaction amount in cents.
  #[serde(default)]
  pub transaction_minimum: i64,
}

/// Cut-to-price rule for single-item discounts.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorCutToMessage {
  /// Maximum single-item price in cents.
  #[serde(default)]
  pub single_price_max: i64,
  /// Discounted single-item price in cents.
  #[serde(default)]
  pub cut_to_price: i64,
}

/// Region where a consumption-gold coupon can be used.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorAvailableRegion {
  /// Precision: `PROVINCE`, `CITY`, `DISTRICT` or `COUNTRY`.
  #[serde(default, rename = "type")]
  pub region_type: String,
  /// Province.
  #[serde(default)]
  pub province: String,
  /// City.
  #[serde(default)]
  pub city: String,
  /// District.
  #[serde(default)]
  pub district: String,
  /// Country.
  #[serde(default)]
  pub country: String,
}

/// Favor coupon batch (代金券批次).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorBatch {
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Merchant that created the batch.
  #[serde(default)]
  pub stock_creator_mchid: String,
  /// Batch name.
  #[serde(default)]
  pub stock_name: String,
  /// Batch status.
  #[serde(default)]
  pub status: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Usage description.
  #[serde(default)]
  pub description: String,
  /// Usage rule.
  #[serde(default)]
  pub stock_use_rule: Option<FavorStockUseRule>,
  /// Available start time.
  #[serde(default)]
  pub available_begin_time: String,
  /// Available end time.
  #[serde(default)]
  pub available_end_time: String,
  /// Issued coupon count.
  #[serde(default)]
  pub distributed_coupons: i64,
  /// Whether no funds are involved.
  #[serde(default)]
  pub no_cash: bool,
  /// Activation time.
  #[serde(default)]
  pub start_time: String,
  /// Stop time.
  #[serde(default)]
  pub stop_time: String,
  /// Cut-to-message rule.
  #[serde(default)]
  pub cut_to_message: Option<FavorCutToMessage>,
  /// Whether single-item discount.
  #[serde(default)]
  pub singleitem: bool,
  /// Stock type.
  #[serde(default)]
  pub stock_type: String,
  /// Business type (`MULTIUSE`).
  #[serde(default)]
  pub business_type: String,
  /// Available regions (consumption-gold coupons).
  #[serde(default)]
  pub available_region_list: Vec<FavorAvailableRegion>,
  /// Available industries (consumption-gold coupons).
  #[serde(default)]
  pub available_industry_list: Vec<String>,
}

/// Response of `POST /v3/marketing/favor/coupon-stocks` and
/// `POST /v3/marketing/busifavor/stocks`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorBatchCreateResponse {
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
}

/// Response of `POST /v3/marketing/favor/users/{openid}/coupons`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorBatchGrantResponse {
  /// Coupon id.
  #[serde(default)]
  pub coupon_id: String,
}

/// Response of `POST /v3/marketing/favor/stocks/{stock_id}/start`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorBatchStartResponse {
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Effective time.
  #[serde(default)]
  pub start_time: String,
}

/// Response of `GET /v3/marketing/favor/stocks`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorBatchListResponse {
  /// Batches.
  #[serde(default)]
  pub data: Vec<FavorBatch>,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Page size.
  #[serde(default)]
  pub limit: i64,
}

/// Normal coupon amount and threshold info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorNormalCouponInfo {
  /// Coupon amount in cents.
  #[serde(default)]
  pub coupon_amount: i64,
  /// Minimum transaction amount in cents.
  #[serde(default)]
  pub transaction_minimum: i64,
}

/// Consumption info of a used coupon.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorConsumeInfo {
  /// Consumption time.
  #[serde(default)]
  pub consume_time: String,
  /// Consuming merchant id.
  #[serde(default)]
  pub consume_mchid: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Goods detail (raw JSON).
  #[serde(default)]
  pub goods_detail: Vec<serde_json::Value>,
}

/// Favor coupon detail (`GET /v3/marketing/favor/users/{openid}/coupons/{coupon_id}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorDetail {
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Merchant that created the batch.
  #[serde(default)]
  pub stock_creator_mchid: String,
  /// Coupon id.
  #[serde(default)]
  pub coupon_id: String,
  /// Cut-to-message rule.
  #[serde(default)]
  pub cut_to_message: Option<FavorCutToMessage>,
  /// Coupon name.
  #[serde(default)]
  pub coupon_name: String,
  /// Status (`SENDED`, `USED`, `EXPIRED`, `RECOVER`, `REVOKED`).
  #[serde(default)]
  pub status: String,
  /// Usage description.
  #[serde(default)]
  pub description: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Coupon type.
  #[serde(default)]
  pub coupon_type: String,
  /// Whether no funds are involved.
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
  pub normal_coupon_information: Option<FavorNormalCouponInfo>,
  /// Available balance in cents (consumption-gold coupons).
  #[serde(default)]
  pub available_balance: i64,
  /// Business type (`MULTIUSE`).
  #[serde(default)]
  pub business_type: String,
}

/// One user coupon returned by the favor user coupon APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorUserCoupon {
  /// Merchant that created the batch.
  #[serde(default)]
  pub stock_creator_mchid: String,
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Coupon id.
  #[serde(default)]
  pub coupon_id: String,
  /// Coupon name.
  #[serde(default)]
  pub coupon_name: String,
  /// Coupon type.
  #[serde(default)]
  pub coupon_type: String,
  /// Cut-to-message rule.
  #[serde(default)]
  pub cut_to_message: Option<FavorCutToMessage>,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Usage description.
  #[serde(default)]
  pub description: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Whether no funds are involved.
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
  pub normal_coupon_information: Option<FavorNormalCouponInfo>,
  /// Consumption info.
  #[serde(default)]
  pub consume_information: Option<FavorConsumeInfo>,
  /// Available balance in cents.
  #[serde(default)]
  pub available_balance: i64,
  /// Business type.
  #[serde(default)]
  pub business_type: String,
}

/// Response of the favor user coupon list APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorUserCouponsResponse {
  /// Coupons.
  #[serde(default)]
  pub data: Vec<FavorUserCoupon>,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Page size.
  #[serde(default)]
  pub limit: i64,
}

/// Response of the favor available merchant / item list APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorListResponse {
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Merchant ids or item ids.
  #[serde(default)]
  pub data: Vec<String>,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Page size.
  #[serde(default)]
  pub limit: i64,
}

/// Response of the favor flow download APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorFlowDownloadResponse {
  /// Download URL valid for 30 seconds.
  #[serde(default)]
  pub url: String,
  /// File hash value.
  #[serde(default)]
  pub hash_value: String,
  /// Hash type (`sha1`).
  #[serde(default)]
  pub hash_type: String,
}

/// Response of `POST /v3/marketing/favor/callbacks`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorCallbackUrlSetResponse {
  /// Update time.
  #[serde(default)]
  pub update_time: String,
  /// Notification URL.
  #[serde(default)]
  pub notify_url: String,
}

/// Response of `GET /v3/marketing/favor/callbacks`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorCallbackUrlResponse {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Notification URL.
  #[serde(default)]
  pub notify_url: String,
}

/// Response of the favor pause / restart APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavorBatchTimeResponse {
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Pause time (`pause_time`) or restart time (`restart_time`).
  #[serde(default, alias = "pause_time", alias = "restart_time")]
  pub time: String,
}

// ------------------------------------------------------------------
// Busi-favor (商家券)
// ------------------------------------------------------------------

/// Fixed normal coupon rule of a busi-favor batch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorFixedCouponRule {
  /// Discount amount in cents.
  #[serde(default)]
  pub discount_amount: i64,
  /// Transaction minimum in cents.
  #[serde(default)]
  pub transaction_minimum: i64,
}

/// Discount coupon rule of a busi-favor batch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorDiscountRule {
  /// Discount percent (e.g. 86 for 86%).
  #[serde(default)]
  pub discount_percent: i64,
  /// Transaction minimum in cents.
  #[serde(default)]
  pub transaction_minimum: i64,
}

/// Exchange coupon rule of a busi-favor batch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorExchangeRule {
  /// Exchange price in cents.
  #[serde(default)]
  pub exchange_price: i64,
  /// Transaction minimum in cents.
  #[serde(default)]
  pub transaction_minimum: i64,
}

/// Available time window.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorAvailableTime {
  /// Begin time (seconds from midnight or timestamp).
  #[serde(default)]
  pub begin_time: i64,
  /// End time.
  #[serde(default)]
  pub end_time: i64,
}

/// Available week configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorAvailableWeek {
  /// Week days (0 = Sunday).
  #[serde(default)]
  pub week_day: Vec<i64>,
  /// Available day time windows.
  #[serde(default)]
  pub available_day_time: Vec<BusiFavorAvailableTime>,
}

/// Coupon available time rule.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorCouponAvailableTime {
  /// Available begin time.
  #[serde(default)]
  pub available_begin_time: String,
  /// Available end time.
  #[serde(default)]
  pub available_end_time: String,
  /// Valid for N days after receipt.
  #[serde(default)]
  pub available_day_after_receive: i64,
  /// Available week.
  #[serde(default)]
  pub available_week: Option<BusiFavorAvailableWeek>,
  /// Irregular available time windows.
  #[serde(default)]
  pub irregulary_avaliable_time: Vec<BusiFavorAvailableTime>,
  /// Valid N days after receipt.
  #[serde(default)]
  pub wait_days_after_receive: i64,
}

/// Coupon use rule of a busi-favor batch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorCouponUseRule {
  /// Available time rule.
  #[serde(default)]
  pub coupon_available_time: Option<BusiFavorCouponAvailableTime>,
  /// Fixed normal coupon rule.
  #[serde(default)]
  pub fixed_normal_coupon: Option<BusiFavorFixedCouponRule>,
  /// Discount coupon rule.
  #[serde(default)]
  pub discount_coupon: Option<BusiFavorDiscountRule>,
  /// Exchange coupon rule.
  #[serde(default)]
  pub exchange_coupon: Option<BusiFavorExchangeRule>,
  /// Use method (`OFF_LINE` / `MINI_PROGRAMS` / `PAYMENT_CODE`).
  #[serde(default)]
  pub use_method: String,
  /// Mini-program appid.
  #[serde(default)]
  pub mini_programs_appid: String,
  /// Mini-program path.
  #[serde(default)]
  pub mini_programs_path: String,
}

/// Stock send rule of a busi-favor batch.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorStockSendRule {
  /// Total budget in cents.
  #[serde(default)]
  pub max_amount: i64,
  /// Maximum coupons to issue.
  #[serde(default)]
  pub max_coupons: i64,
  /// Maximum coupons per user.
  #[serde(default)]
  pub max_coupons_per_user: i64,
  /// Daily budget in cents.
  #[serde(default)]
  pub max_amount_by_day: i64,
  /// Daily maximum coupons.
  #[serde(default)]
  pub max_coupons_by_day: i64,
  /// Natural-person limit.
  #[serde(default)]
  pub natural_person_limit: bool,
  /// Prevent API abuse.
  #[serde(default)]
  pub prevent_api_abuse: bool,
  /// Transferable.
  #[serde(default)]
  pub transferable: bool,
  /// Shareable.
  #[serde(default)]
  pub shareable: bool,
}

/// Mini-program entrance info of a busi-favor batch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorMiniProgramInfo {
  /// Mini-program appid.
  #[serde(default)]
  pub mini_programs_appid: String,
  /// Mini-program path.
  #[serde(default)]
  pub mini_programs_path: String,
  /// Entrance words.
  #[serde(default)]
  pub entrance_words: String,
  /// Guiding words.
  #[serde(default)]
  pub guiding_words: String,
}

/// Custom entrance of a busi-favor batch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorCustomEntrance {
  /// Mini-program entrance info.
  #[serde(default)]
  pub mini_programs_info: Option<BusiFavorMiniProgramInfo>,
  /// Appid.
  #[serde(default)]
  pub appid: String,
  /// Hall id.
  #[serde(default)]
  pub hall_id: String,
  /// Store id.
  #[serde(default)]
  pub store_id: String,
  /// Code display mode.
  #[serde(default)]
  pub code_display_mode: String,
}

/// Display pattern info of a busi-favor batch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorDisplayPattern {
  /// Usage description.
  #[serde(default)]
  pub description: String,
  /// Merchant logo URL.
  #[serde(default)]
  pub merchant_logo_url: String,
  /// Merchant name.
  #[serde(default)]
  pub merchant_name: String,
  /// Background color.
  #[serde(default)]
  pub background_color: String,
  /// Coupon image URL.
  #[serde(default)]
  pub coupon_image_url: String,
}

/// Coupon code count of a busi-favor batch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorCouponCodeCount {
  /// Total uploaded codes.
  #[serde(default)]
  pub total_count: i64,
  /// Available codes.
  #[serde(default)]
  pub available_count: i64,
}

/// Notify config of a busi-favor batch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorNotifyConfig {
  /// Notify appid.
  #[serde(default)]
  pub notify_appid: String,
}

/// Send count info of a busi-favor batch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorSendCountInfo {
  /// Total sent coupons.
  #[serde(default)]
  pub total_send_num: i64,
  /// Total sent amount in cents.
  #[serde(default)]
  pub total_send_amount: i64,
  /// Today's sent coupons.
  #[serde(default)]
  pub today_send_num: i64,
  /// Today's sent amount in cents.
  #[serde(default)]
  pub today_send_amount: i64,
}

/// Busi-favor batch detail (`GET /v3/marketing/busifavor/stocks/{stock_id}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorBatchDetail {
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Batch name.
  #[serde(default)]
  pub stock_name: String,
  /// Belonging merchant id.
  #[serde(default)]
  pub belong_merchant: String,
  /// Comment.
  #[serde(default)]
  pub comment: String,
  /// Applicable goods name.
  #[serde(default)]
  pub goods_name: String,
  /// Stock type.
  #[serde(default)]
  pub stock_type: String,
  /// Stock state.
  #[serde(default)]
  pub stock_state: String,
  /// Coupon use rule.
  #[serde(default)]
  pub coupon_use_rule: Option<BusiFavorCouponUseRule>,
  /// Stock send rule.
  #[serde(default)]
  pub stock_send_rule: Option<BusiFavorStockSendRule>,
  /// Custom entrance.
  #[serde(default)]
  pub custom_entrance: Option<BusiFavorCustomEntrance>,
  /// Display pattern info.
  #[serde(default)]
  pub display_pattern_info: Option<BusiFavorDisplayPattern>,
  /// Coupon code mode.
  #[serde(default)]
  pub coupon_code_mode: String,
  /// Coupon code count.
  #[serde(default)]
  pub coupon_code_count: Option<BusiFavorCouponCodeCount>,
  /// Notify config.
  #[serde(default)]
  pub notify_config: Option<BusiFavorNotifyConfig>,
  /// Send count info.
  #[serde(default)]
  pub send_count_information: Option<BusiFavorSendCountInfo>,
}

/// Response of `POST /v3/marketing/busifavor/coupons/use`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorUseResponse {
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// WeChat use time.
  #[serde(default)]
  pub wechatpay_use_time: String,
}

/// One user busi-favor coupon.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorUserCoupon {
  /// Belonging merchant id.
  #[serde(default)]
  pub belong_merchant: String,
  /// Batch name.
  #[serde(default)]
  pub stock_name: String,
  /// Comment.
  #[serde(default)]
  pub comment: String,
  /// Applicable goods name.
  #[serde(default)]
  pub goods_name: String,
  /// Stock type.
  #[serde(default)]
  pub stock_type: String,
  /// Transferable.
  #[serde(default)]
  pub transferable: bool,
  /// Shareable.
  #[serde(default)]
  pub shareable: bool,
  /// Coupon state.
  #[serde(default)]
  pub coupon_state: String,
  /// Display pattern info.
  #[serde(default)]
  pub display_pattern_info: Option<BusiFavorDisplayPattern>,
  /// Coupon use rule.
  #[serde(default)]
  pub coupon_use_rule: Option<BusiFavorCouponUseRule>,
  /// Custom entrance.
  #[serde(default)]
  pub custom_entrance: Option<BusiFavorCustomEntrance>,
  /// Coupon code.
  #[serde(default)]
  pub coupon_code: String,
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Available start time.
  #[serde(default)]
  pub available_start_time: String,
  /// Expire time.
  #[serde(default)]
  pub expire_time: String,
  /// Receive time.
  #[serde(default)]
  pub receive_time: String,
  /// Send request number.
  #[serde(default)]
  pub send_request_no: String,
  /// Use request number.
  #[serde(default)]
  pub use_request_no: String,
  /// Use time.
  #[serde(default)]
  pub use_time: String,
}

/// Response of `GET /v3/marketing/busifavor/users/{openid}/coupons`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorUserCouponsResponse {
  /// Coupons.
  #[serde(default)]
  pub data: Vec<BusiFavorUserCoupon>,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Page size.
  #[serde(default)]
  pub limit: i64,
}

/// One failed coupon code in a code upload response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorFailCode {
  /// Coupon code.
  #[serde(default)]
  pub coupon_code: String,
  /// Error code.
  #[serde(default)]
  pub code: String,
  /// Error message.
  #[serde(default)]
  pub message: String,
}

/// Response of `POST /v3/marketing/busifavor/stocks/{stock_id}/couponcodes`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorCodeUploadResponse {
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Deduplicated uploaded code count.
  #[serde(default)]
  pub total_count: i64,
  /// Successfully uploaded count.
  #[serde(default)]
  pub success_count: i64,
  /// Successfully uploaded codes.
  #[serde(default)]
  pub success_codes: Vec<String>,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
  /// Failed count.
  #[serde(default)]
  pub fail_count: i64,
  /// Failed codes.
  #[serde(default)]
  pub fail_codes: Vec<BusiFavorFailCode>,
  /// Already existing codes.
  #[serde(default)]
  pub exist_codes: Vec<String>,
  /// Duplicate codes.
  #[serde(default)]
  pub duplicate_codes: Vec<String>,
}

/// Response of `POST /v3/marketing/busifavor/callbacks`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorCallbackUrlSetResponse {
  /// Update time.
  #[serde(default)]
  pub update_time: String,
  /// Notify URL.
  #[serde(default)]
  pub notify_url: String,
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
}

/// Response of `GET /v3/marketing/busifavor/callbacks`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorCallbackUrlResponse {
  /// Notify URL.
  #[serde(default)]
  pub notify_url: String,
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
}

/// Response of the busi-favor associate / disassociate APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorAssociateResponse {
  /// Associate time (`wechatpay_associate_time`) or disassociate time
  /// (`wechatpay_disassociate_time`).
  #[serde(
    default,
    alias = "wechatpay_associate_time",
    alias = "wechatpay_disassociate_time"
  )]
  pub time: String,
}

/// Response of `PATCH /v3/marketing/busifavor/stocks/{stock_id}/budget`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorBatchUpdateResponse {
  /// Current maximum coupons.
  #[serde(default)]
  pub max_coupons: i64,
  /// Current daily maximum coupons.
  #[serde(default)]
  pub max_coupons_by_day: i64,
}

/// Response of `POST /v3/marketing/busifavor/coupons/{card_id}/send`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorSendResponse {
  /// Card code.
  #[serde(default)]
  pub card_code: String,
}

/// Response of the busi-favor return / deactivate APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorTimeResponse {
  /// Return time (`wechatpay_return_time`) or deactivate time
  /// (`wechatpay_deactivate_time`).
  #[serde(default, alias = "wechatpay_return_time", alias = "wechatpay_deactivate_time")]
  pub time: String,
}

/// Response of the busi-favor subsidy pay APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusiFavorSubsidyPayResponse {
  /// Subsidy receipt id.
  #[serde(default)]
  pub subsidy_receipt_id: String,
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Coupon code.
  #[serde(default)]
  pub coupon_code: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Payer merchant.
  #[serde(default)]
  pub payer_merchant: String,
  /// Payee merchant.
  #[serde(default)]
  pub payee_merchant: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Description.
  #[serde(default)]
  pub description: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Fail reason.
  #[serde(default)]
  pub fail_reason: String,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
  /// Out subsidy no.
  #[serde(default)]
  pub out_subsidy_no: String,
  /// Create time.
  #[serde(default)]
  pub create_time: String,
}

/// Response of `POST /v3/goldplan/merchants/changegoldplanstatus` and
/// `/changecustompagestatus`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GoldPlanManageResponse {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
}

// ============================================================================
// Fapiao (电子发票) models
// ============================================================================

/// Response of `POST /v3/new-tax-control-fapiao/card-template`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceCardTemplateResponse {
  /// Card appid.
  #[serde(default)]
  pub card_appid: String,
  /// Card template id.
  #[serde(default)]
  pub card_id: String,
}

/// Response of the merchant development config APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceMerchantDevConfig {
  /// Callback URL.
  #[serde(default)]
  pub callback_url: String,
  /// Whether to show the fapiao cell.
  #[serde(default)]
  pub show_fapiao_cell: bool,
}

/// Seller information of a fapiao.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceSellerInfo {
  /// Seller name.
  #[serde(default)]
  pub name: String,
  /// Taxpayer id.
  #[serde(default)]
  pub taxpayer_id: String,
  /// Address.
  #[serde(default)]
  pub address: String,
  /// Telephone.
  #[serde(default)]
  pub telephone: String,
  /// Bank name.
  #[serde(default)]
  pub bank_name: String,
  /// Bank account.
  #[serde(default)]
  pub bank_account: String,
}

/// Buyer information of a fapiao.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceBuyerInfo {
  /// Buyer type (`INDIVIDUAL` / `ENTERPRISE` / `ORGANIZATION`).
  #[serde(default, rename = "type")]
  pub buyer_type: String,
  /// Buyer name.
  #[serde(default)]
  pub name: String,
  /// Taxpayer id.
  #[serde(default)]
  pub taxpayer_id: String,
  /// Address.
  #[serde(default)]
  pub address: String,
  /// Telephone.
  #[serde(default)]
  pub telephone: String,
  /// Bank name.
  #[serde(default)]
  pub bank_name: String,
  /// Bank account.
  #[serde(default)]
  pub bank_account: String,
  /// Phone number.
  #[serde(default)]
  pub phone: String,
  /// Email.
  #[serde(default)]
  pub email: String,
}

/// Extra information of a fapiao (payee / reviewer / drawer).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceExtraInfo {
  /// Payee.
  #[serde(default)]
  pub payee: String,
  /// Reviewer.
  #[serde(default)]
  pub reviewer: String,
  /// Drawer.
  #[serde(default)]
  pub drawer: String,
}

/// One fapiao item.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceItemInfo {
  /// Tax code.
  #[serde(default)]
  pub tax_code: String,
  /// Goods name.
  #[serde(default)]
  pub goods_name: String,
  /// Specification.
  #[serde(default)]
  pub specification: String,
  /// Unit.
  #[serde(default)]
  pub unit: String,
  /// Quantity.
  #[serde(default)]
  pub quantity: i64,
  /// Unit price in cents.
  #[serde(default)]
  pub unit_price: i64,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Tax amount in cents.
  #[serde(default)]
  pub tax_amount: i64,
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: i64,
  /// Tax rate.
  #[serde(default)]
  pub tax_rate: i64,
  /// Tax preference mark.
  #[serde(default)]
  pub tax_prefer_mark: String,
  /// Whether discounted.
  #[serde(default)]
  pub discount: bool,
}

/// Blue or red fapiao numbers.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceFapiaoNumbers {
  /// Fapiao code.
  #[serde(default)]
  pub fapiao_code: String,
  /// Fapiao number.
  #[serde(default)]
  pub fapiao_number: String,
  /// Check code.
  #[serde(default)]
  pub check_code: String,
  /// Password.
  #[serde(default)]
  pub password: String,
  /// Fapiao time.
  #[serde(default)]
  pub fapiao_time: String,
}

/// Card information of a fapiao.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceCardInfo {
  /// Card appid.
  #[serde(default)]
  pub card_appid: String,
  /// Card openid.
  #[serde(default)]
  pub card_openid: String,
  /// Card id.
  #[serde(default)]
  pub card_id: String,
  /// Card code.
  #[serde(default)]
  pub card_code: String,
  /// Card status.
  #[serde(default)]
  pub card_status: String,
}

/// One fapiao returned by the fapiao query API.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceInfo {
  /// Fapiao id.
  #[serde(default)]
  pub fapiao_id: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Blue fapiao.
  #[serde(default)]
  pub blue_fapiao: Option<InvoiceFapiaoNumbers>,
  /// Red fapiao.
  #[serde(default)]
  pub red_fapiao: Option<InvoiceFapiaoNumbers>,
  /// Card information.
  #[serde(default)]
  pub card_information: Option<InvoiceCardInfo>,
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: i64,
  /// Tax amount in cents.
  #[serde(default)]
  pub tax_amount: i64,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Seller information.
  #[serde(default)]
  pub seller_information: Option<InvoiceSellerInfo>,
  /// Buyer information.
  #[serde(default)]
  pub buyer_information: Option<InvoiceBuyerInfo>,
  /// Extra information.
  #[serde(default)]
  pub extra_information: Option<InvoiceExtraInfo>,
  /// Items.
  #[serde(default)]
  pub items: Vec<InvoiceItemInfo>,
  /// Remark.
  #[serde(default)]
  pub remark: String,
}

/// Response of `GET /v3/new-tax-control-fapiao/fapiao-applications/{fapiao_apply_id}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceQueryResponse {
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Fapiao information.
  #[serde(default)]
  pub fapiao_information: Vec<InvoiceInfo>,
}

/// Response of `GET /v3/new-tax-control-fapiao/user-title/title-url`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceUserTitleUrlResponse {
  /// Mini-program appid.
  #[serde(default)]
  pub miniprogram_appid: String,
  /// Mini-program path.
  #[serde(default)]
  pub miniprogram_path: String,
  /// Mini-program username.
  #[serde(default)]
  pub miniprogram_user_name: String,
}

/// Response of `GET /v3/new-tax-control-fapiao/user-title`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceUserTitleResponse {
  /// Buyer type.
  #[serde(default, rename = "type")]
  pub buyer_type: String,
  /// Buyer name.
  #[serde(default)]
  pub name: String,
  /// Taxpayer id.
  #[serde(default)]
  pub taxpayer_id: String,
  /// Address.
  #[serde(default)]
  pub address: String,
  /// Telephone.
  #[serde(default)]
  pub telephone: String,
  /// Bank name.
  #[serde(default)]
  pub bank_name: String,
  /// Bank account.
  #[serde(default)]
  pub bank_account: String,
  /// Phone number.
  #[serde(default)]
  pub phone: String,
  /// Email.
  #[serde(default)]
  pub email: String,
}

/// Response of `GET /v3/new-tax-control-fapiao/merchant/base-information`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceMerchantBaseInfo {
  /// Seller information.
  #[serde(default)]
  pub seller_information: Option<InvoiceSellerInfo>,
  /// Extra information.
  #[serde(default)]
  pub extra_information: Option<InvoiceExtraInfo>,
}

/// One tax code entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceTaxCode {
  /// Goods name.
  #[serde(default)]
  pub goods_name: String,
  /// Goods id.
  #[serde(default)]
  pub goods_id: i64,
  /// Goods category.
  #[serde(default)]
  pub goods_category: String,
  /// Tax code.
  #[serde(default)]
  pub tax_code: String,
  /// Tax rate.
  #[serde(default)]
  pub tax_rate: i64,
  /// Tax preference mark.
  #[serde(default)]
  pub tax_prefer_mark: String,
}

/// Response of `GET /v3/new-tax-control-fapiao/merchant/tax-codes`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceMerchantTaxCodesResponse {
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Limit.
  #[serde(default)]
  pub limit: i64,
  /// Pagination links.
  #[serde(default)]
  pub links: Option<serde_json::Value>,
  /// Tax codes.
  #[serde(default)]
  pub data: Vec<InvoiceTaxCode>,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
}

/// One fapiao file download info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceFileDownloadInfo {
  /// Fapiao id.
  #[serde(default)]
  pub fapiao_id: String,
  /// Download URL.
  #[serde(default)]
  pub download_url: String,
  /// Status.
  #[serde(default)]
  pub status: String,
}

/// Response of `GET /v3/new-tax-control-fapiao/fapiao-applications/{fapiao_apply_id}/fapiao-files`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceFileUrlResponse {
  /// Download info list.
  #[serde(default)]
  pub fapiao_download_info_list: Vec<InvoiceFileDownloadInfo>,
}

/// Response of `POST /v3/new-tax-control-fapiao/fapiao-applications/upload-fapiao-file`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceUploadFileResponse {
  /// Fapiao media id.
  #[serde(default)]
  pub fapiao_media_id: String,
}

// ============================================================================
// Pay-gift activity (支付有礼) models
// ============================================================================

/// Response of `POST /v3/marketing/paygiftactivity/unique-threshold-activity`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityCreateResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
}

/// Available time window of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityAvailableTime {
  /// Begin time.
  #[serde(default)]
  pub begin_time: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
}

/// Available day-time window of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityAvailableDayTime {
  /// Begin day time.
  #[serde(default)]
  pub begin_day_time: String,
  /// End day time.
  #[serde(default)]
  pub end_day_time: String,
}

/// Available periods of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityAvailablePeriods {
  /// Available time windows.
  #[serde(default)]
  pub available_time: Vec<PayGiftActivityAvailableTime>,
  /// Available day-time windows.
  #[serde(default)]
  pub available_day_time: Vec<PayGiftActivityAvailableDayTime>,
}

/// Base info of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityBaseInfo {
  /// Activity name.
  #[serde(default)]
  pub activity_name: String,
  /// Activity second title.
  #[serde(default)]
  pub activity_second_title: String,
  /// Merchant logo URL.
  #[serde(default)]
  pub merchant_logo_url: String,
  /// Background color.
  #[serde(default)]
  pub background_color: String,
  /// Begin time.
  #[serde(default)]
  pub begin_time: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
  /// Available periods.
  #[serde(default)]
  pub available_periods: Option<PayGiftActivityAvailablePeriods>,
  /// Merchant request number.
  #[serde(default)]
  pub out_request_no: String,
  /// Delivery purpose.
  #[serde(default)]
  pub delivery_purpose: String,
  /// Mini-program appid.
  #[serde(default)]
  pub mini_programs_appid: String,
  /// Mini-program path.
  #[serde(default)]
  pub mini_programs_path: String,
}

/// Award entry of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityAward {
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
  /// Original image URL.
  #[serde(default)]
  pub original_image_url: String,
  /// Thumbnail URL.
  #[serde(default)]
  pub thumbnail_url: String,
}

/// Full-send rule of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityFullSendRule {
  /// Minimum transaction amount in cents.
  #[serde(default)]
  pub transaction_amount_minimum: i64,
  /// Send content.
  #[serde(default)]
  pub send_content: String,
  /// Award type.
  #[serde(default)]
  pub award_type: String,
  /// Award list.
  #[serde(default)]
  pub award_list: Vec<PayGiftActivityAward>,
  /// Merchant option (`ALL` / `SPECIFIC`).
  #[serde(default)]
  pub merchant_option: String,
  /// Merchant id list.
  #[serde(default)]
  pub merchant_id_list: Vec<String>,
}

/// Award send rule of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityAwardSendRule {
  /// Full-send rule.
  #[serde(default)]
  pub full_send_rule: Option<PayGiftActivityFullSendRule>,
}

/// Payment mode of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityPaymentMode {
  /// Payment scene list.
  #[serde(default)]
  pub payment_scene_list: Vec<String>,
}

/// Payment method info of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityPaymentMethodInfo {
  /// Payment method.
  #[serde(default)]
  pub payment_method: String,
  /// Bank abbreviation.
  #[serde(default)]
  pub bank_abbreviation: String,
}

/// Advanced setting of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityAdvancedSetting {
  /// Delivery user category.
  #[serde(default)]
  pub delivery_user_category: String,
  /// Merchant member appid.
  #[serde(default)]
  pub merchant_member_appid: String,
  /// Payment mode.
  #[serde(default)]
  pub payment_mode: Option<PayGiftActivityPaymentMode>,
  /// Payment method info.
  #[serde(default)]
  pub payment_method_information: Option<PayGiftActivityPaymentMethodInfo>,
  /// Goods tags.
  #[serde(default)]
  pub goods_tags: Vec<String>,
}

/// One activity in a pay-gift activity list.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityItem {
  /// Activity id.
  #[serde(default)]
  pub activity_id: String,
  /// Activity type.
  #[serde(default)]
  pub activity_type: String,
  /// Base info.
  #[serde(default)]
  pub activity_base_info: Option<PayGiftActivityBaseInfo>,
  /// Award send rule.
  #[serde(default)]
  pub award_send_rule: Option<PayGiftActivityAwardSendRule>,
  /// Advanced setting.
  #[serde(default)]
  pub advanced_setting: Option<PayGiftActivityAdvancedSetting>,
  /// Activity status.
  #[serde(default)]
  pub activity_status: String,
  /// Creator merchant id.
  #[serde(default)]
  pub creator_merchant_id: String,
  /// Belonging merchant id.
  #[serde(default)]
  pub belong_merchant_id: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
}

/// Response of `GET /v3/marketing/paygiftactivity/activities`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityListResponse {
  /// Activities.
  #[serde(default)]
  pub data: Vec<PayGiftActivityItem>,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Limit.
  #[serde(default)]
  pub limit: i64,
}

/// Response of `GET /v3/marketing/paygiftactivity/activities/{activity_id}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityDetailResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: String,
  /// Activity type.
  #[serde(default)]
  pub activity_type: String,
  /// Base info.
  #[serde(default)]
  pub activity_base_info: Option<PayGiftActivityBaseInfo>,
  /// Award send rule.
  #[serde(default)]
  pub award_send_rule: Option<PayGiftActivityAwardSendRule>,
  /// Advanced setting.
  #[serde(default)]
  pub advanced_setting: Option<PayGiftActivityAdvancedSetting>,
  /// Activity status.
  #[serde(default)]
  pub activity_status: String,
  /// Creator merchant id.
  #[serde(default)]
  pub creator_merchant_id: String,
  /// Belonging merchant id.
  #[serde(default)]
  pub belong_merchant_id: String,
  /// Pause time.
  #[serde(default)]
  pub pause_time: String,
  /// Recovery time.
  #[serde(default)]
  pub recovery_time: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
}

/// One goods item of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityGoodsItem {
  /// Goods id.
  #[serde(default)]
  pub goods_id: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
}

/// Response of `GET /v3/marketing/paygiftactivity/activities/{activity_id}/goods`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityGoodsResponse {
  /// Goods items.
  #[serde(default)]
  pub data: Vec<PayGiftActivityGoodsItem>,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Limit.
  #[serde(default)]
  pub limit: i64,
  /// Activity id.
  #[serde(default)]
  pub activity_id: String,
}

/// Response of `POST /v3/marketing/paygiftactivity/activities/{activity_id}/terminate`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityTerminateResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: String,
  /// Terminate time.
  #[serde(default)]
  pub terminate_time: String,
}

/// One merchant of a pay-gift activity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityMerchantItem {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Merchant name.
  #[serde(default)]
  pub merchant_name: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
}

/// Response of `GET /v3/marketing/paygiftactivity/activities/{activity_id}/merchants`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityMerchantResponse {
  /// Merchants.
  #[serde(default)]
  pub data: Vec<PayGiftActivityMerchantItem>,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Limit.
  #[serde(default)]
  pub limit: i64,
  /// Activity id.
  #[serde(default)]
  pub activity_id: String,
}

/// One invalid merchant in an add-merchant response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityInvalidMerchant {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Invalid reason.
  #[serde(default)]
  pub invalid_reason: String,
}

/// Response of `POST /v3/marketing/paygiftactivity/activities/{activity_id}/merchants/add`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityMerchantAddResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: String,
  /// Invalid merchant list.
  #[serde(default)]
  pub invalid_merchant_id_list: Vec<PayGiftActivityInvalidMerchant>,
  /// Add time.
  #[serde(default)]
  pub add_time: String,
}

/// Response of `POST /v3/marketing/paygiftactivity/activities/{activity_id}/merchants/delete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayGiftActivityMerchantDeleteResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: String,
  /// Delete time.
  #[serde(default)]
  pub delete_time: String,
}

// ============================================================================
// Merchant applyment (特约商户进件 / 结算账户) models
// ============================================================================

/// Response of `POST /v3/applyment4sub/applyment/`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Apply4SubSubmitResponse {
  /// WeChat application id.
  #[serde(default)]
  pub applyment_id: i64,
}

/// One audit rejection detail of an applyment.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Apply4SubAuditDetail {
  /// Rejected field.
  #[serde(default)]
  pub field: String,
  /// Field name.
  #[serde(default)]
  pub field_name: String,
  /// Reject reason.
  #[serde(default)]
  pub reject_reason: String,
}

/// Response of the applyment status query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Apply4SubQueryResponse {
  /// Business application code.
  #[serde(default)]
  pub business_code: String,
  /// WeChat application id.
  #[serde(default)]
  pub applyment_id: i64,
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Super administrator signing URL.
  #[serde(default)]
  pub sign_url: String,
  /// Applyment state.
  #[serde(default)]
  pub applyment_state: String,
  /// Applyment state message.
  #[serde(default)]
  pub applyment_state_msg: String,
  /// Audit details.
  #[serde(default)]
  pub audit_detail: Vec<Apply4SubAuditDetail>,
}

/// Response of `POST /v3/apply4sub/sub_merchants/{sub_mchid}/modify-settlement`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Apply4SubModifySettlementResponse {
  /// Settlement modification application number (async mode).
  #[serde(default)]
  pub application_no: String,
}

/// Response of `GET /v3/apply4sub/sub_merchants/{sub_mchid}/settlement`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Apply4SubQuerySettlementResponse {
  /// Account type.
  #[serde(default)]
  pub account_type: String,
  /// Account bank.
  #[serde(default)]
  pub account_bank: String,
  /// Bank name (with branch).
  #[serde(default)]
  pub bank_name: String,
  /// Bank branch id.
  #[serde(default)]
  pub bank_branch_id: String,
  /// Bank account number.
  #[serde(default)]
  pub account_number: String,
  /// Verification result.
  #[serde(default)]
  pub verify_result: String,
  /// Verification failure reason.
  #[serde(default)]
  pub verify_fail_reason: String,
}

/// Response of `GET /v3/apply4sub/sub_merchants/{sub_mchid}/application/{application_no}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Apply4SubSettlementApplicationResponse {
  /// Account name.
  #[serde(default)]
  pub account_name: String,
  /// Account type.
  #[serde(default)]
  pub account_type: String,
  /// Account bank.
  #[serde(default)]
  pub account_bank: String,
  /// Bank name (with branch).
  #[serde(default)]
  pub bank_name: String,
  /// Bank branch id.
  #[serde(default)]
  pub bank_branch_id: String,
  /// Bank account number.
  #[serde(default)]
  pub account_number: String,
  /// Verification result.
  #[serde(default)]
  pub verify_result: String,
  /// Verification failure reason.
  #[serde(default)]
  pub verify_fail_reason: String,
  /// Verification finish time.
  #[serde(default)]
  pub verify_finish_time: String,
}

// ============================================================================
// Transfer user confirmation authorization (免确认收款授权) models
// ============================================================================

/// Response of `POST /v3/fund-app/mch-transfer/transfer-bills/pre-transfer-with-authorization`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferPreTransferWithAuthResponse {
  /// Merchant transfer bill number.
  #[serde(default)]
  pub out_bill_no: String,
  /// WeChat transfer bill number.
  #[serde(default)]
  pub transfer_bill_no: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// State.
  #[serde(default)]
  pub state: String,
  /// Package string used to open the authorization page.
  #[serde(default)]
  pub package_info: String,
  /// User display name.
  #[serde(default)]
  pub user_display_name: String,
  /// Merchant authorization number.
  #[serde(default)]
  pub out_authorization_no: String,
}

/// Response of `POST /v3/fund-app/mch-transfer/user-confirm-authorization`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferUserConfirmAuthResponse {
  /// Merchant authorization number.
  #[serde(default)]
  pub out_authorization_no: String,
  /// State.
  #[serde(default)]
  pub state: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Package string used to open the authorization page.
  #[serde(default)]
  pub package_info: String,
}

/// Close info of a transfer authorization.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferAuthCloseInfo {
  /// Close time.
  #[serde(default)]
  pub close_time: String,
  /// Close reason.
  #[serde(default)]
  pub close_reason: String,
}

/// Response of `GET /v3/fund-app/mch-transfer/user-confirm-authorization/out-authorization-no/{no}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferUserConfirmAuthQueryResponse {
  /// Merchant authorization number.
  #[serde(default)]
  pub out_authorization_no: String,
  /// Appid.
  #[serde(default)]
  pub appid: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// User display name.
  #[serde(default)]
  pub user_display_name: String,
  /// Authorization id.
  #[serde(default)]
  pub authorization_id: String,
  /// State.
  #[serde(default)]
  pub state: String,
  /// Authorization time.
  #[serde(default)]
  pub authorize_time: String,
  /// Close info.
  #[serde(default)]
  pub close_info: Option<TransferAuthCloseInfo>,
  /// Transfer scene id.
  #[serde(default)]
  pub transfer_scene_id: String,
  /// User receive perception.
  #[serde(default)]
  pub user_recv_perception: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Package info (returned when `is_display_authorization=true`).
  #[serde(default)]
  pub package_info: String,
}

/// Response of `POST /v3/fund-app/mch-transfer/user-confirm-authorization/out-authorization-no/{no}/close`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferUserConfirmAuthCloseResponse {
  /// Merchant authorization number.
  #[serde(default)]
  pub out_authorization_no: String,
  /// Appid.
  #[serde(default)]
  pub appid: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// User display name.
  #[serde(default)]
  pub user_display_name: String,
  /// Authorization id.
  #[serde(default)]
  pub authorization_id: String,
  /// State.
  #[serde(default)]
  pub state: String,
  /// Authorization time.
  #[serde(default)]
  pub authorize_time: String,
  /// Close info.
  #[serde(default)]
  pub close_info: Option<TransferAuthCloseInfo>,
  /// Transfer scene id.
  #[serde(default)]
  pub transfer_scene_id: String,
  /// User receive perception.
  #[serde(default)]
  pub user_recv_perception: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
}

// ============================================================================
// Extended WeChat Pay v3 service models
// ============================================================================

/// Link object used in list responses.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PageLinks {
  /// Next page URL.
  #[serde(default)]
  pub next: String,
  /// Previous page URL.
  #[serde(default)]
  pub prev: String,
  /// Current page URL.
  #[serde(default)]
  pub self_link: String,
}

/// Response of `POST /v3/pay/transactions/codepay` (付款码支付).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CodePayResponse {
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
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
  /// Trade state.
  #[serde(default)]
  pub trade_state: String,
  /// Trade state description.
  #[serde(default)]
  pub trade_state_desc: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Payer.
  #[serde(default)]
  pub payer: Option<PartnerPayer>,
  /// Amount.
  #[serde(default)]
  pub amount: Option<WxAmount>,
  /// Promotion detail.
  #[serde(default)]
  pub promotion_detail: Vec<serde_json::Value>,
}

/// Response of `POST /v3/pay/transactions/out-trade-no/{out_trade_no}/reverse`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CodePayReverseResponse {
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
}

/// Response of `POST /v3/pay/partner/transactions/codepay` (服务商付款码支付).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnerCodePayResponse {
  /// Service-provider appid.
  #[serde(default)]
  pub sp_appid: String,
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Sub-merchant appid.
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
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
  /// Trade state.
  #[serde(default)]
  pub trade_state: String,
  /// Trade state description.
  #[serde(default)]
  pub trade_state_desc: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Payer.
  #[serde(default)]
  pub payer: Option<PartnerPayer>,
  /// Amount.
  #[serde(default)]
  pub amount: Option<WxAmount>,
  /// Promotion detail.
  #[serde(default)]
  pub promotion_detail: Vec<serde_json::Value>,
}

/// Response of `POST /v3/pay/partner/transactions/out-trade-no/{out_trade_no}/reverse`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnerCodePayReverseResponse {
  /// Service-provider appid.
  #[serde(default)]
  pub sp_appid: String,
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Sub-merchant appid.
  #[serde(default)]
  pub sub_appid: String,
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
}

/// Request body of `POST /v3/refund/domestic/refunds/{refund_id}/apply-abnormal-refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AbnormalRefundRequest {
  /// Abnormal refund type: `USER_BANK_CARD` or `BANK_TRANSFER`.
  #[serde(rename = "type")]
  pub refund_type: String,
  /// Bank type (e.g. `ICBC`), required for `USER_BANK_CARD`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub bank_type: Option<String>,
  /// Bank card / account number, required for `USER_BANK_CARD`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub bank_account: Option<String>,
  /// Account holder name, required for `USER_BANK_CARD`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub real_name: Option<String>,
}

/// Funding account breakdown inside [`RefundAmount`] (`amount.from`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundFrom {
  /// Funding account type, e.g. `AVAILABLE`, `UNSETTLED`.
  #[serde(default)]
  pub account: String,
  /// Amount funded from this account in cents.
  #[serde(default)]
  pub amount: i64,
}

/// Refund amount breakdown.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundAmount {
  /// Order total in cents.
  #[serde(default)]
  pub total: i64,
  /// Refund amount in cents.
  #[serde(default)]
  pub refund: i64,
  /// Funding account breakdown.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub from: Vec<RefundFrom>,
  /// Payer total in cents.
  #[serde(default)]
  pub payer_total: i64,
  /// Payer refund in cents.
  #[serde(default)]
  pub payer_refund: i64,
  /// Settlement refund in cents.
  #[serde(default)]
  pub settlement_refund: i64,
  /// Settlement total in cents.
  #[serde(default)]
  pub settlement_total: i64,
  /// Discount refund in cents.
  #[serde(default)]
  pub discount_refund: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Refund fee in cents.
  #[serde(default)]
  pub refund_fee: i64,
}

/// Response of the refund / abnormal refund APIs (`/v3/refund/domestic/refunds`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundOrderResponse {
  /// WeChat refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Merchant refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Refund channel.
  #[serde(default)]
  pub channel: String,
  /// User received account.
  #[serde(default)]
  pub user_received_account: String,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Status: `SUCCESS`, `CLOSED`, `PROCESSING`, `ABNORMAL`.
  #[serde(default)]
  pub status: String,
  /// Funds account.
  #[serde(default)]
  pub funds_account: String,
  /// Amount info.
  #[serde(default)]
  pub amount: Option<RefundAmount>,
  /// Promotion refund detail.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub promotion_detail: Vec<RefundPromotionDetail>,
}

/// Goods detail inside [`RefundPromotionDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundGoodsDetail {
  /// Merchant-side goods id.
  #[serde(default)]
  pub merchant_goods_id: String,
  /// WeChat-side goods id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub wechatpay_goods_id: Option<String>,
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

/// Coupon / promotion refund detail inside [`RefundOrderResponse`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundPromotionDetail {
  /// Coupon / promotion id.
  #[serde(default)]
  pub promotion_id: String,
  /// Scope (`GLOBAL` / `SINGLE`).
  #[serde(default)]
  pub scope: String,
  /// Type (`COUPON` / `DISCOUNT`).
  #[serde(default, rename = "type")]
  pub promotion_type: String,
  /// Discount amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Refunded discount amount in cents.
  #[serde(default)]
  pub refund_amount: i64,
  /// Goods detail.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub goods_detail: Vec<RefundGoodsDetail>,
}

/// Request body of `POST /v3/payscore/partner/serviceorder` (服务商模式创建支付分订单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreOrderPartnerCreateRequest {
  /// Service id.
  pub service_id: String,
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// Sub-merchant appid.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_appid: Option<String>,
  /// Merchant service order number.
  pub out_order_no: String,
  /// Service introduction.
  pub service_introduction: String,
  /// Post-payment items.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_payments: Vec<ScorePostPayment>,
  /// Post-payment discounts.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_discounts: Vec<ScorePostDiscount>,
  /// Risk fund.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub risk_fund: Option<ScoreRiskFund>,
  /// Service time range.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_range: Option<ScoreTimeRange>,
  /// Service location.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub location: Option<ScoreLocation>,
  /// Merchant data packet.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
  /// Notification URL.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// User openid.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub openid: Option<String>,
  /// Sub-merchant user openid.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_openid: Option<String>,
  /// Total amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub total_amount: Option<i64>,
  /// Whether the user must confirm the order.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub need_user_confirm: Option<bool>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /v3/payscore/partner/serviceorder/{out_order_no}/complete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreOrderPartnerCompleteRequest {
  /// Service id.
  pub service_id: String,
  /// Sub-merchant id.
  pub sub_mchid: String,
  /// Total amount in cents.
  pub total_amount: i64,
  /// Collection time range (raw JSON).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_range: Option<serde_json::Value>,
  /// Post-payment items.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_payments: Vec<ScorePostPayment>,
  /// Post-payment discounts.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub post_discounts: Vec<ScorePostDiscount>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /v3/discount-card/cards` (预受理领卡请求).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscountCardApplyResponse {
  /// Token for opening the card collection page.
  #[serde(default)]
  pub prepare_card_token: String,
}

/// Time range of a discount card.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscountCardTimeRange {
  /// Begin time.
  #[serde(default)]
  pub begin_time: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
}

/// Payment info for returning discounts of an unfinished discount card.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscountCardPayInformation {
  /// Pay amount in cents.
  #[serde(default)]
  pub pay_amount: i64,
  /// Pay state: `PAYING` / `PAID`.
  #[serde(default)]
  pub pay_state: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Pay time.
  #[serde(default)]
  pub pay_time: String,
}

/// Objective completion record of a discount card.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscountCardObjectiveCompletionRecord {
  /// Completion serial number.
  #[serde(default)]
  pub objective_completion_serial_no: String,
  /// Objective id.
  #[serde(default)]
  pub objective_id: String,
  /// Completion time.
  #[serde(default)]
  pub completion_time: String,
  /// `INCREASE` / `DECREASE`.
  #[serde(default)]
  pub completion_type: String,
  /// Description.
  #[serde(default)]
  pub description: String,
  /// Completion count.
  #[serde(default)]
  pub completion_count: i64,
  /// Remark.
  #[serde(default)]
  pub remark: String,
}

/// Objective of a discount card.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscountCardObjective {
  /// Objective id.
  #[serde(default)]
  pub objective_id: String,
  /// Name.
  #[serde(default)]
  pub name: String,
  /// Required count.
  #[serde(default)]
  pub count: i64,
  /// Unit.
  #[serde(default)]
  pub unit: String,
  /// Description.
  #[serde(default)]
  pub description: String,
  /// Completion records.
  #[serde(default)]
  pub objective_completion_records: Vec<DiscountCardObjectiveCompletionRecord>,
}

/// Reward usage record of a discount card.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscountCardRewardUsageRecord {
  /// Usage serial number.
  #[serde(default)]
  pub reward_usage_serial_no: String,
  /// Reward id.
  #[serde(default)]
  pub reward_id: String,
  /// Usage time.
  #[serde(default)]
  pub usage_time: String,
  /// `INCREASE` / `DECREASE`.
  #[serde(default)]
  pub usage_type: String,
  /// Description.
  #[serde(default)]
  pub description: String,
  /// Usage count.
  #[serde(default)]
  pub usage_count: i64,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Remark.
  #[serde(default)]
  pub remark: String,
}

/// Reward of a discount card.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscountCardReward {
  /// Reward id.
  #[serde(default)]
  pub reward_id: String,
  /// Name.
  #[serde(default)]
  pub name: String,
  /// Count type: `COUNT_UNLIMITED` / `COUNT_LIMIT`.
  #[serde(default)]
  pub count_type: String,
  /// Available count.
  #[serde(default)]
  pub count: i64,
  /// Unit.
  #[serde(default)]
  pub unit: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Description.
  #[serde(default)]
  pub description: String,
  /// Usage records.
  #[serde(default)]
  pub reward_usage_records: Vec<DiscountCardRewardUsageRecord>,
}

/// Response of `GET /v3/discount-card/cards/{out_card_code}` (查询先享卡订单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscountCardQueryResponse {
  /// Card id.
  #[serde(default)]
  pub card_id: String,
  /// Card template id.
  #[serde(default)]
  pub card_template_id: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Merchant card code.
  #[serde(default)]
  pub out_card_code: String,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Effective time range.
  #[serde(default)]
  pub time_range: Option<DiscountCardTimeRange>,
  /// Card state.
  #[serde(default)]
  pub state: String,
  /// Unfinished reason.
  #[serde(default)]
  pub unfinished_reason: String,
  /// Total discount amount in cents.
  #[serde(default)]
  pub total_amount: i64,
  /// Payment info.
  #[serde(default)]
  pub pay_information: Option<DiscountCardPayInformation>,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Objectives.
  #[serde(default)]
  pub objectives: Vec<DiscountCardObjective>,
  /// Rewards.
  #[serde(default)]
  pub rewards: Vec<DiscountCardReward>,
  /// Sharer openid.
  #[serde(default)]
  pub sharer_openid: String,
}

/// Response of `POST /v3/smartguide/guides` (服务人员注册).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SmartGuideRegResponse {
  /// Guide id.
  #[serde(default)]
  pub guide_id: String,
}

/// Smart guide entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SmartGuide {
  /// Guide id.
  #[serde(default)]
  pub guide_id: String,
  /// Store id.
  #[serde(default)]
  pub store_id: i64,
  /// Name.
  #[serde(default)]
  pub name: String,
  /// Mobile (encrypted).
  #[serde(default)]
  pub mobile: String,
  /// WeCom user id.
  #[serde(default)]
  pub userid: String,
  /// Work id.
  #[serde(default)]
  pub work_id: String,
}

/// Response of `GET /v3/smartguide/guides` (服务人员查询).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SmartGuideQueryResponse {
  /// Guide list.
  #[serde(default)]
  pub data: Vec<SmartGuide>,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Limit.
  #[serde(default)]
  pub limit: i64,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
}

/// Response of `GET /v3/businesscircle/user-authorizations/{openid}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusinessAuthPointsQueryResponse {
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// `UNAUTHORIZED`, `AUTHORIZED` or `DEAUTHORIZED`.
  #[serde(default)]
  pub authorize_state: String,
  /// Authorization time.
  #[serde(default)]
  pub authorize_time: String,
  /// Deauthorization time.
  #[serde(default)]
  pub deauthorize_time: String,
}

/// Response of `GET /v3/businesscircle/users/{openid}/points/commit_status`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusinessPointsStatusQueryResponse {
  /// Points commit status.
  #[serde(default)]
  pub points_commit_status: String,
}

/// Response of `GET /v3/vehicle/parking/services/find` (查询车牌服务开通信息).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VehicleParkingQueryResponse {
  /// Plate number.
  #[serde(default)]
  pub plate_number: String,
  /// Plate color.
  #[serde(default)]
  pub plate_color: String,
  /// Service open time.
  #[serde(default)]
  pub service_open_time: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Service state.
  #[serde(default)]
  pub service_state: String,
}

/// Response of `POST /v3/vehicle/parking/parkings` (创建停车入场).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VehicleParkingInResponse {
  /// Parking entry id.
  #[serde(default)]
  pub id: String,
  /// Merchant entry id.
  #[serde(default)]
  pub out_parking_no: String,
  /// Plate number.
  #[serde(default)]
  pub plate_number: String,
  /// Plate color.
  #[serde(default)]
  pub plate_color: String,
  /// Start time.
  #[serde(default)]
  pub start_time: String,
  /// Parking lot name.
  #[serde(default)]
  pub parking_name: String,
  /// Free duration in seconds.
  #[serde(default)]
  pub free_duration: i64,
  /// State.
  #[serde(default)]
  pub state: String,
  /// Block reason.
  #[serde(default)]
  pub block_reason: String,
}

/// Parking info inside a parking fee / order response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VehicleParkingInfo {
  /// Parking entry id.
  #[serde(default)]
  pub parking_id: String,
  /// Plate number.
  #[serde(default)]
  pub plate_number: String,
  /// Plate color.
  #[serde(default)]
  pub plate_color: String,
  /// Start time.
  #[serde(default)]
  pub start_time: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
  /// Parking lot name.
  #[serde(default)]
  pub parking_name: String,
  /// Charging duration in seconds.
  #[serde(default)]
  pub charging_duration: i64,
  /// Device id.
  #[serde(default)]
  pub device_id: String,
}

/// Response of `POST /v3/vehicle/transactions/parking` (扣费受理) and
/// `GET /v3/vehicle/transactions/out-trade-no/{out_trade_no}` (查询订单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VehicleParkingOrderResponse {
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Sub app id.
  #[serde(default)]
  pub sub_appid: String,
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Sub merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Description.
  #[serde(default)]
  pub description: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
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
  /// User repaid amount.
  #[serde(default)]
  pub user_repaid: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Trade scene.
  #[serde(default)]
  pub trade_scene: String,
  /// Parking info.
  #[serde(default)]
  pub parking_info: Option<VehicleParkingInfo>,
  /// Payer.
  #[serde(default)]
  pub payer: Option<PartnerPayer>,
  /// Amount.
  #[serde(default)]
  pub amount: Option<WxAmount>,
  /// Promotion detail.
  #[serde(default)]
  pub promotion_detail: Vec<serde_json::Value>,
}

/// Response of `POST /v3/marketing/partnerships/build` and `terminate`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnershipsBuildResponse {
  /// Partner info.
  #[serde(default)]
  pub partner: Option<PartnershipPartner>,
  /// Authorized data.
  #[serde(default)]
  pub authorized_data: Option<PartnershipAuthorizedData>,
  /// State: `ESTABLISHED` / `TERMINATED`.
  #[serde(default)]
  pub state: String,
  /// Build time.
  #[serde(default)]
  pub build_time: String,
  /// Create time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
}

/// Partner info of a partnership.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnershipPartner {
  /// Partner appid.
  #[serde(default)]
  pub appid: String,
  /// Partner type.
  #[serde(rename = "type", default)]
  pub partner_type: String,
  /// Partner merchant id.
  #[serde(default)]
  pub merchant_id: String,
}

/// Authorized data of a partnership.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnershipAuthorizedData {
  /// Business type.
  #[serde(default)]
  pub business_type: String,
  /// Scenarios.
  #[serde(default)]
  pub scenarios: Vec<String>,
  /// Stock id.
  #[serde(default)]
  pub stock_id: String,
}

/// Response of `POST /v3/marketing/partnerships/terminate`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnershipsTerminateResponse {
  /// Terminate time.
  #[serde(default)]
  pub terminate_time: String,
}

/// Partnership list entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnershipsItem {
  /// Partner info.
  #[serde(default)]
  pub partner: Option<PartnershipPartner>,
  /// Authorized data.
  #[serde(default)]
  pub authorized_data: Option<PartnershipAuthorizedData>,
  /// Build time.
  #[serde(default)]
  pub build_time: String,
  /// Terminate time.
  #[serde(default)]
  pub terminate_time: String,
  /// Create time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
}

/// Response of `GET /v3/marketing/partnerships`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnershipsListResponse {
  /// Partnerships.
  #[serde(default)]
  pub data: Vec<PartnershipsItem>,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Limit.
  #[serde(default)]
  pub limit: i64,
}

/// Response of the violation notify URL APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ViolationNotifyUrlResponse {
  /// Notify URL.
  #[serde(default)]
  pub notify_url: String,
}

/// Recovery specification of a merchant limitation.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LimitationRecoverySpecification {
  /// Limitation case id.
  #[serde(default)]
  pub limitation_case_id: String,
  /// Limitation reason type.
  #[serde(default)]
  pub limitation_reason_type: String,
  /// Limitation reason.
  #[serde(default)]
  pub limitation_reason: String,
  /// Limitation reason description.
  #[serde(default)]
  pub limitation_reason_describe: String,
  /// Related limitations.
  #[serde(default)]
  pub relate_limitations: Vec<String>,
  /// Other related limitations.
  #[serde(default)]
  pub other_relate_limitations: String,
  /// Recovery method.
  #[serde(default)]
  pub recover_way: String,
  /// Recovery method params.
  #[serde(default)]
  pub recover_way_param: String,
  /// Recovery help URL.
  #[serde(default)]
  pub recover_help_url: String,
  /// Limitation action type.
  #[serde(default)]
  pub limitation_action_type: String,
  /// Limitation start date (RFC 3339).
  #[serde(default)]
  pub limitation_start_date: String,
  /// Limitation duration (RFC 3339).
  #[serde(default)]
  pub limitation_date: String,
}

/// Response of `GET /v3/mch-operation-manage/merchant-limitations/sub-mchid/{sub_mchid}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantLimitationsResponse {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Limited functions.
  #[serde(default)]
  pub limited_functions: Vec<String>,
  /// Other limited functions description.
  #[serde(default)]
  pub other_limited_functions: String,
  /// Recovery specifications.
  #[serde(default)]
  pub recovery_specifications: Vec<LimitationRecoverySpecification>,
}

/// Response of the media upload APIs (`/v3/merchant/media/*`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MediaUploadResponse {
  /// Media id.
  #[serde(default)]
  pub media_id: String,
}

/// Response of `POST /v3/marketing/favor/media/image-upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketMediaUploadResponse {
  /// Media URL.
  #[serde(default)]
  pub media_url: String,
}

/// Response of the bank search APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BankSearchResponse {
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Data list (raw JSON items).
  #[serde(default)]
  pub data: Vec<serde_json::Value>,
  /// Pagination links.
  #[serde(default)]
  pub links: Option<serde_json::Value>,
}

/// Response of `GET /v3/capital/capitallhh/areas/provinces`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BankProvinceListResponse {
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Province entries.
  #[serde(default)]
  pub data: Vec<BankProvinceInfo>,
}

/// Province entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BankProvinceInfo {
  /// Province name.
  #[serde(default)]
  pub province_name: String,
  /// Province code.
  #[serde(default)]
  pub province_code: i64,
}

/// Response of `GET /v3/capital/capitallhh/areas/provinces/{province_code}/cities`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BankCityListResponse {
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// City entries.
  #[serde(default)]
  pub data: Vec<BankCityInfo>,
}

/// City entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BankCityInfo {
  /// City name.
  #[serde(default)]
  pub city_name: String,
  /// City code.
  #[serde(default)]
  pub city_code: i64,
}

/// Response of `POST /v3/palmservice/authorization/preauthorize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PalmServicePreAuthorizeResponse {
  /// Permission token for mini-program redirect.
  #[serde(default)]
  pub permission_token: String,
}

/// Response of `GET /v3/palmservice/authorization/openid/{openid}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PalmServiceOpenidQueryResponse {
  /// Organization id.
  #[serde(default)]
  pub organization_id: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// State.
  #[serde(default)]
  pub state: String,
  /// Authorization time.
  #[serde(default)]
  pub authorize_time: String,
}

/// Response of `POST /v3/med-ins/orders` (医保自费混合收款下单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MedInsOrderResponse {
  /// Mixed order number.
  #[serde(default)]
  pub mix_trade_no: String,
  /// Mixed pay status.
  #[serde(default)]
  pub mix_pay_status: String,
  /// Self-pay status.
  #[serde(default)]
  pub self_pay_status: String,
  /// Medical insurance pay status.
  #[serde(default)]
  pub med_ins_pay_status: String,
  /// Paid time.
  #[serde(default)]
  pub paid_time: String,
  /// Passthrough response content.
  #[serde(default)]
  pub passthrough_response_content: String,
}

/// Cash add / reduce detail of a medical insurance order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MedInsCashDetail {
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Type.
  #[serde(rename = "type", default)]
  pub detail_type: String,
}

/// Response of the medical insurance order query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MedInsQueryOrderResponse {
  /// Mixed order number.
  #[serde(default)]
  pub mix_trade_no: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Medical institution order number.
  #[serde(default)]
  pub serial_no: String,
  /// Mixed pay status.
  #[serde(default)]
  pub mix_pay_status: String,
  /// Self-pay status.
  #[serde(default)]
  pub self_pay_status: String,
  /// Medical insurance pay status.
  #[serde(default)]
  pub med_ins_pay_status: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: i64,
  /// Medical insurance pool pay.
  #[serde(default)]
  pub med_ins_gov_fee: i64,
  /// Medical insurance personal account pay.
  #[serde(default)]
  pub med_ins_self_fee: i64,
  /// Medical insurance other pay.
  #[serde(default)]
  pub med_ins_other_fee: i64,
  /// Self-pay after medical insurance.
  #[serde(default)]
  pub med_ins_cash_fee: i64,
  /// WeChat cash pay.
  #[serde(default)]
  pub wechat_pay_cash_fee: i64,
  /// Cash add details.
  #[serde(default)]
  pub cash_add_detail: Vec<MedInsCashDetail>,
  /// Cash reduce details.
  #[serde(default)]
  pub cash_reduce_detail: Vec<MedInsCashDetail>,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Medical institution name.
  #[serde(default)]
  pub med_inst_name: String,
  /// Medical institution number.
  #[serde(default)]
  pub med_inst_no: String,
  /// Whether paying for relatives.
  #[serde(default)]
  pub pay_for_relatives: bool,
  /// Medical bureau pay order id.
  #[serde(default)]
  pub pay_order_id: String,
  /// Medical bureau pay auth number.
  #[serde(default)]
  pub pay_auth_no: String,
  /// Geo location.
  #[serde(default)]
  pub geo_location: String,
  /// City id.
  #[serde(default)]
  pub city_id: String,
  /// Medical order create time.
  #[serde(default)]
  pub med_ins_order_create_time: String,
  /// Paid time.
  #[serde(default)]
  pub paid_time: String,
  /// Mixed pay type.
  #[serde(default)]
  pub mix_pay_type: String,
  /// Order type.
  #[serde(default)]
  pub order_type: String,
  /// Prepay id.
  #[serde(default)]
  pub prepay_id: String,
  /// Callback URL.
  #[serde(default)]
  pub callback_url: String,
  /// Passthrough response content.
  #[serde(default)]
  pub passthrough_response_content: String,
  /// Passthrough request content.
  #[serde(default)]
  pub passthrough_request_content: String,
  /// Extra fields.
  #[serde(default)]
  pub extends: String,
  /// Attach.
  #[serde(default)]
  pub attach: String,
  /// Channel number.
  #[serde(default)]
  pub channel_no: String,
  /// Whether medical test environment.
  #[serde(default)]
  pub med_ins_test_env: bool,
}

/// Response of `GET /v3/profitsharing/transactions/{transaction_id}/amounts`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingUnsplitAmountResponse {
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Unsplit amount in cents.
  #[serde(default)]
  pub unsplit_amount: i64,
}

/// Response of `GET /v3/profitsharing/merchant-configs/{sub_mchid}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingMerchantConfigsResponse {
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Max sharing ratio (in 1/10000).
  #[serde(default)]
  pub max_ratio: i64,
}

/// Bill detail entry of an ecommerce fund flow bill.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceBillDetail {
  /// Bill sequence number.
  #[serde(default)]
  pub bill_sequence: i64,
  /// Hash type.
  #[serde(default)]
  pub hash_type: String,
  /// Hash value.
  #[serde(default)]
  pub hash_value: String,
  /// Download URL.
  #[serde(default)]
  pub download_url: String,
  /// Encrypted AES key (base64, encrypted with the merchant certificate).
  #[serde(default)]
  pub encrypt_key: String,
  /// Random nonce for bill decryption.
  #[serde(default)]
  pub nonce: String,
}

/// Response of `GET /v3/ecommerce/bill/fundflowbill`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcommerceFundFlowBillResponse {
  /// Number of bill files.
  #[serde(default)]
  pub download_bill_count: i64,
  /// Bill file entries.
  #[serde(default)]
  pub download_bill_list: Vec<EcommerceBillDetail>,
}

/// Response of `GET /v3/merchantfund/merchant/income-records`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantIncomeRecordResponse {
  /// Income records.
  #[serde(default)]
  pub data: Vec<MerchantIncomeRecordItem>,
  /// Pagination links.
  #[serde(default)]
  pub links: Option<serde_json::Value>,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Limit.
  #[serde(default)]
  pub limit: i64,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
}

/// Merchant bank income record.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantIncomeRecordItem {
  /// Merchant id.
  #[serde(default)]
  pub mchid: String,
  /// Account type.
  #[serde(default)]
  pub account_type: String,
  /// Income record type.
  #[serde(default)]
  pub income_record_type: String,
  /// Income record id.
  #[serde(default)]
  pub income_record_id: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
  /// Bank name.
  #[serde(default)]
  pub bank_name: String,
  /// Bank account name.
  #[serde(default)]
  pub bank_account_name: String,
  /// Bank account number (masked).
  #[serde(default)]
  pub bank_account_number: String,
  /// Recharge remark.
  #[serde(default)]
  pub recharge_remark: String,
}

/// Query parameters for `GET /v3/merchant/fund/withdraw/bill-type/{bill_type}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WithdrawErrBillQuery {
  /// Bill date (`YYYY-MM-DD`), defaults to yesterday when omitted.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub bill_date: Option<String>,
}

/// Response of `GET /v3/merchant/fund/withdraw/bill-type/{bill_type}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WithdrawErrBillResponse {
  /// Download URL.
  #[serde(default)]
  pub download_url: String,
  /// Hash type.
  #[serde(default)]
  pub hash_type: String,
  /// Hash value.
  #[serde(default)]
  pub hash_value: String,
}

/// Partner transfer batch detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnerTransferBatch {
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Sub-merchant id.
  #[serde(default)]
  pub sub_mchid: String,
  /// Merchant batch number.
  #[serde(default)]
  pub out_batch_no: String,
  /// WeChat batch id.
  #[serde(default)]
  pub batch_id: String,
  /// Service-provider appid.
  #[serde(default)]
  pub sp_appid: String,
  /// Sub-merchant appid.
  #[serde(default)]
  pub sub_appid: String,
  /// Batch status.
  #[serde(default)]
  pub batch_status: String,
  /// Batch type.
  #[serde(default)]
  pub batch_type: String,
  /// Authorization type.
  #[serde(default)]
  pub authorization_type: String,
  /// Batch name.
  #[serde(default)]
  pub batch_name: String,
  /// Batch remark.
  #[serde(default)]
  pub batch_remark: String,
  /// Close reason.
  #[serde(default)]
  pub close_reason: String,
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: i64,
  /// Total number.
  #[serde(default)]
  pub total_num: i64,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
  /// Success amount in cents.
  #[serde(default)]
  pub success_amount: i64,
  /// Success number.
  #[serde(default)]
  pub success_num: i64,
  /// Fail amount in cents.
  #[serde(default)]
  pub fail_amount: i64,
  /// Fail number.
  #[serde(default)]
  pub fail_num: i64,
  /// Transfer purpose.
  #[serde(default)]
  pub transfer_purpose: String,
  /// Transfer detail list.
  #[serde(default)]
  pub transfer_detail_list: Vec<TransferDetailInfo>,
}

/// Response of `POST /v3/partner-transfer/batches`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnerTransferResponse {
  /// Merchant batch number.
  #[serde(default)]
  pub out_batch_no: String,
  /// WeChat batch id.
  #[serde(default)]
  pub batch_id: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
}

/// Response of the partner transfer batch query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnerTransferQueryResponse {
  /// Batch info.
  #[serde(default)]
  pub transfer_batch: Option<PartnerTransferBatch>,
  /// Detail list.
  #[serde(default)]
  pub transfer_detail_list: Vec<TransferDetailInfo>,
  /// Offset.
  #[serde(default)]
  pub offset: i64,
  /// Limit.
  #[serde(default)]
  pub limit: i64,
}

/// Partner transfer detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartnerTransferDetailInfo {
  /// Service-provider merchant id.
  #[serde(default)]
  pub sp_mchid: String,
  /// Merchant batch number.
  #[serde(default)]
  pub out_batch_no: String,
  /// WeChat batch id.
  #[serde(default)]
  pub batch_id: String,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant detail number.
  #[serde(default)]
  pub out_detail_no: String,
  /// WeChat detail id.
  #[serde(default)]
  pub detail_id: String,
  /// Detail status.
  #[serde(default)]
  pub detail_status: String,
  /// Transfer amount in cents.
  #[serde(default)]
  pub transfer_amount: i64,
  /// Transfer remark.
  #[serde(default)]
  pub transfer_remark: String,
  /// Fail reason.
  #[serde(default)]
  pub fail_reason: String,
  /// Receiver openid.
  #[serde(default)]
  pub openid: String,
  /// Receiver user name (encrypted).
  #[serde(default)]
  pub username: String,
  /// Initiate time.
  #[serde(default)]
  pub initiate_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
}

/// Response of `POST /v3/papay/contracts/{contract_id}/notify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapayContractNotifyResponse {
  /// Result message.
  #[serde(default)]
  pub message: String,
}

// ============================================================================
// New-version merchant transfer electronic receipts (电子回单) models
// ============================================================================

/// Request body of `POST /v3/fund-app/mch-transfer/elecsign/out-bill-no`
/// (商户单号申请电子回单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferElecsignRequest {
  /// Merchant transfer bill number.
  pub out_bill_no: String,
}

/// Response of `POST /v3/fund-app/mch-transfer/elecsign/out-bill-no` and
/// `POST /v3/fund-app/mch-transfer/elecsign/transfer-bill-no`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferElecsignResponse {
  /// State: `ACCEPTED` / `FINISHED`.
  #[serde(default)]
  pub state: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
}

/// Response of the transfer electronic receipt query APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferElecsignQueryResponse {
  /// State: `ACCEPTED` / `FINISHED`.
  #[serde(default)]
  pub state: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
  /// Hash algorithm.
  #[serde(default)]
  pub hash_type: String,
  /// Hash value.
  #[serde(default)]
  pub hash_value: String,
  /// Receipt download URL (valid for 10 minutes).
  #[serde(default, rename = "download_url")]
  pub download_url: String,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: String,
}
