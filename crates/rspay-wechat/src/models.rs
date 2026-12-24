//! Wire models for WeChat Pay v3 profit sharing and merchant transfer APIs.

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
#[derive(Debug, Clone, Serialize, Deserialize)]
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
