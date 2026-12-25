//! Wire models for the Alipay openapi v2 endpoints used by this crate.

use serde::{Deserialize, Serialize};

/// Business error payload shared by every Alipay response object.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlipayErrorFields {
  /// Business code, `10000` means success.
  #[serde(default)]
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code for a failed business call.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_code: Option<String>,
  /// Sub message for a failed business call.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_msg: Option<String>,
}

impl AlipayErrorFields {
  /// Returns true when `code == "10000"`.
  pub fn is_success(&self) -> bool {
    self.code == "10000"
  }
}

/// Response of `alipay.trade.precreate`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePrecreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Merchant order number echoed back.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// QR code content the buyer scans.
  #[serde(default)]
  pub qr_code: Option<String>,
}

/// Response of `alipay.trade.create`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
}

/// Response of `alipay.trade.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Trade status, e.g. `TRADE_SUCCESS`.
  #[serde(default)]
  pub trade_status: Option<String>,
  /// Total amount as a yuan string.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Buyer user id.
  #[serde(default)]
  pub buyer_user_id: Option<String>,
  /// Buyer login id (masked).
  #[serde(default)]
  pub buyer_logon_id: Option<String>,
  /// Payment time, `yyyy-MM-dd HH:mm:ss`.
  #[serde(default)]
  pub send_pay_date: Option<String>,
}

/// Response of `alipay.trade.close`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCloseResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
}

/// Response of `alipay.trade.cancel`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCancelResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// `Y` when the payment should be retried.
  #[serde(default)]
  pub retry_flag: Option<String>,
  /// Suggested follow-up action (`close` / `refund`).
  #[serde(default)]
  pub action: Option<String>,
  /// Refund settlement time.
  #[serde(default)]
  pub gmt_refund_pay: Option<String>,
  /// Refund settlement id.
  #[serde(default)]
  pub refund_settlement_id: Option<String>,
}

/// Response of `alipay.trade.page.refund`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePageRefundResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Merchant refund number (`out_request_no`).
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Refund amount as a yuan string.
  #[serde(default)]
  pub refund_amount: Option<String>,
}

/// Response of `alipay.trade.refund`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRefundResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Refunded amount as a yuan string.
  #[serde(default)]
  pub refund_fee: Option<String>,
  /// `Y` when the refund changed the trade state.
  #[serde(default)]
  pub fund_change: Option<String>,
  /// Refund settlement time.
  #[serde(default)]
  pub gmt_refund_pay: Option<String>,
}

/// Response of `alipay.trade.fastpay.refund.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeFastpayRefundQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Merchant refund number (`out_request_no`).
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Refund amount as a yuan string.
  #[serde(default)]
  pub refund_amount: Option<String>,
  /// Refund status, e.g. `REFUND_SUCCESS`.
  #[serde(default)]
  pub refund_status: Option<String>,
  /// Refund time.
  #[serde(default)]
  pub gmt_refund_pay: Option<String>,
}

/// Request body of `alipay.trade.precreate`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePrecreateBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Total amount as a yuan string.
  pub total_amount: String,
  /// Order subject.
  pub subject: String,
  /// Order description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Relative expiry, e.g. `30m`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub timeout_express: Option<String>,
}

/// Request body of `alipay.trade.create`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCreateBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Total amount as a yuan string.
  pub total_amount: String,
  /// Order subject.
  pub subject: String,
  /// Order description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Relative expiry, e.g. `30m`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub timeout_express: Option<String>,
  /// Buyer id (`openid` in JSAPI scenarios).
  pub buyer_id: String,
}

/// Request body of `alipay.trade.app.pay` / `alipay.trade.wap.pay` / `alipay.trade.page.pay`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePageBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Total amount as a yuan string.
  pub total_amount: String,
  /// Order subject.
  pub subject: String,
  /// Product code.
  pub product_code: String,
  /// Order description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Relative expiry, e.g. `30m`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub timeout_express: Option<String>,
  /// H5 quit URL (`alipay.trade.wap.pay`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub quit_url: Option<String>,
}

/// Request body of `alipay.trade.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeQueryBiz {
  /// Merchant order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// Alipay trade number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
}

/// Request body of `alipay.trade.close`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCloseBiz {
  /// Merchant order number.
  pub out_trade_no: String,
}

/// Request body of `alipay.trade.refund`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRefundBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Merchant refund number (`out_request_no`).
  pub out_request_no: String,
  /// Refund amount as a yuan string.
  pub refund_amount: String,
  /// Original order amount as a yuan string.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub total_amount: Option<String>,
  /// Refund reason.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub refund_reason: Option<String>,
}

/// Request body of `alipay.trade.cancel`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCancelBiz {
  /// Merchant order number.
  pub out_trade_no: String,
}

/// Request body of `alipay.trade.page.refund`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePageRefundBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Merchant refund number (`out_request_no`).
  pub out_request_no: String,
  /// Refund amount as a yuan string.
  pub refund_amount: String,
  /// Refund reason.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub refund_reason: Option<String>,
  /// Business type for out_trade_no.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no_type: Option<String>,
}

/// Request body of `alipay.trade.fastpay.refund.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRefundQueryBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Merchant refund number (`out_request_no`).
  pub out_request_no: String,
}

/// One receiver entry in `alipay.trade.order.settle` (`royalty_parameters`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoyaltyParameter {
  /// `transfer` (分账) or `repay` (回退).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub royalty_type: Option<String>,
  /// Payer account (usually the merchant's Alipay user id).
  pub trans_out: String,
  /// Payer account type, e.g. `userId`, `loginName`, `openId`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trans_out_type: Option<String>,
  /// Receiver account type, e.g. `userId`, `loginName`, `openId`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trans_in_type: Option<String>,
  /// Receiver account.
  pub trans_in: String,
  /// Amount as a yuan string.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub amount: Option<String>,
  /// Description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub desc: Option<String>,
}

/// Request body of `alipay.trade.order.settle`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeOrderSettleBiz {
  /// Merchant settlement request number (`out_request_no`), unique per trade.
  pub out_request_no: String,
  /// Alipay trade number of the order to settle.
  pub trade_no: String,
  /// Receiver list.
  pub royalty_parameters: Vec<RoyaltyParameter>,
  /// Optional settlement operator id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub operator_id: Option<String>,
  /// Optional extended info.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub extend_info: Option<serde_json::Value>,
}

/// Response of `alipay.trade.order.settle`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeOrderSettleResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Alipay settlement number.
  #[serde(default)]
  pub settle_no: Option<String>,
}

/// One royalty detail entry returned by `alipay.trade.order.settle.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoyaltyDetail {
  /// Operation type (`transfer` / `repay`).
  #[serde(default)]
  pub operation_type: Option<String>,
  /// Execution time.
  #[serde(default)]
  pub execute_dt: Option<String>,
  /// Payer account.
  #[serde(default)]
  pub trans_out: Option<String>,
  /// Payer account type.
  #[serde(default)]
  pub trans_out_type: Option<String>,
  /// Receiver account.
  #[serde(default)]
  pub trans_in: Option<String>,
  /// Receiver account type.
  #[serde(default)]
  pub trans_in_type: Option<String>,
  /// Amount as a yuan string.
  #[serde(default)]
  pub amount: Option<String>,
  /// Detail state, e.g. `SUCCESS` / `FAIL`.
  #[serde(default)]
  pub state: Option<String>,
  /// Alipay detail id.
  #[serde(default)]
  pub detail_id: Option<String>,
  /// Error code when the detail failed.
  #[serde(default)]
  pub error_code: Option<String>,
  /// Error description when the detail failed.
  #[serde(default)]
  pub error_desc: Option<String>,
}

/// Request body of `alipay.trade.order.settle.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeOrderSettleQueryBiz {
  /// Merchant settlement request number (`out_request_no`).
  pub out_request_no: String,
  /// Alipay trade number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
}

/// Response of `alipay.trade.order.settle.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeOrderSettleQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Merchant settlement request number.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Settlement operation time.
  #[serde(default)]
  pub operation_dt: Option<String>,
  /// Royalty detail list.
  #[serde(default)]
  pub royalty_detail_list: Vec<RoyaltyDetail>,
}

/// Payee information for `alipay.fund.trans.uni.transfer`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayeeInfo {
  /// Payee account (user id, login id, openid or bank card number).
  pub identity: String,
  /// Account type, e.g. `ALIPAY_LOGON_ID`, `ALIPAY_USER_ID`, `ALIPAY_OPEN_ID`, `BANKCARD_ACCOUNT`.
  pub identity_type: String,
  /// Payee real name (required for `ALIPAY_LOGON_ID`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<String>,
}

/// Request body of `alipay.fund.trans.uni.transfer`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundTransUniTransferBiz {
  /// Merchant transfer order number (`out_biz_no`).
  pub out_biz_no: String,
  /// Transfer amount as a yuan string.
  pub trans_amount: String,
  /// Product code, e.g. `TRANS_ACCOUNT_NO_PWD`.
  pub product_code: String,
  /// Business scene, e.g. `DIRECT_TRANSFER`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub biz_scene: Option<String>,
  /// Payee information.
  pub payee_info: PayeeInfo,
  /// Transfer title.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub order_title: Option<String>,
  /// Transfer remark.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub remark: Option<String>,
  /// Optional business params (e.g. `payer_show_name`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub business_params: Option<serde_json::Value>,
}

/// Response of `alipay.fund.trans.uni.transfer`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundTransUniTransferResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Merchant transfer order number.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Alipay transfer order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Alipay fund order id.
  #[serde(default)]
  pub pay_fund_order_id: Option<String>,
  /// Transfer status, e.g. `SUCCESS`, `FAIL`, `DEALING`.
  #[serde(default)]
  pub status: Option<String>,
  /// Transfer time.
  #[serde(default)]
  pub trans_date: Option<String>,
}

/// Request body of `alipay.fund.trans.common.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundTransCommonQueryBiz {
  /// Product code.
  pub product_code: String,
  /// Business scene.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub biz_scene: Option<String>,
  /// Alipay transfer order id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub order_id: Option<String>,
  /// Merchant transfer order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_biz_no: Option<String>,
}

/// Response of `alipay.fund.trans.common.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundTransCommonQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay transfer order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Merchant transfer order number.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Transfer status.
  #[serde(default)]
  pub status: Option<String>,
  /// Alipay fund order id.
  #[serde(default)]
  pub pay_fund_order_id: Option<String>,
  /// Transfer amount.
  #[serde(default)]
  pub trans_amount: Option<String>,
  /// Payment time.
  #[serde(default)]
  pub pay_date: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Error code.
  #[serde(default)]
  pub error_code: Option<String>,
}

/// Request body of `alipay.data.dataservice.bill.downloadurl.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillDownloadUrlQueryBiz {
  /// Bill type: `trade`, `signcustomer`, `trade_alt`.
  pub bill_type: String,
  /// Bill date in `yyyy-MM-dd` format.
  pub bill_date: String,
}

/// Response of `alipay.data.dataservice.bill.downloadurl.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillDownloadUrlQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Temporary download URL for the bill file.
  #[serde(default)]
  pub bill_download_url: Option<String>,
}

// ============================================================================
// Barcode / face payment (alipay.trade.pay)
// ============================================================================

/// Request body of `alipay.trade.pay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradePayBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Order subject.
  pub subject: String,
  /// Total amount as a yuan string.
  pub total_amount: String,
  /// Payment barcode (`auth_code`) scanned from the buyer's wallet.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub auth_code: Option<String>,
  /// Product code, e.g. `FACE_TO_FACE_PAYMENT`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub product_code: Option<String>,
  /// Payment scene, e.g. `bar_code`, `wave_code`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub scene: Option<String>,
  /// Buyer id (Alipay user id / openid).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_id: Option<String>,
  /// Buyer openid (new openid model).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_open_id: Option<String>,
  /// Order description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Relative expiry, e.g. `30m`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub timeout_express: Option<String>,
  /// Merchant settlement request number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_request_no: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// One fund channel breakdown in a payment response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeFundBill {
  /// Fund channel, e.g. `ALIPAYACCOUNT`, `BANKCARD`.
  #[serde(default)]
  pub fund_channel: String,
  /// Amount paid through this channel.
  #[serde(default)]
  pub amount: String,
  /// Real amount after discount.
  #[serde(default)]
  pub real_amount: Option<String>,
  /// Fund type.
  #[serde(default)]
  pub fund_type: Option<String>,
}

/// Response of `alipay.trade.pay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradePayResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Buyer logon id.
  #[serde(default)]
  pub buyer_logon_id: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Receipt amount.
  #[serde(default)]
  pub receipt_amount: Option<String>,
  /// Buyer-paid amount.
  #[serde(default)]
  pub buyer_pay_amount: Option<String>,
  /// Point amount.
  #[serde(default)]
  pub point_amount: Option<String>,
  /// Invoice amount.
  #[serde(default)]
  pub invoice_amount: Option<String>,
  /// Fund channel breakdown.
  #[serde(default)]
  pub fund_bill_list: Vec<TradeFundBill>,
  /// Store name.
  #[serde(default)]
  pub store_name: Option<String>,
  /// Buyer user id.
  #[serde(default)]
  pub buyer_user_id: Option<String>,
  /// Buyer openid.
  #[serde(default)]
  pub buyer_open_id: Option<String>,
  /// Discount amount.
  #[serde(default)]
  pub discount_amount: Option<String>,
  /// Async payment mode (for pre-authorization payments).
  #[serde(default)]
  pub async_payment_mode: Option<String>,
}

/// Request body of `alipay.trade.order.pay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeOrderPayBiz {
  /// Alipay trade number.
  pub trade_no: String,
  /// Merchant order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// Buyer id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_id: Option<String>,
  /// Buyer openid.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_open_id: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `alipay.trade.order.pay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeOrderPayResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Fulfillment amount.
  #[serde(default)]
  pub fulfillment_amount: Option<String>,
  /// Merchant request number.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Payment time.
  #[serde(default)]
  pub gmt_payment: Option<String>,
  /// Async payment mode.
  #[serde(default)]
  pub async_payment_mode: Option<String>,
}

/// Request body of `alipay.trade.orderinfo.sync`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeOrderInfoSyncBiz {
  /// Merchant request number.
  pub out_request_no: String,
  /// Alipay trade number.
  pub trade_no: String,
  /// Business type, e.g. `CREDIT_AUTH`.
  pub biz_type: String,
  /// Order business info (JSON string).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub order_biz_info: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `alipay.trade.orderinfo.sync`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeOrderInfoSyncResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Buyer user id.
  #[serde(default)]
  pub buyer_user_id: Option<String>,
  /// Buyer openid.
  #[serde(default)]
  pub buyer_open_id: Option<String>,
}

// ============================================================================
// Customs declaration (alipay.trade.customs.declare)
// ============================================================================

/// Request body of `alipay.trade.customs.declare`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeCustomsDeclareBiz {
  /// Merchant customs request number.
  pub out_request_no: String,
  /// Alipay trade number.
  pub trade_no: String,
  /// Merchant customs code.
  pub merchant_customs_code: String,
  /// Merchant customs name.
  pub merchant_customs_name: String,
  /// Declaration amount as a yuan string.
  pub amount: String,
  /// Customs place, e.g. `HANGZHOU_ZS`.
  pub customs_place: String,
  /// Buyer name (required by some customs).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_name: Option<String>,
  /// Buyer id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_id: Option<String>,
  /// Buyer phone.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_phone: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `alipay.trade.customs.declare`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeCustomsDeclareResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Alipay declaration number.
  #[serde(default)]
  pub alipay_declare_no: Option<String>,
  /// Customs pay code.
  #[serde(default)]
  pub pay_code: Option<String>,
  /// Customs pay transaction id.
  #[serde(default)]
  pub pay_transaction_id: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Currency.
  #[serde(default)]
  pub currency: Option<String>,
  /// Verification department.
  #[serde(default)]
  pub ver_dept: Option<String>,
  /// Identity verification result.
  #[serde(default)]
  pub identity_check: Option<String>,
}

// ============================================================================
// Fund account, transfer query/refund and payee binding
// ============================================================================

/// Request body of `alipay.fund.account.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAccountQueryBiz {
  /// Alipay user id.
  pub alipay_user_id: String,
  /// Account type, e.g. `ACCT_TRANSFER`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub account_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `alipay.fund.account.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAccountQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Available amount.
  #[serde(default)]
  pub available_amount: Option<String>,
  /// Frozen amount.
  #[serde(default)]
  pub freeze_amount: Option<String>,
}

/// Request body of `alipay.fund.trans.order.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransOrderQueryBiz {
  /// Merchant transfer order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_biz_no: Option<String>,
  /// Alipay transfer order id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub order_id: Option<String>,
}

/// Response of `alipay.fund.trans.order.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransOrderQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay transfer order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Merchant transfer order number.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Transfer status.
  #[serde(default)]
  pub status: Option<String>,
  /// Payment time.
  #[serde(default)]
  pub pay_date: Option<String>,
  /// Arrival time.
  #[serde(default)]
  pub arrival_time_end: Option<String>,
  /// Fee.
  #[serde(default)]
  pub order_fee: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Error code.
  #[serde(default)]
  pub error_code: Option<String>,
}

/// Request body of `alipay.fund.trans.refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransRefundBiz {
  /// Alipay transfer order id.
  pub order_id: String,
  /// Merchant refund request number.
  pub out_request_no: String,
  /// Refund amount as a yuan string.
  pub refund_amount: String,
  /// Transfer remark.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub remark: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `alipay.fund.trans.refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransRefundResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Refund order id.
  #[serde(default)]
  pub refund_order_id: Option<String>,
  /// Alipay transfer order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Merchant refund request number.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Refund status.
  #[serde(default)]
  pub status: Option<String>,
  /// Refund amount.
  #[serde(default)]
  pub refund_amount: Option<String>,
  /// Refund date.
  #[serde(default)]
  pub refund_date: Option<String>,
}

/// Request body of `alipay.fund.trans.payee.bind.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransPayeeBindQueryBiz {
  /// Payee account (user id, login id or openid).
  pub identity: String,
  /// Account type, e.g. `ALIPAY_USER_ID`, `ALIPAY_LOGON_ID`, `ALIPAY_OPEN_ID`.
  pub identity_type: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `alipay.fund.trans.payee.bind.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransPayeeBindQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Whether the payee account is bound (`true` / `false`).
  #[serde(default)]
  pub bind: Option<String>,
}

// ============================================================================
// Fund authorization (资金授权 / 预授权)
// ============================================================================

/// Request body of `alipay.fund.auth.order.freeze`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOrderFreezeBiz {
  /// Payment barcode (`auth_code`).
  pub auth_code: String,
  /// Barcode type, e.g. `bar_code`, `wave_code`.
  pub auth_code_type: String,
  /// Merchant authorization order number.
  pub out_order_no: String,
  /// Merchant freeze request number.
  pub out_request_no: String,
  /// Order title.
  pub order_title: String,
  /// Freeze amount as a yuan string.
  pub amount: String,
  /// Product code, e.g. `PRE_AUTH_ONLINE`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub product_code: Option<String>,
  /// Payee user id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub payee_user_id: Option<String>,
  /// Payee logon id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub payee_logon_id: Option<String>,
  /// Payee openid.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub payee_open_id: Option<String>,
  /// Extra parameters (JSON string).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub extra_param: Option<String>,
  /// Business parameters (JSON string).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub business_params: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `alipay.fund.auth.order.freeze`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOrderFreezeResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay authorization number.
  #[serde(default)]
  pub auth_no: Option<String>,
  /// Merchant authorization order number.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Alipay operation id.
  #[serde(default)]
  pub operation_id: Option<String>,
  /// Merchant freeze request number.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Frozen amount.
  #[serde(default)]
  pub amount: Option<String>,
  /// Operation status, e.g. `SUCCESS`, `INIT`, `CLOSED`.
  #[serde(default)]
  pub status: Option<String>,
  /// Payer user id.
  #[serde(default)]
  pub payer_user_id: Option<String>,
  /// Payer openid.
  #[serde(default)]
  pub payer_open_id: Option<String>,
  /// Payer logon id.
  #[serde(default)]
  pub payer_logon_id: Option<String>,
  /// Operation time.
  #[serde(default)]
  pub gmt_trans: Option<String>,
}

/// Request body of `alipay.fund.auth.order.voucher.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOrderVoucherCreateBiz {
  /// Merchant authorization order number.
  pub out_order_no: String,
  /// Merchant freeze request number.
  pub out_request_no: String,
  /// Order title.
  pub order_title: String,
  /// Freeze amount as a yuan string.
  pub amount: String,
  /// Product code.
  pub product_code: String,
  /// Payee user id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub payee_user_id: Option<String>,
  /// Payee logon id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub payee_logon_id: Option<String>,
  /// Extra parameters (JSON string).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub extra_param: Option<String>,
  /// Business parameters (JSON string).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub business_params: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `alipay.fund.auth.order.voucher.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOrderVoucherCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Merchant authorization order number.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Merchant freeze request number.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Voucher code type (`qr_code`, `bar_code`, ...).
  #[serde(default)]
  pub code_type: Option<String>,
  /// Voucher code value.
  #[serde(default)]
  pub code_value: Option<String>,
  /// Voucher QR code URL.
  #[serde(default)]
  pub code_url: Option<String>,
}

/// Request body of `alipay.fund.auth.order.unfreeze`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOrderUnfreezeBiz {
  /// Alipay authorization number.
  pub auth_no: String,
  /// Merchant unfreeze request number.
  pub out_request_no: String,
  /// Unfreeze amount as a yuan string.
  pub amount: String,
  /// Unfreeze remark.
  pub remark: String,
  /// Extra parameters (JSON string).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub extra_param: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `alipay.fund.auth.order.unfreeze`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOrderUnfreezeResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay authorization number.
  #[serde(default)]
  pub auth_no: Option<String>,
  /// Merchant authorization order number.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Alipay operation id.
  #[serde(default)]
  pub operation_id: Option<String>,
  /// Merchant unfreeze request number.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Unfrozen amount.
  #[serde(default)]
  pub amount: Option<String>,
  /// Operation status.
  #[serde(default)]
  pub status: Option<String>,
  /// Operation time.
  #[serde(default)]
  pub gmt_trans: Option<String>,
  /// Credit amount.
  #[serde(default)]
  pub credit_amount: Option<String>,
  /// Fund amount.
  #[serde(default)]
  pub fund_amount: Option<String>,
}

/// Request body of `alipay.fund.auth.operation.detail.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOperationDetailQueryBiz {
  /// Alipay authorization number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub auth_no: Option<String>,
  /// Merchant authorization order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_order_no: Option<String>,
  /// Alipay operation id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub operation_id: Option<String>,
  /// Merchant request number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_request_no: Option<String>,
}

/// Response of `alipay.fund.auth.operation.detail.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOperationDetailQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay authorization number.
  #[serde(default)]
  pub auth_no: Option<String>,
  /// Merchant authorization order number.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Authorization order status.
  #[serde(default)]
  pub order_status: Option<String>,
  /// Total frozen amount.
  #[serde(default)]
  pub total_freeze_amount: Option<String>,
  /// Remaining amount.
  #[serde(default)]
  pub rest_amount: Option<String>,
  /// Total paid amount.
  #[serde(default)]
  pub total_pay_amount: Option<String>,
  /// Order title.
  #[serde(default)]
  pub order_title: Option<String>,
  /// Payer logon id.
  #[serde(default)]
  pub payer_logon_id: Option<String>,
  /// Payer user id.
  #[serde(default)]
  pub payer_user_id: Option<String>,
  /// Payer openid.
  #[serde(default)]
  pub payer_open_id: Option<String>,
  /// Alipay operation id.
  #[serde(default)]
  pub operation_id: Option<String>,
  /// Merchant request number.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Operation amount.
  #[serde(default)]
  pub amount: Option<String>,
  /// Operation type (`FREEZE`, `UNFREEZE`, `PAY`).
  #[serde(default)]
  pub operation_type: Option<String>,
  /// Operation status.
  #[serde(default)]
  pub status: Option<String>,
  /// Remark.
  #[serde(default)]
  pub remark: Option<String>,
  /// Operation creation time.
  #[serde(default)]
  pub gmt_create: Option<String>,
  /// Operation time.
  #[serde(default)]
  pub gmt_trans: Option<String>,
  /// Rest credit amount.
  #[serde(default)]
  pub rest_credit_amount: Option<String>,
  /// Rest fund amount.
  #[serde(default)]
  pub rest_fund_amount: Option<String>,
}

/// Request body of `alipay.fund.auth.operation.cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOperationCancelBiz {
  /// Alipay authorization number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub auth_no: Option<String>,
  /// Merchant authorization order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_order_no: Option<String>,
  /// Alipay operation id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub operation_id: Option<String>,
  /// Merchant request number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_request_no: Option<String>,
  /// Cancel remark.
  pub remark: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Response of `alipay.fund.auth.operation.cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOperationCancelResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay authorization number.
  #[serde(default)]
  pub auth_no: Option<String>,
  /// Merchant authorization order number.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Alipay operation id.
  #[serde(default)]
  pub operation_id: Option<String>,
  /// Merchant request number.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Cancel action result.
  #[serde(default)]
  pub action: Option<String>,
}

// ============================================================================
// Subscription / Nexus Pay (订阅 / 周期扣款) models
// ============================================================================

/// Recurring pricing configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlipayRecurringConfig {
  /// Pricing interval, e.g. `MONTH`, `YEAR`, `DAY`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub interval: Option<String>,
  /// Number of intervals.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub interval_count: Option<i64>,
  /// Usage type.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub usage_type: Option<String>,
  /// Trial period in days.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub trial_period_days: Option<i64>,
}

/// Price object of a subscription product.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlipayNexusPayPrice {
  /// Price id.
  #[serde(default)]
  pub id: String,
  /// Whether active.
  #[serde(default)]
  pub active: bool,
  /// Price type (`recurring` / `one_time`).
  #[serde(default, rename = "type")]
  pub price_type: String,
  /// Unit amount in cents.
  #[serde(default)]
  pub unit_amount: i64,
  /// Related product id.
  #[serde(default)]
  pub product_id: String,
  /// Related product.
  #[serde(default)]
  pub product: Option<Box<AlipayNexusPayProduct>>,
  /// Recurring configuration.
  #[serde(default)]
  pub recurring: Option<AlipayRecurringConfig>,
  /// Metadata.
  #[serde(default)]
  pub metadata: String,
  /// Creation time.
  #[serde(default)]
  pub gmt_create: String,
}

/// Product object of a subscription.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlipayNexusPayProduct {
  /// Product id.
  #[serde(default)]
  pub id: String,
  /// Product name.
  #[serde(default)]
  pub name: String,
  /// Product description.
  #[serde(default)]
  pub description: String,
  /// Whether active.
  #[serde(default)]
  pub active: bool,
  /// Default price id.
  #[serde(default)]
  pub default_price_id: String,
  /// Default price.
  #[serde(default)]
  pub default_price: Option<AlipayNexusPayPrice>,
  /// Metadata.
  #[serde(default)]
  pub metadata: String,
  /// Creation time.
  #[serde(default)]
  pub gmt_create: String,
}

/// Subscription item.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlipaySubscriptionItem {
  /// Item id.
  #[serde(default)]
  pub item_id: String,
  /// Price id.
  #[serde(default)]
  pub price_id: String,
  /// Quantity.
  #[serde(default)]
  pub quantity: i64,
  /// Creation time.
  #[serde(default)]
  pub created: String,
  /// Price.
  #[serde(default)]
  pub price: Option<AlipayNexusPayPrice>,
}

/// Subscription details.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlipaySubscription {
  /// Subscription id.
  #[serde(default)]
  pub subscription_id: String,
  /// Customer id.
  #[serde(default)]
  pub customer_id: String,
  /// Subscription title.
  #[serde(default)]
  pub subscribe_title: String,
  /// Subscription status.
  #[serde(default)]
  pub subscription_status: String,
  /// Current period start.
  #[serde(default)]
  pub current_period_start: String,
  /// Current period end.
  #[serde(default)]
  pub current_period_end: String,
  /// Whether the subscription cancels at period end.
  #[serde(default)]
  pub cancel_at_period_end: bool,
  /// Start date.
  #[serde(default)]
  pub start_date: String,
  /// Cancel date.
  #[serde(default)]
  pub canceled_date: String,
  /// Creation time.
  #[serde(default)]
  pub created: String,
  /// Items.
  #[serde(default)]
  pub items: Vec<AlipaySubscriptionItem>,
}

/// Response of `alipay.trade.product.create` and `alipay.trade.product.modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeProductResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Product id.
  #[serde(default)]
  pub product_id: Option<String>,
}

/// Response of `alipay.trade.product.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeProductQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Product list.
  #[serde(default)]
  pub product_list: Vec<AlipayNexusPayProduct>,
}

/// Response of `alipay.trade.price.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradePriceCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Price id.
  #[serde(default)]
  pub price_id: Option<String>,
  /// Product id.
  #[serde(default)]
  pub product_id: Option<String>,
}

/// Response of `alipay.trade.price.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradePriceQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Price id.
  #[serde(default)]
  pub id: Option<String>,
  /// Whether active.
  #[serde(default)]
  pub active: bool,
  /// Related product id.
  #[serde(default)]
  pub product_id: Option<String>,
  /// Unit amount in cents.
  #[serde(default)]
  pub unit_amount: Option<i64>,
  /// Price type (`recurring` / `one_time`).
  #[serde(default, rename = "type")]
  pub price_type: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: Option<String>,
  /// Creation time.
  #[serde(default)]
  pub gmt_create: Option<String>,
  /// Related product.
  #[serde(default)]
  pub product: Option<AlipayNexusPayProduct>,
  /// Recurring configuration.
  #[serde(default)]
  pub recurring: Option<AlipayRecurringConfig>,
}

/// Response of `alipay.trade.customer.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeCustomerCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Customer id.
  #[serde(default)]
  pub customer_id: Option<String>,
}

/// Response of `alipay.trade.subscription.create` and `modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeSubscriptionResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Payment amount in cents.
  #[serde(default)]
  pub pay_amount: Option<i64>,
  /// Alipay jump schema (long link).
  #[serde(default)]
  pub alipay_jump_schema: Option<String>,
  /// Alipay schema (short link).
  #[serde(default)]
  pub alipay_schema: Option<String>,
  /// Subscription id.
  #[serde(default)]
  pub subscription_id: Option<String>,
}

/// Response of `alipay.trade.subscription.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeSubscriptionQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Subscriptions.
  #[serde(default)]
  pub subscriptions: Vec<AlipaySubscription>,
}

// ============================================================================
// Industry invoice (支付开票) models
// ============================================================================

/// Trade info of an industry invoice application.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndustryInvoiceTradeInfo {
  /// Channel type.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub channel_type: Option<String>,
  /// Order trade number.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
}

/// Item info of an industry invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndustryInvoiceItemInfo {
  /// Serial number.
  #[serde(default)]
  pub serial_no: i64,
  /// Item code.
  #[serde(default)]
  pub item_code: String,
  /// Tax code.
  #[serde(default)]
  pub tax_code: String,
  /// Tax category name.
  #[serde(default)]
  pub item_category_name: String,
  /// Item name.
  #[serde(default)]
  pub item_name: String,
  /// Specification.
  #[serde(default)]
  pub item_spec: String,
  /// Unit.
  #[serde(default)]
  pub item_unit: String,
  /// Quantity (decimal string).
  #[serde(default)]
  pub item_num: String,
  /// Amount (yuan string).
  #[serde(default)]
  pub item_amount: String,
  /// Tax rate.
  #[serde(default)]
  pub item_tax_rate: String,
  /// Tax amount.
  #[serde(default)]
  pub item_tax_amount: String,
  /// Invoice line property.
  #[serde(default)]
  pub invoice_line_property: String,
  /// Favoured policy flag.
  #[serde(default)]
  pub favoured_policy_flag: String,
  /// Related blue serial number.
  #[serde(default)]
  pub related_blue_serial_no: i64,
}

/// Real property business info of an industry invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndustryInvoiceRealPropertyBusiness {
  /// Serial number.
  #[serde(default)]
  pub serial_no: i64,
  /// Real property code.
  #[serde(default)]
  pub real_property_code: String,
  /// Province.
  #[serde(default)]
  pub real_property_province: String,
  /// City.
  #[serde(default)]
  pub real_property_city: String,
  /// Address.
  #[serde(default)]
  pub real_property_address: String,
  /// Cross-city flag.
  #[serde(default)]
  pub cross_city_flag: String,
  /// Certificate number.
  #[serde(default)]
  pub real_property_cert_no: String,
  /// Area.
  #[serde(default)]
  pub real_property_area: String,
  /// Plate numbers.
  #[serde(default)]
  pub plate_no_list: Vec<String>,
  /// Start time.
  #[serde(default)]
  pub start_time: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
}

/// Response of `alipay.commerce.ec.industryinvoice.invoiceapply.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndustryInvoiceApplyCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay invoice application id.
  #[serde(default)]
  pub invoice_apply_id: Option<String>,
}

/// Response of `alipay.commerce.ec.industryinvoice.invoiceapply.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndustryInvoiceApplyQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay invoice application id.
  #[serde(default)]
  pub invoice_apply_id: Option<String>,
  /// Outer application id.
  #[serde(default)]
  pub outer_apply_id: Option<String>,
  /// Trade list.
  #[serde(default)]
  pub trade_list: Vec<IndustryInvoiceTradeInfo>,
  /// Enterprise tax number.
  #[serde(default)]
  pub tax_no: Option<String>,
  /// Invoice product id.
  #[serde(default)]
  pub product_id: Option<String>,
  /// Buyer name.
  #[serde(default)]
  pub buyer_name: Option<String>,
  /// Buyer tax number.
  #[serde(default)]
  pub buyer_tax_no: Option<String>,
  /// Buyer tax number type.
  #[serde(default)]
  pub buyer_tax_no_type: Option<String>,
  /// Buyer address.
  #[serde(default)]
  pub buyer_address: Option<String>,
  /// Buyer telephone.
  #[serde(default)]
  pub buyer_tel: Option<String>,
  /// Buyer bank name.
  #[serde(default)]
  pub buyer_bank_name: Option<String>,
  /// Buyer bank account.
  #[serde(default)]
  pub buyer_bank_account: Option<String>,
  /// Seller name.
  #[serde(default)]
  pub seller_name: Option<String>,
  /// Seller tax number.
  #[serde(default)]
  pub seller_tax_no: Option<String>,
  /// Invoice type (`BLUE` / `RED`).
  #[serde(default)]
  pub invoice_type: Option<String>,
  /// Invoice number.
  #[serde(default)]
  pub invoice_no: Option<String>,
  /// Invoice date.
  #[serde(default)]
  pub invoice_date: Option<String>,
  /// Invoice kind.
  #[serde(default)]
  pub invoice_kind: Option<String>,
  /// Red invoice reason.
  #[serde(default)]
  pub invoice_red_reason: Option<String>,
  /// Related blue invoice number.
  #[serde(default)]
  pub related_blue_invoice_no: Option<String>,
  /// Red confirmation number.
  #[serde(default)]
  pub red_confirmation_no: Option<String>,
  /// Red confirmation uuid.
  #[serde(default)]
  pub red_confirmation_uuid: Option<String>,
  /// Invoice status.
  #[serde(default)]
  pub invoice_status: Option<String>,
  /// Invoice failure code.
  #[serde(default)]
  pub invoice_fail_code: Option<String>,
  /// Invoice failure description.
  #[serde(default)]
  pub invoice_fail_desc: Option<String>,
  /// Image file URL.
  #[serde(default)]
  pub img_file_url: Option<String>,
  /// PDF file URL.
  #[serde(default)]
  pub pdf_file_url: Option<String>,
  /// Amount without tax.
  #[serde(default)]
  pub invoice_amount_without_tax: Option<String>,
  /// Tax amount.
  #[serde(default)]
  pub invoice_tax_amount: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub invoice_amount: Option<String>,
  /// Remark.
  #[serde(default)]
  pub remark: Option<String>,
  /// Item list.
  #[serde(default)]
  pub invoice_item_list: Vec<IndustryInvoiceItemInfo>,
  /// Real property business list.
  #[serde(default)]
  pub real_property_business_list: Vec<IndustryInvoiceRealPropertyBusiness>,
}

/// Invoice clerk info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndustryInvoiceClerk {
  /// Clerk certificate number.
  #[serde(default)]
  pub clerk_cert_no: String,
  /// Clerk name.
  #[serde(default)]
  pub clerk_name: String,
  /// Clerk number.
  #[serde(default)]
  pub clerk_no: String,
}

/// Product config of an enterprise invoice product.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndustryCompanyProductConfig {
  /// Config key.
  #[serde(default)]
  pub config_key: String,
  /// Config value.
  #[serde(default)]
  pub config_value: String,
}

/// Enterprise invoice product info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndustryCompanyProductInfo {
  /// Product id.
  #[serde(default)]
  pub product_id: String,
  /// Product name.
  #[serde(default)]
  pub product_name: String,
  /// Product config.
  #[serde(default)]
  pub company_product_config: Vec<IndustryCompanyProductConfig>,
}

/// Response of `alipay.commerce.ec.industryinvoice.company.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndustryInvoiceCompanyQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Enterprise tax number.
  #[serde(default)]
  pub tax_no: Option<String>,
  /// Enterprise name.
  #[serde(default)]
  pub company_name: Option<String>,
  /// Invoice clerk info.
  #[serde(default)]
  pub invoice_clerk: Option<IndustryInvoiceClerk>,
  /// Enabled product info list.
  #[serde(default)]
  pub company_product_info_list: Vec<IndustryCompanyProductInfo>,
}

/// Response of `alipay.commerce.ec.industryinvoice.invoiceapply.retry`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndustryInvoiceApplyRetryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

// ============================================================================
// Marketing (营销) models: 现金红包活动, 营销卡片, 推广二维码, 券咨询
// ============================================================================

/// Response of `alipay.open.app.qrcode.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAppQrcodeCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Promotion QR code URL.
  #[serde(default)]
  pub qr_code_url: Option<String>,
}

/// Response of `alipay.marketing.campaign.cash.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignCashCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Crowd no.
  #[serde(default)]
  pub crowd_no: Option<String>,
  /// Pay URL.
  #[serde(default)]
  pub pay_url: Option<String>,
  /// Original crowd no.
  #[serde(default)]
  pub origin_crowd_no: Option<String>,
}

/// Response of `alipay.marketing.campaign.cash.trigger`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignCashTriggerResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Trigger result (`SUCCESS` / `FAIL`).
  #[serde(default)]
  pub trigger_result: Option<String>,
  /// Prize amount (yuan string).
  #[serde(default)]
  pub prize_amount: Option<String>,
  /// Whether triggered repeatedly.
  #[serde(default)]
  pub repeat_trigger_flag: Option<String>,
  /// Partner id.
  #[serde(default)]
  pub partner_id: Option<String>,
  /// Error message.
  #[serde(default)]
  pub error_msg: Option<String>,
  /// Coupon name.
  #[serde(default)]
  pub coupon_name: Option<String>,
  /// Prize message.
  #[serde(default)]
  pub prize_msg: Option<String>,
  /// Merchant logo.
  #[serde(default)]
  pub merchant_logo: Option<String>,
  /// Biz no.
  #[serde(default)]
  pub biz_no: Option<String>,
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: Option<String>,
}

/// Response of `alipay.marketing.campaign.cash.status.modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignCashStatusModifyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// One cash campaign in a list response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CashCampaignInfo {
  /// Crowd no.
  #[serde(default)]
  pub crowd_no: String,
  /// Original crowd no.
  #[serde(default)]
  pub origin_crowd_no: String,
  /// Campaign status.
  #[serde(default)]
  pub camp_status: String,
  /// Coupon name.
  #[serde(default)]
  pub coupon_name: String,
}

/// Response of `alipay.marketing.campaign.cash.list.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignCashListQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Page size.
  #[serde(default)]
  pub page_size: Option<String>,
  /// Campaign list.
  #[serde(default)]
  pub camp_list: Vec<CashCampaignInfo>,
  /// Page index.
  #[serde(default)]
  pub page_index: Option<String>,
  /// Total size.
  #[serde(default)]
  pub total_size: Option<String>,
}

/// Response of `alipay.marketing.campaign.cash.detail.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignCashDetailQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Crowd no.
  #[serde(default)]
  pub crowd_no: Option<String>,
  /// Coupon name.
  #[serde(default)]
  pub coupon_name: Option<String>,
  /// Prize message.
  #[serde(default)]
  pub prize_msg: Option<String>,
  /// Prize type.
  #[serde(default)]
  pub prize_type: Option<String>,
  /// Start time.
  #[serde(default)]
  pub start_time: Option<String>,
  /// End time.
  #[serde(default)]
  pub end_time: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<f64>,
  /// Sent amount.
  #[serde(default)]
  pub send_amount: Option<f64>,
  /// Total count.
  #[serde(default)]
  pub total_num: Option<i64>,
  /// Sent count.
  #[serde(default)]
  pub total_count: Option<i64>,
  /// Original crowd no.
  #[serde(default)]
  pub origin_crowd_no: Option<String>,
  /// Campaign status.
  #[serde(default)]
  pub camp_status: Option<String>,
}

/// One voucher in an order voucher consult response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherConsult {
  /// Voucher id.
  #[serde(default)]
  pub voucher_id: String,
  /// Voucher name.
  #[serde(default)]
  pub voucher_name: String,
  /// Voucher type.
  #[serde(default)]
  pub voucher_type: String,
  /// Promotion type.
  #[serde(default)]
  pub promo_type: String,
  /// Reduction amount.
  #[serde(default)]
  pub reduction_amount: String,
  /// Specified amount.
  #[serde(default)]
  pub specified_amount: String,
  /// Reduction ratio.
  #[serde(default)]
  pub reduction_ratio: String,
  /// Ceiling amount.
  #[serde(default)]
  pub ceiling_amount: String,
  /// Threshold amount.
  #[serde(default)]
  pub threshold_amount: String,
  /// Promotion amount.
  #[serde(default)]
  pub promo_amount: String,
  /// Promotion text.
  #[serde(default)]
  pub promo_text: String,
  /// Item promotion info (raw JSON).
  #[serde(default)]
  pub item_promo_info: Option<serde_json::Value>,
}

/// Response of `alipay.marketing.campaign.order.voucher.consult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignOrderVoucherConsultResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Optimal total promotion amount.
  #[serde(default)]
  pub optimal_total_promo_amount: Option<String>,
  /// Voucher consult list.
  #[serde(default)]
  pub voucher_consult_list: Vec<VoucherConsult>,
}

/// Response of `alipay.marketing.card.template.create` and `modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardTemplateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Template id.
  #[serde(default)]
  pub template_id: Option<String>,
}

/// Template style info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardTemplateStyleInfo {
  /// Card show name.
  #[serde(default)]
  pub card_show_name: String,
  /// Logo id.
  #[serde(default)]
  pub logo_id: String,
  /// Background id.
  #[serde(default)]
  pub background_id: String,
  /// Brand name.
  #[serde(default)]
  pub brand_name: String,
}

/// Card level config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardLevelConf {
  /// Level.
  #[serde(default)]
  pub level: String,
  /// Level show name.
  #[serde(default)]
  pub level_show_name: String,
}

/// Response of `alipay.marketing.card.template.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardTemplateQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Template style info.
  #[serde(default)]
  pub template_style_info: Option<MarketingCardTemplateStyleInfo>,
  /// Access version.
  #[serde(default)]
  pub access_version: Option<String>,
  /// Card level configs.
  #[serde(default)]
  pub card_level_confs: Vec<MarketingCardLevelConf>,
  /// Template form config (raw JSON).
  #[serde(default)]
  pub template_form_config: Option<serde_json::Value>,
  /// SPI app id.
  #[serde(default)]
  pub spi_app_id: Option<String>,
}

/// Response of `alipay.marketing.card.update`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardUpdateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Result code.
  #[serde(default)]
  pub result_code: Option<String>,
}

/// Response of `alipay.marketing.card.delete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardDeleteResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Card info of a marketing card query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardInfo {
  /// Biz card no.
  #[serde(default)]
  pub biz_card_no: String,
  /// External card no.
  #[serde(default)]
  pub external_card_no: String,
  /// Open date.
  #[serde(default)]
  pub open_date: String,
  /// Valid date.
  #[serde(default)]
  pub valid_date: String,
  /// Level.
  #[serde(default)]
  pub level: String,
  /// Point.
  #[serde(default)]
  pub point: String,
  /// Balance.
  #[serde(default)]
  pub balance: String,
  /// Template id.
  #[serde(default)]
  pub template_id: String,
  /// Front image id.
  #[serde(default)]
  pub front_image_id: String,
}

/// Response of `alipay.marketing.card.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Card info.
  #[serde(default)]
  pub card_info: Option<MarketingCardInfo>,
  /// Schema URL.
  #[serde(default)]
  pub schema_url: Option<String>,
  /// Pass id.
  #[serde(default)]
  pub pass_id: Option<String>,
}

// ============================================================================
// Member / user (会员 / 用户授权 / 协议) models
// ============================================================================

/// OAuth token info returned by `alipay.system.oauth.token`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlipayOauthToken {
  /// User id.
  #[serde(default)]
  pub user_id: String,
  /// Open id.
  #[serde(default)]
  pub open_id: String,
  /// Alipay user id.
  #[serde(default)]
  pub alipay_user_id: String,
  /// Union id.
  #[serde(default)]
  pub union_id: String,
  /// Access token.
  #[serde(default)]
  pub access_token: String,
  /// Expiry in seconds.
  #[serde(default)]
  pub expires_in: i64,
  /// Refresh token.
  #[serde(default)]
  pub refresh_token: String,
  /// Refresh token expiry in seconds.
  #[serde(default)]
  pub re_expires_in: i64,
  /// Authorization start time.
  #[serde(default)]
  pub auth_start: String,
  /// Token type.
  #[serde(default)]
  pub auth_token_type: String,
}

/// Response of `alipay.system.oauth.token`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SystemOauthTokenResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Token info.
  #[serde(flatten)]
  pub token: AlipayOauthToken,
}

/// Response of `alipay.open.auth.userauth.relationship.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAuthRelationshipQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Query detail (JSON string).
  #[serde(default)]
  pub query_detail: Option<String>,
}

/// One de-authorized detail entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DelOAuthDetail {
  /// De-authorization time.
  #[serde(default)]
  pub del_auth_time: String,
  /// User id.
  #[serde(default)]
  pub user_id: String,
  /// Open id.
  #[serde(default)]
  pub open_id: String,
}

/// Response of `alipay.user.deloauth.detail.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserDelOAuthDetailQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Details.
  #[serde(default)]
  pub details: Vec<DelOAuthDetail>,
}

/// Response of `alipay.user.info.share`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserInfoShareResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
  /// Avatar URL.
  #[serde(default)]
  pub avatar: Option<String>,
  /// Province.
  #[serde(default)]
  pub province: Option<String>,
  /// City.
  #[serde(default)]
  pub city: Option<String>,
  /// Nick name.
  #[serde(default)]
  pub nick_name: Option<String>,
  /// Whether the user is a student.
  #[serde(default)]
  pub is_student_certified: Option<String>,
  /// User type.
  #[serde(default)]
  pub user_type: Option<String>,
  /// User status.
  #[serde(default)]
  pub user_status: Option<String>,
  /// Whether certified.
  #[serde(default)]
  pub is_certified: Option<String>,
  /// Gender.
  #[serde(default)]
  pub gender: Option<String>,
  /// Certificate type.
  #[serde(default)]
  pub cert_type: Option<String>,
  /// Certificate number.
  #[serde(default)]
  pub cert_no: Option<String>,
  /// Mobile number.
  #[serde(default)]
  pub mobile: Option<String>,
  /// User name.
  #[serde(default)]
  pub user_name: Option<String>,
}

/// Response of `alipay.user.certify.open.initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserCertifyOpenInitResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
}

/// Response of `alipay.user.certify.open.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserCertifyOpenQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Whether passed (`T` / `F`).
  #[serde(default)]
  pub passed: Option<String>,
  /// Identity info (JSON string).
  #[serde(default)]
  pub identity_info: Option<String>,
  /// Material info (JSON string).
  #[serde(default)]
  pub material_info: Option<String>,
}

/// Response of `alipay.user.agreement.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAgreementQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Principal id.
  #[serde(default)]
  pub principal_id: Option<String>,
  /// Principal open id.
  #[serde(default)]
  pub principal_open_id: Option<String>,
  /// Valid time.
  #[serde(default)]
  pub valid_time: Option<String>,
  /// Alipay logon id.
  #[serde(default)]
  pub alipay_logon_id: Option<String>,
  /// Invalid time.
  #[serde(default)]
  pub invalid_time: Option<String>,
  /// Principal type.
  #[serde(default)]
  pub pricipal_type: Option<String>,
  /// Device id.
  #[serde(default)]
  pub device_id: Option<String>,
  /// Sign scene.
  #[serde(default)]
  pub sign_scene: Option<String>,
  /// Agreement no.
  #[serde(default)]
  pub agreement_no: Option<String>,
  /// Third party type.
  #[serde(default)]
  pub third_party_type: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
  /// Sign time.
  #[serde(default)]
  pub sign_time: Option<String>,
  /// Personal product code.
  #[serde(default)]
  pub personal_product_code: Option<String>,
  /// External agreement no.
  #[serde(default)]
  pub external_agreement_no: Option<String>,
  /// Zhima open id.
  #[serde(default)]
  pub zm_open_id: Option<String>,
  /// External logon id.
  #[serde(default)]
  pub external_logon_id: Option<String>,
  /// Credit auth mode.
  #[serde(default)]
  pub credit_auth_mode: Option<String>,
  /// Single quota.
  #[serde(default)]
  pub single_quota: Option<String>,
  /// Last deduct time.
  #[serde(default)]
  pub last_deduct_time: Option<String>,
  /// Next deduct time.
  #[serde(default)]
  pub next_deduct_time: Option<String>,
}

/// Response of `alipay.user.agreement.unsign`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAgreementUnsignResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.user.agreement.executionplan.modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAgreementExecutionplanModifyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Agreement no.
  #[serde(default)]
  pub agreement_no: Option<String>,
  /// Deduct time.
  #[serde(default)]
  pub deduct_time: Option<String>,
}

/// Response of `alipay.user.agreement.transfer`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAgreementTransferResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Execute time.
  #[serde(default)]
  pub execute_time: Option<String>,
  /// Period type.
  #[serde(default)]
  pub period_type: Option<String>,
  /// Amount.
  #[serde(default)]
  pub amount: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Total payments.
  #[serde(default)]
  pub total_payments: Option<String>,
  /// Period.
  #[serde(default)]
  pub period: Option<String>,
}

/// School info of a two-stage common use response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HSchoolInfo {
  /// School standard code.
  #[serde(default)]
  pub school_std_code: String,
  /// Campus no.
  #[serde(default)]
  pub campus_no: String,
}

/// Identity info of a two-stage common use response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserIdentityInfo {
  /// High school info.
  #[serde(default)]
  pub h_school_info: Vec<HSchoolInfo>,
}

/// Response of `alipay.user.twostage.common.use`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserTwostageCommonUseResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
  /// User identity info.
  #[serde(default)]
  pub user_identity_info: Vec<UserIdentityInfo>,
}

/// Response of `alipay.user.auth.zhimaorg.identity.apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAuthZhimaorgIdentityApplyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Access token.
  #[serde(default)]
  pub access_token: Option<String>,
  /// Auth token type.
  #[serde(default)]
  pub auth_token_type: Option<String>,
  /// Refresh token.
  #[serde(default)]
  pub refresh_token: Option<String>,
}

/// Response of `alipay.user.charity.recordexist.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserCharityRecordexistQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Donation tag.
  #[serde(default)]
  pub donation_tag: Option<String>,
}

/// Response of `alipay.user.alipaypoint.send`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAlipaypointSendResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Record id.
  #[serde(default)]
  pub record_id: Option<String>,
}

/// Response of `koubei.member.data.isv.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MemberDataIsvCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// One family archive entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FamilyArchiveDetail {
  /// Archive id.
  #[serde(default)]
  pub archive_id: String,
  /// Real name.
  #[serde(default)]
  pub real_name: String,
  /// Certificate number.
  #[serde(default)]
  pub cert_no: String,
  /// Certificate type.
  #[serde(default)]
  pub cert_type: String,
  /// Mobile.
  #[serde(default)]
  pub mobile: String,
  /// Email.
  #[serde(default)]
  pub email: String,
  /// Role.
  #[serde(default)]
  pub role: String,
  /// Province.
  #[serde(default)]
  pub province: String,
  /// City.
  #[serde(default)]
  pub city: String,
  /// Desensitized logon id.
  #[serde(default)]
  pub desensitized_logon_id: String,
  /// Area.
  #[serde(default)]
  pub area: String,
  /// Desensitized real name.
  #[serde(default)]
  pub desensitized_real_name: String,
  /// Address.
  #[serde(default)]
  pub address: String,
  /// Zip code.
  #[serde(default)]
  pub zip: String,
  /// Birthday.
  #[serde(default)]
  pub birthday: String,
  /// Gender.
  #[serde(default)]
  pub gender: String,
  /// Profession.
  #[serde(default)]
  pub profession: String,
}

/// Response of `alipay.user.family.archive.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserFamilyArchiveQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Archive list.
  #[serde(default)]
  pub archive_list: Vec<FamilyArchiveDetail>,
}

/// Response of `alipay.user.family.archive.initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserFamilyArchiveInitializeResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Archive plugin URL.
  #[serde(default)]
  pub archive_plugin_url: Option<String>,
}

/// Response of `alipay.user.certdoc.certverify.preconsult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserCertdocCertverifyPreconsultResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Verify id.
  #[serde(default)]
  pub verify_id: Option<String>,
}

/// Response of `alipay.user.certdoc.certverify.consult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserCertdocCertverifyConsultResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Whether passed (`T` / `F`).
  #[serde(default)]
  pub passed: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Failure params.
  #[serde(default)]
  pub fail_params: Option<String>,
}

/// Response of `alipay.user.family.share.zmgo.initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserFamilyShareZmgoInitializeResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Whether shareable.
  #[serde(default)]
  pub shareable: bool,
  /// Whether already sharing.
  #[serde(default)]
  pub has_sharing: bool,
  /// Family sharing link.
  #[serde(default)]
  pub family_sharing_link: Option<String>,
}

/// Response of `alipay.user.dtbank.qrcodedata.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserDtbankQrcodedataQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Data date.
  #[serde(default)]
  pub data_date: Option<String>,
  /// QR code id.
  #[serde(default)]
  pub qrcode_id: Option<String>,
  /// QR code out id.
  #[serde(default)]
  pub qrcode_out_id: Option<String>,
  /// Bind card count.
  #[serde(default)]
  pub bind_card: Option<String>,
  /// Sent voucher count.
  #[serde(default)]
  pub send_voucher_cnt: Option<String>,
  /// Sent voucher amount.
  #[serde(default)]
  pub send_voucher_amt: Option<String>,
  /// Written-off voucher count.
  #[serde(default)]
  pub write_off_voucher_cnt: Option<String>,
  /// Written-off voucher amount.
  #[serde(default)]
  pub write_off_voucher_amt: Option<String>,
  /// Lead to follow.
  #[serde(default)]
  pub lead_to_follow: Option<String>,
}

/// Response of `alipay.user.alipaypoint.budgetlib.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAlipaypointBudgetlibQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Budget code.
  #[serde(default)]
  pub budget_code: Option<String>,
  /// Budget description.
  #[serde(default)]
  pub budget_desc: Option<String>,
  /// Whether enabled.
  #[serde(default)]
  pub enabled: bool,
  /// Cumulative amount.
  #[serde(default)]
  pub cumulative_amount: Option<i64>,
  /// Remaining amount.
  #[serde(default)]
  pub remain_amount: Option<i64>,
  /// Start time.
  #[serde(default)]
  pub start_time: Option<String>,
  /// End time.
  #[serde(default)]
  pub end_time: Option<String>,
}

// ============================================================================
// Zhima credit (芝麻信用) models
// ============================================================================

/// Response of `zhima.credit.score.get`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditScoreGetResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Biz no.
  #[serde(default)]
  pub biz_no: Option<String>,
  /// Zhima score.
  #[serde(default)]
  pub zm_score: Option<String>,
}

/// Response of `zhima.credit.ep.scene.rating.initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditEpSceneRatingInitializeResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Order no.
  #[serde(default)]
  pub order_no: Option<String>,
}

/// Response of `zhima.credit.ep.scene.fulfillment.sync`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditEpSceneFulfillmentSyncResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Fulfillment order no.
  #[serde(default)]
  pub fulfillment_order_no: Option<String>,
}

/// Response of `zhima.credit.ep.scene.agreement.use` and `cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditEpSceneAgreementResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Credit order no.
  #[serde(default)]
  pub credit_order_no: Option<String>,
}

/// One fulfillment result.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaFulfillmentResult {
  /// Fulfillment order no.
  #[serde(default)]
  pub fulfillment_order_no: String,
  /// Merchant order no.
  #[serde(default)]
  pub out_order_no: String,
}

/// Response of `zhima.credit.ep.scene.fulfillmentlist.sync`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditEpSceneFulfillmentListSyncResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Fulfillment results.
  #[serde(default)]
  pub fulfillment_result_list: Vec<ZhimaFulfillmentResult>,
}

/// Response of `zhima.credit.pe.zmgo.cumulation.sync`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPeZmgoCumulationSyncResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Agreement no.
  #[serde(default)]
  pub aagreement_no: Option<String>,
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
}

/// Response of `zhima.merchant.zmgo.cumulate.sync`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaMerchantZmgoCumulateSyncResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Agreement id.
  #[serde(default)]
  pub agreement_id: Option<String>,
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
}

/// One cumulate data detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCumulateDataDetail {
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: String,
  /// Refer out biz no.
  #[serde(default)]
  pub refer_out_biz_no: String,
  /// Biz time.
  #[serde(default)]
  pub biz_time: String,
  /// Action type.
  #[serde(default)]
  pub action_type: String,
  /// Data type.
  #[serde(default)]
  pub data_type: String,
  /// Sub data type.
  #[serde(default)]
  pub sub_data_type: String,
  /// Task description.
  #[serde(default)]
  pub task_desc: String,
  /// Task amount.
  #[serde(default)]
  pub task_amount: String,
  /// Task times.
  #[serde(default)]
  pub task_times: i64,
  /// Discount description.
  #[serde(default)]
  pub discount_desc: String,
  /// Discount amount.
  #[serde(default)]
  pub discount_amount: String,
}

/// Response of `zhima.merchant.zmgo.cumulate.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaMerchantZmgoCumulateQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Agreement id.
  #[serde(default)]
  pub agreement_id: Option<String>,
  /// Aggregate amount.
  #[serde(default)]
  pub aggr_amount: Option<String>,
  /// Aggregate times.
  #[serde(default)]
  pub aggr_times: Option<i64>,
  /// Aggregate discount amount.
  #[serde(default)]
  pub aggr_discount_amount: Option<String>,
  /// Page no.
  #[serde(default)]
  pub page_no: Option<i64>,
  /// Page size.
  #[serde(default)]
  pub page_size: Option<i64>,
  /// Detail list.
  #[serde(default)]
  pub detail_list: Vec<ZhimaCumulateDataDetail>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
}

/// Response of `zhima.merchant.zmgo.template.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaMerchantZmgoTemplateCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Template no.
  #[serde(default)]
  pub template_no: Option<String>,
}

/// Basic config of a Zhima Go template.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaZmgoBasicConfig {
  /// Template name.
  #[serde(default)]
  pub template_name: String,
  /// Partner id.
  #[serde(default)]
  pub partner_id: String,
  /// ISV pid.
  #[serde(default)]
  pub isv_pid: String,
  /// Biz type.
  #[serde(default)]
  pub biz_type: String,
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: String,
  /// Merchant custom logo.
  #[serde(default)]
  pub merchant_custom_logo: String,
  /// Contact.
  #[serde(default)]
  pub contact: String,
  /// Template no.
  #[serde(default)]
  pub template_no: String,
}

/// Obligation config of a Zhima Go template.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaZmgoObligationConfig {
  /// Obligation template.
  #[serde(default)]
  pub obligation_template: String,
  /// Obligation times.
  #[serde(default)]
  pub obligation_times: String,
  /// Obligation amount in cents.
  #[serde(default)]
  pub obligation_amount: i64,
  /// Promise type description.
  #[serde(default)]
  pub promise_type_desc: String,
  /// Benefit URL.
  #[serde(default)]
  pub benefit_url: String,
  /// Task progress redirect schema.
  #[serde(default)]
  pub task_progress_redirect_schema: String,
}

/// Right config of a Zhima Go template.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaZmgoRightConfig {
  /// Custom benefit description.
  #[serde(default)]
  pub custom_benefit_desc: String,
  /// Custom sub-benefit description.
  #[serde(default)]
  pub custom_sub_benefit_desc: String,
  /// Cumulative preferential redirect schema.
  #[serde(default)]
  pub cumulative_preferential_redirect_schema: String,
}

/// Open config of a Zhima Go template.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct ZhimaZmgoOpenConfig {
  /// Freeze amount.
  #[serde(default)]
  pub freeze_amount: String,
  /// Period mode.
  #[serde(default)]
  pub period_mode: String,
  /// Period time.
  #[serde(default)]
  pub period_time: String,
  /// Appoint date.
  #[serde(default)]
  pub appoint_date: String,
  /// Minimum sign interval.
  #[serde(default)]
  pub min_sign_interval: String,
  /// Whether expire deferral is supported.
  #[serde(default)]
  pub support_expire_deferral: bool,
  /// Custom open tip list.
  #[serde(default)]
  pub custom_open_tip_list: String,
  /// Card color scheme.
  #[serde(default)]
  pub card_color_scheme: String,
  /// Custom open tips.
  #[serde(default)]
  pub custom_open_tips: String,
  /// Whether to show the sign success page.
  #[serde(default)]
  pub show_sign_success_page: bool,
  /// Sign success task button description.
  #[serde(default)]
  pub sign_success_task_button_desc: String,
  /// Sign again schema.
  #[serde(default)]
  pub sign_again_schema: String,
  /// Apply button description.
  #[serde(default)]
  pub apply_button_desc: String,
}

/// Cycle flex withhold config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaZmgoCycleFlexWithholdConfig {
  /// Total period count.
  #[serde(default)]
  pub cycle_flex_withhold_total_period_count: i64,
  /// Max price.
  #[serde(default)]
  pub cycle_flex_withhold_max_price: i64,
  /// Fee name.
  #[serde(default)]
  pub cycle_flex_withhold_fee_name: String,
}

/// Cycle withhold config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct ZhimaZmgoCycleWithholdConfig {
  /// Withhold mode.
  #[serde(default)]
  pub withhold_mode: String,
  /// Period type.
  #[serde(default)]
  pub period_type: String,
  /// Period.
  #[serde(default)]
  pub period: String,
  /// Whether high mode is supported.
  #[serde(default)]
  pub support_cycle_withhold_high_mode: bool,
  /// Deduct plan.
  #[serde(default)]
  pub deduct_plan: Vec<String>,
  /// Whether exemption period is supported.
  #[serde(default)]
  pub support_exemption_period: bool,
  /// Exemption period.
  #[serde(default)]
  pub exemption_period: String,
}

/// Settlement config of a Zhima Go template.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaZmgoSettlementConfig {
  /// Settlement type.
  #[serde(default)]
  pub settlement_type: String,
  /// Custom fee name.
  #[serde(default)]
  pub custom_fee_name: String,
  /// Cycle flex withhold config.
  #[serde(default)]
  pub cycle_flex_withhold_config: Option<ZhimaZmgoCycleFlexWithholdConfig>,
  /// Fulfill times custom settlement plan.
  #[serde(default)]
  pub fulfilltimes_custom_settlement_plan: String,
  /// Exp stop time mode.
  #[serde(default)]
  pub exp_stop_time_mode: String,
  /// Exp stop time.
  #[serde(default)]
  pub exp_stop_time: String,
  /// Exp stop delay days.
  #[serde(default)]
  pub exp_stop_delay_days: i64,
  /// Cycle withhold config.
  #[serde(default)]
  pub cycle_withhold_config: Option<ZhimaZmgoCycleWithholdConfig>,
}

/// Quit config of a Zhima Go template.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaZmgoQuitConfig {
  /// Quit type.
  #[serde(default)]
  pub quit_type: String,
  /// Quit jump URL.
  #[serde(default)]
  pub quit_jump_url: String,
  /// Quit description.
  #[serde(default)]
  pub quit_desc: String,
}

/// Ext config of a Zhima Go template.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaZmgoExtConfig {
  /// Text content fill rule id.
  #[serde(default)]
  pub text_content_fill_rule_id: String,
  /// Text content fill variable.
  #[serde(default)]
  pub text_content_fill_variable: String,
}

/// Response of `zhima.merchant.zmgo.template.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaMerchantZmgoTemplateQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Basic config.
  #[serde(default)]
  pub basic_config: Option<ZhimaZmgoBasicConfig>,
  /// Obligation config.
  #[serde(default)]
  pub obligation_config: Option<ZhimaZmgoObligationConfig>,
  /// Right config.
  #[serde(default)]
  pub right_config: Option<ZhimaZmgoRightConfig>,
  /// Open config.
  #[serde(default)]
  pub open_config: Option<ZhimaZmgoOpenConfig>,
  /// Settlement config.
  #[serde(default)]
  pub settlement_config: Option<ZhimaZmgoSettlementConfig>,
  /// Quit config.
  #[serde(default)]
  pub quit_config: Option<ZhimaZmgoQuitConfig>,
  /// Ext config.
  #[serde(default)]
  pub ext_config: Option<ZhimaZmgoExtConfig>,
}

/// Response of `zhima.credit.pe.zmgo.settle.apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPeZmgoSettleApplyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Agreement id.
  #[serde(default)]
  pub agreement_id: Option<String>,
  /// Withhold plan no.
  #[serde(default)]
  pub withhold_plan_no: Option<String>,
  /// Settle status.
  #[serde(default)]
  pub settle_status: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
}

/// Response of `zhima.credit.pe.zmgo.bizopt.close`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPeZmgoBizoptCloseResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
  /// Biz opt no.
  #[serde(default)]
  pub biz_opt_no: Option<String>,
  /// Partner id.
  #[serde(default)]
  pub partner_id: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
}

/// Response of `zhima.credit.pe.zmgo.settle.refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPeZmgoSettleRefundResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Withhold plan no.
  #[serde(default)]
  pub withhold_plan_no: Option<String>,
  /// Refund amount.
  #[serde(default)]
  pub refund_amount: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Whether retryable.
  #[serde(default)]
  pub retry: bool,
}

/// Response of `zhima.credit.pe.zmgo.preorder.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPeZmgoPreorderCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Preorder no.
  #[serde(default)]
  pub preorder_no: Option<String>,
  /// Partner id.
  #[serde(default)]
  pub partner_id: Option<String>,
  /// Biz type.
  #[serde(default)]
  pub biz_type: Option<String>,
}

/// Response of `zhima.credit.pe.zmgo.agreement.unsign`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPeZmgoAgreementUnsignResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Agreement id.
  #[serde(default)]
  pub agreement_id: Option<String>,
  /// Withhold plan no.
  #[serde(default)]
  pub withhold_plan_no: Option<String>,
}

/// Response of `zhima.credit.pe.zmgo.agreement.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPeZmgoAgreementQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Agreement id.
  #[serde(default)]
  pub agreement_id: Option<String>,
  /// Agreement name.
  #[serde(default)]
  pub agreement_name: Option<String>,
  /// Alipay user id.
  #[serde(default)]
  pub alipay_user_id: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
  /// Agreement status.
  #[serde(default)]
  pub agreement_status: Option<String>,
}

/// Response of `zhima.credit.pe.zmgo.settle.unfreeze`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPeZmgoSettleUnfreezeResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Unfreeze status.
  #[serde(default)]
  pub unfreeze_status: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub fail_reaseon: Option<String>,
  /// Whether retryable.
  #[serde(default)]
  pub retry: Option<String>,
  /// Unfreeze amount.
  #[serde(default)]
  pub unfreeze_amount: Option<String>,
}

/// Response of `zhima.credit.pe.zmgo.paysign.apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPeZmgoPaysignApplyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Biz type.
  #[serde(default)]
  pub biz_type: Option<String>,
  /// Zmgo opt no.
  #[serde(default)]
  pub zmgo_opt_no: Option<String>,
  /// Whether idempotent.
  #[serde(default)]
  pub idempotent: bool,
  /// Agreement id.
  #[serde(default)]
  pub agreement_id: Option<String>,
}

/// Response of `zhima.credit.pe.zmgo.paysign.confirm`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPeZmgoPaysignConfirmResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Agreement id.
  #[serde(default)]
  pub agreement_id: Option<String>,
}

/// Response of `zhima.credit.payafteruse.creditagreement.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPayAfterUseAgreementQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Out agreement no.
  #[serde(default)]
  pub out_agreement_no: Option<String>,
  /// Agreement status.
  #[serde(default)]
  pub agreement_status: Option<String>,
  /// Credit agreement id.
  #[serde(default)]
  pub credit_agreement_id: Option<String>,
  /// Biz time.
  #[serde(default)]
  pub biz_time: Option<String>,
  /// Ext info.
  #[serde(default)]
  pub ext_info: Option<String>,
  /// Alipay user id.
  #[serde(default)]
  pub alipay_user_id: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
}

/// Response of `zhima.credit.payafteruse.creditbizorder.order`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPayAfterUseCreditBizOrderResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Out order no.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Credit biz order id.
  #[serde(default)]
  pub credit_biz_order_id: Option<String>,
}

/// Response of `zhima.credit.payafteruse.creditbizorder.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPayAfterUseCreditBizOrderQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Credit biz order id.
  #[serde(default)]
  pub credit_biz_order_id: Option<String>,
  /// Credit agreement id.
  #[serde(default)]
  pub credit_agreement_id: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Create time.
  #[serde(default)]
  pub create_time: Option<String>,
  /// Zm service id.
  #[serde(default)]
  pub zm_service_id: Option<String>,
  /// Product code.
  #[serde(default)]
  pub product_code: Option<String>,
  /// Order status.
  #[serde(default)]
  pub order_status: Option<String>,
  /// Trade no.
  #[serde(default)]
  pub trade_no: Option<String>,
}

/// Response of `zhima.credit.payafteruse.creditbizorder.finish`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPayAfterUseCreditBizOrderFinishResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Credit biz order id.
  #[serde(default)]
  pub credit_biz_order_id: Option<String>,
  /// Order status.
  #[serde(default)]
  pub order_status: Option<String>,
}

/// Response of `zhima.customer.jobworth.adapter.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCustomerJobworthAdapterQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Adapter score.
  #[serde(default)]
  pub adapter_score: Option<String>,
  /// URL.
  #[serde(default)]
  pub url: Option<String>,
}

/// Response of `zhima.customer.jobworth.scene.use`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCustomerJobworthSceneUseResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `zhima.customer.jobworth.authentication.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCustomerJobworthAuthQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Identity result.
  #[serde(default)]
  pub identity_result: Option<String>,
  /// Identity result skip URL.
  #[serde(default)]
  pub identity_result_skip_url: Option<String>,
  /// Token status.
  #[serde(default)]
  pub token_status: Option<String>,
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
}

/// Response of `zhima.customer.jobworth.authentication.preconsult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCustomerJobworthAuthPreConsultResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Whether pre-check succeeded.
  #[serde(default)]
  pub pre_check_success: bool,
  /// Reason.
  #[serde(default)]
  pub reason: Option<String>,
}

// ============================================================================
// Third-party app auth / royalty relation / settlement models
// ============================================================================

/// One app authorization token entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlipayAppAuthTokenEntry {
  /// Authorized app id.
  #[serde(default)]
  pub auth_app_id: String,
  /// App auth token.
  #[serde(default)]
  pub app_auth_token: String,
  /// Expiry in seconds.
  #[serde(default)]
  pub expires_in: i64,
  /// App refresh token.
  #[serde(default)]
  pub app_refresh_token: String,
  /// Refresh token expiry in seconds.
  #[serde(default)]
  pub re_expires_in: i64,
  /// User id.
  #[serde(default)]
  pub user_id: String,
}

/// Response of `alipay.open.auth.token.app`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAuthTokenAppResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
  /// Authorized app id.
  #[serde(default)]
  pub auth_app_id: Option<String>,
  /// App auth token.
  #[serde(default)]
  pub app_auth_token: Option<String>,
  /// Expiry in seconds.
  #[serde(default)]
  pub expires_in: Option<i64>,
  /// App refresh token.
  #[serde(default)]
  pub app_refresh_token: Option<String>,
  /// Refresh token expiry in seconds.
  #[serde(default)]
  pub re_expires_in: Option<i64>,
  /// Token list (when authorizing multiple apps).
  #[serde(default)]
  pub tokens: Vec<AlipayAppAuthTokenEntry>,
}

/// Response of `alipay.open.auth.token.app.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAuthTokenAppQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Authorized merchant user id.
  #[serde(default)]
  pub user_id: Option<String>,
  /// Authorized merchant app id.
  #[serde(default)]
  pub auth_app_id: Option<String>,
  /// Expiry in seconds.
  #[serde(default)]
  pub expires_in: Option<i64>,
  /// Authorized API list.
  #[serde(default)]
  pub auth_methods: Vec<String>,
  /// Authorization start time.
  #[serde(default)]
  pub auth_start: Option<String>,
  /// Authorization end time.
  #[serde(default)]
  pub auth_end: Option<String>,
  /// `valid` or `invalid`.
  #[serde(default)]
  pub status: Option<String>,
}

/// Response of `alipay.open.auth.appauth.invite.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAuthTokenAppInviteCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Task page URL.
  #[serde(default)]
  pub task_page_url: Option<String>,
}

/// Response of `alipay.open.app.alipaycert.download`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PublicCertDownloadResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay certificate content (PEM).
  #[serde(default)]
  pub alipay_cert_content: Option<String>,
}

/// Response of `alipay.trade.royalty.relation.bind` and `unbind`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeRelationResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Result code.
  #[serde(default)]
  pub result_code: Option<String>,
}

/// One royalty receiver.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeRoyaltyReceiver {
  /// Receiver type.
  #[serde(default, rename = "type")]
  pub receiver_type: Option<String>,
  /// Receiver account.
  #[serde(default)]
  pub account: Option<String>,
  /// Receiver open id.
  #[serde(default)]
  pub account_open_id: Option<String>,
  /// Memo.
  #[serde(default)]
  pub memo: Option<String>,
  /// Login name.
  #[serde(default)]
  pub login_name: Option<String>,
  /// Bound login name.
  #[serde(default)]
  pub bind_login_name: Option<String>,
}

/// Response of `alipay.trade.royalty.relation.batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeRelationBatchQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Result code.
  #[serde(default)]
  pub result_code: Option<String>,
  /// Receiver list.
  #[serde(default)]
  pub receiver_list: Vec<TradeRoyaltyReceiver>,
  /// Total page count.
  #[serde(default)]
  pub total_page_num: i64,
  /// Total record count.
  #[serde(default)]
  pub total_record_num: i64,
  /// Current page number.
  #[serde(default)]
  pub current_page_num: i64,
  /// Current page size.
  #[serde(default)]
  pub current_page_size: i64,
}

/// Response of `alipay.trade.settle.confirm`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeSettleConfirmResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Settle number.
  #[serde(default)]
  pub settle_no: Option<String>,
}

/// Response of `alipay.trade.order.onsettle.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeOrderOnSettleQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Unsettled amount.
  #[serde(default)]
  pub unsettled_amount: Option<String>,
}

/// Response of `alipay.trade.royalty.rate.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeRoyaltyRateQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
  /// Max ratio.
  #[serde(default)]
  pub max_ratio: Option<String>,
}

/// Response of `alipay.security.risk.customerrisk.send`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityCustomerRiskSendResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.offline.material.image.upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OfflineMaterialImageUploadResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Image id.
  #[serde(default)]
  pub image_id: Option<String>,
  /// Image URL.
  #[serde(default)]
  pub image_url: Option<String>,
}

/// Response of `alipay.merchant.item.file.upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantItemFileUploadResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Material id.
  #[serde(default)]
  pub material_id: Option<String>,
  /// Material key.
  #[serde(default)]
  pub material_key: Option<String>,
}

/// Response of `alipay.pay.app.marketing.consult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayAppMarketingConsultResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Pre-consult id.
  #[serde(default)]
  pub pre_consult_id: Option<String>,
  /// Channel info list (raw JSON).
  #[serde(default)]
  pub channel_info_list: Vec<serde_json::Value>,
  /// Confused cipher list.
  #[serde(default)]
  pub confused_cipher_list: Vec<String>,
  /// Blind signature.
  #[serde(default)]
  pub blind_signature: Option<String>,
}

// ============================================================================
// Voucher activities / order vouchers / activity delivery (支付券 / 商家券 / 推广计划) models
// ============================================================================

/// Response of `alipay.marketing.material.image.upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingMaterialImageUploadResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Resource id.
  #[serde(default)]
  pub resource_id: Option<String>,
  /// Whether the resource needs enhancement.
  #[serde(default)]
  pub resource_enhance: bool,
  /// Resource URL.
  #[serde(default)]
  pub resource_url: Option<String>,
}

/// Response of `alipay.marketing.activity.voucher.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityVoucherCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
}

/// Response of `alipay.marketing.activity.voucher.publish` and `append`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityVoucherPublishResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Budget recharge URL.
  #[serde(default)]
  pub recharge_url: Option<String>,
}

/// Response of `alipay.marketing.activity.voucher.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityVoucherQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity base info.
  #[serde(default)]
  pub activity_base_info: Option<ActivityBaseInfo>,
  /// Voucher send mode info.
  #[serde(default)]
  pub voucher_send_mode_info: Option<VoucherSendModeInfo>,
  /// Voucher deduct info.
  #[serde(default)]
  pub voucher_deduct_info: Option<VoucherDeductInfo>,
  /// Voucher available scope info.
  #[serde(default)]
  pub voucher_available_scope_info: Option<VoucherAvailableScopeInfo>,
  /// Voucher use rule info.
  #[serde(default)]
  pub voucher_use_rule_info: Option<VoucherUseRuleInfo>,
  /// Voucher display pattern info.
  #[serde(default)]
  pub voucher_display_pattern_info: Option<VoucherDisplayPatternInfo>,
  /// Voucher customer guide info.
  #[serde(default)]
  pub voucher_customer_guide_info: Option<VoucherCustomerGuideInfo>,
  /// Voucher budget supply info.
  #[serde(default)]
  pub voucher_budget_supply_info: Option<VoucherBudgetSupplyInfo>,
  /// Voucher inventory info.
  #[serde(default)]
  pub voucher_inventory_info: Option<VoucherInventoryInfo>,
}

/// Response of `alipay.marketing.activity.voucher.modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityVoucherModifyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.marketing.activity.voucher.stop`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityVoucherStopResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.marketing.activity.ordervoucher.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// Available scope result info.
  #[serde(default)]
  pub voucher_available_scope_result_info: Option<VoucherAvailableScopeResultInfo>,
}

/// Response of `alipay.marketing.activity.ordervoucher.codedeposit`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherCodeDepositResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Success count.
  #[serde(default)]
  pub success_count: Option<i64>,
  /// Fail count.
  #[serde(default)]
  pub fail_count: Option<i64>,
  /// Successfully deposited voucher codes.
  #[serde(default)]
  pub success_voucher_code_list: Vec<String>,
  /// Failed voucher code details.
  #[serde(default)]
  pub fail_voucher_code_detail_list: Vec<FailVoucherCodeDetail>,
}

/// Response of `alipay.marketing.activity.ordervoucher.modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherModifyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Available scope result info.
  #[serde(default)]
  pub voucher_available_scope_result_info: Option<VoucherAvailableScopeResultInfo>,
}

/// Response of `alipay.marketing.activity.ordervoucher.stop`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherStopResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.marketing.activity.ordervoucher.append`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherAppendResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.marketing.activity.ordervoucher.use`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherUseResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// Voucher use detail result info.
  #[serde(default)]
  pub voucher_use_detail_result_info: Option<VoucherUseDetailResultInfo>,
}

/// Response of `alipay.marketing.activity.ordervoucher.refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherRefundResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// Voucher use detail result info.
  #[serde(default)]
  pub voucher_use_detail_result_info: Option<VoucherUseDetailResultInfo>,
}

/// Response of `alipay.marketing.activity.ordervoucher.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity base info.
  #[serde(default)]
  pub activity_base_info: Option<ActivityBaseInfo>,
  /// Voucher send mode info.
  #[serde(default)]
  pub voucher_send_mode_info: Option<VoucherSendModeInfo>,
  /// Voucher deduct info.
  #[serde(default)]
  pub voucher_deduct_info: Option<VoucherDeductInfo>,
  /// Voucher available scope info.
  #[serde(default)]
  pub voucher_available_scope_info: Option<VoucherAvailableScopeInfo>,
  /// Voucher use rule info.
  #[serde(default)]
  pub voucher_use_rule_info: Option<VoucherUseRuleInfo>,
  /// Voucher display pattern info.
  #[serde(default)]
  pub voucher_display_pattern_info: Option<VoucherDisplayPatternInfo>,
  /// Voucher customer guide info.
  #[serde(default)]
  pub voucher_customer_guide_info: Option<VoucherCustomerGuideInfo>,
  /// Voucher inventory info.
  #[serde(default)]
  pub voucher_inventory_info: Option<VoucherInventoryInfo>,
}

/// Response of `alipay.marketing.activity.ordervoucher.codecount`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherCodeCountResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Success count.
  #[serde(default)]
  pub success_count: Option<i64>,
}

/// Response of `alipay.marketing.activity.batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityBatchQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity lite infos.
  #[serde(default)]
  pub activity_lite_infos: Vec<ActivityLiteInfo>,
  /// Page number.
  #[serde(default)]
  pub page_num: Option<i64>,
  /// Page size.
  #[serde(default)]
  pub page_size: Option<i64>,
  /// Total size.
  #[serde(default)]
  pub total_size: Option<String>,
}

/// Response of `alipay.marketing.activity.consult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityConsultResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
  /// Consult result list.
  #[serde(default)]
  pub consult_result_info_list: Vec<ConsultResultInfo>,
}

/// Response of `alipay.marketing.activity.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity base info.
  #[serde(default)]
  pub activity_base_info: Option<ActivityBaseInfo>,
  /// Voucher send mode info.
  #[serde(default)]
  pub voucher_send_mode_info: Option<VoucherSendModeInfo>,
  /// Voucher deduct info.
  #[serde(default)]
  pub voucher_deduct_info: Option<VoucherDeductInfo>,
  /// Voucher use rule info.
  #[serde(default)]
  pub voucher_use_rule_info: Option<VoucherUseRuleInfo>,
  /// Voucher display pattern info.
  #[serde(default)]
  pub voucher_display_pattern_info: Option<VoucherDisplayPatternInfo>,
  /// Voucher available scope info.
  #[serde(default)]
  pub voucher_available_scope_info: Option<VoucherAvailableScopeInfo>,
  /// Voucher customer guide info.
  #[serde(default)]
  pub voucher_customer_guide_info: Option<VoucherCustomerGuideInfo>,
}

/// Response of `alipay.marketing.activity.merchant.batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryMerchantBatchQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// Merchant infos.
  #[serde(default)]
  pub merchant_infos: Vec<MerchantInfo>,
  /// Page number.
  #[serde(default)]
  pub page_num: Option<i64>,
  /// Page size.
  #[serde(default)]
  pub page_size: Option<i64>,
  /// Total size.
  #[serde(default)]
  pub total_size: Option<i64>,
}

/// Response of `alipay.marketing.activity.app.batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryAppBatchQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// App infos.
  #[serde(default)]
  pub app_infos: Vec<AppInfo>,
  /// Page number.
  #[serde(default)]
  pub page_num: Option<i64>,
  /// Page size.
  #[serde(default)]
  pub page_size: Option<i64>,
  /// Total size.
  #[serde(default)]
  pub total_size: Option<i64>,
}

/// Response of `alipay.marketing.activity.shop.batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryShopBatchQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// Shop infos.
  #[serde(default)]
  pub shop_infos: Vec<ShopInfo>,
  /// Page number.
  #[serde(default)]
  pub page_num: Option<i64>,
  /// Page size.
  #[serde(default)]
  pub page_size: Option<i64>,
  /// Total size.
  #[serde(default)]
  pub total_size: Option<i64>,
}

/// Response of `alipay.marketing.activity.goods.batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryGoodsBatchQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// App item infos.
  #[serde(default)]
  pub app_item_infos: Vec<AppItemInfo>,
  /// Goods infos.
  #[serde(default)]
  pub goods_infos: Vec<GoodsInfo>,
  /// Page number.
  #[serde(default)]
  pub page_num: Option<i64>,
  /// Page size.
  #[serde(default)]
  pub page_size: Option<i64>,
  /// Total size.
  #[serde(default)]
  pub total_size: Option<i64>,
}

/// Response of `alipay.marketing.activity.user.batchqueryvoucher`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryUserBatchQueryVoucherResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// User voucher infos.
  #[serde(default)]
  pub user_voucher_infos: Vec<UserVoucherInfo>,
  /// Page number.
  #[serde(default)]
  pub page_num: Option<i64>,
  /// Page size.
  #[serde(default)]
  pub page_size: Option<i64>,
  /// Total size.
  #[serde(default)]
  pub total_size: Option<i64>,
}

/// Response of `alipay.marketing.activity.user.queryvoucher`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryUserQueryVoucherResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// User voucher base info.
  #[serde(default)]
  pub user_voucher_base_info: Option<UserVoucherBaseInfo>,
  /// Activity base info.
  #[serde(default)]
  pub activity_base_info: Option<ActivityBaseInfo>,
  /// Voucher send mode info.
  #[serde(default)]
  pub voucher_send_mode_info: Option<VoucherSendModeInfo>,
  /// Voucher use rule info.
  #[serde(default)]
  pub voucher_use_rule_info: Option<VoucherUseRuleInfo>,
  /// Voucher deduct info.
  #[serde(default)]
  pub voucher_deduct_info: Option<VoucherDeductInfo>,
  /// Voucher display pattern info.
  #[serde(default)]
  pub voucher_display_pattern_info: Option<VoucherDisplayPatternInfo>,
  /// Voucher customer guide info.
  #[serde(default)]
  pub voucher_customer_guide_info: Option<VoucherCustomerGuideInfo>,
}

/// Response of `alipay.marketing.activity.delivery.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityDeliveryCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Delivery id.
  #[serde(default)]
  pub delivery_id: Option<String>,
}

/// Response of `alipay.marketing.activity.delivery.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityDeliveryQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Delivery id.
  #[serde(default)]
  pub delivery_id: Option<String>,
  /// Delivery status.
  #[serde(default)]
  pub delivery_status: Option<String>,
  /// Delivery booth code.
  #[serde(default)]
  pub delivery_booth_code: Option<String>,
  /// Delivery error message.
  #[serde(default)]
  pub delivery_error_msg: Option<String>,
  /// Delivery base info.
  #[serde(default)]
  pub delivery_base_info: Option<DeliveryBaseInfo>,
  /// Delivery play config.
  #[serde(default)]
  pub delivery_play_config: Option<DeliveryPlayConfig>,
  /// Delivery target rule.
  #[serde(default)]
  pub delivery_target_rule: Option<DeliveryTargetRule>,
}

/// Response of `alipay.marketing.activity.delivery.stop`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityDeliveryStopResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Delivery id.
  #[serde(default)]
  pub delivery_id: Option<String>,
}

/// Activity base info shared by voucher activity models.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ActivityBaseInfo {
  /// Activity id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub activity_id: String,
  /// Activity name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub activity_name: String,
  /// Belong merchant info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub belong_merchant_info: Option<BelongMerchantInfo>,
  /// Code mode.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub code_mode: String,
  /// Activity operation status.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub activity_operation_status: String,
  /// Activity status.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub activity_status: String,
  /// Activity product type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub activity_product_type: String,
}

/// Belong merchant info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BelongMerchantInfo {
  /// Merchant id type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub merchant_id_type: String,
  /// Merchant id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub merchant_id: String,
}

/// Voucher send mode info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherSendModeInfo {
  /// Voucher send mode.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_send_mode: String,
  /// Voucher send rule info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_send_rule_info: Option<VoucherSendRuleInfo>,
  /// Voucher sale mode info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_sale_mode_info: Option<VoucherSaleModeInfo>,
  /// Voucher package mode info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_package_mode_info: Option<VoucherPackageModeInfo>,
}

/// Voucher send rule info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct VoucherSendRuleInfo {
  /// Quantity.
  #[serde(default)]
  pub quantity: i64,
  /// Max quantity per day.
  #[serde(default)]
  pub max_quantity_by_day: i64,
  /// Quantity limit per user.
  #[serde(default)]
  pub quantity_limit_per_user: i64,
  /// Quantity limit per user period type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub quantity_limit_per_user_period_type: String,
  /// Natural person limit.
  #[serde(default)]
  pub natural_person_limit: bool,
  /// Phone number limit.
  #[serde(default)]
  pub phone_number_limit: bool,
  /// Real name limit.
  #[serde(default)]
  pub real_name_limit: bool,
  /// Publish start time.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub publish_start_time: String,
  /// Publish end time.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub publish_end_time: String,
}

/// Voucher sale mode info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherSaleModeInfo {
  /// Sale amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub sale_amount: String,
  /// Refundable.
  #[serde(default)]
  pub refundable: bool,
  /// Overdue refundable.
  #[serde(default)]
  pub overdue_refundable: bool,
}

/// Voucher package mode info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherPackageModeInfo {
  /// Voucher package id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_package_id: String,
}

/// Voucher deduct info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherDeductInfo {
  /// Voucher type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_type: String,
  /// Fixed voucher info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub fix_voucher_info: Option<FixVoucherInfo>,
  /// Discount voucher info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub discount_voucher_info: Option<DiscountVoucherInfo>,
  /// Special voucher info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub special_voucher_info: Option<SpecialVoucherInfo>,
  /// Exchange voucher info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub exchange_voucher_info: Option<ExchangeVoucherInfo>,
}

/// Fixed-amount voucher info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FixVoucherInfo {
  /// Amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub amount: String,
  /// Floor amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub floor_amount: String,
}

/// Discount voucher info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscountVoucherInfo {
  /// Discount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub discount: String,
  /// Ceiling amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub ceiling_amount: String,
  /// Floor amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub floor_amount: String,
}

/// Special voucher info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SpecialVoucherInfo {
  /// Special amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub special_amount: String,
  /// Floor amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub floor_amount: String,
}

/// Exchange voucher info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExchangeVoucherInfo {
  /// Amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub amount: String,
  /// Floor amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub floor_amount: String,
  /// Biz type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub biz_type: String,
}

/// Voucher available scope info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherAvailableScopeInfo {
  /// Voucher available account info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_available_account_info: Option<VoucherAvailableAccountInfo>,
  /// Voucher available app info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_available_app_info: Option<VoucherAvailableAppInfo>,
  /// Voucher available geography scope info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_available_geography_scope_info: Option<VoucherAvailableGeographyScopeInfo>,
  /// Voucher available goods info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_available_goods_info: Option<VoucherAvailableGoodsInfo>,
}

/// Voucher available account info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherAvailableAccountInfo {
  /// Available pids.
  #[serde(default)]
  pub available_pids: Vec<String>,
  /// Available smids.
  #[serde(default)]
  pub available_smids: Vec<String>,
}

/// Voucher available app info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherAvailableAppInfo {
  /// Available app ids.
  #[serde(default)]
  pub available_app_ids: Vec<String>,
}

/// Voucher available geography scope info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherAvailableGeographyScopeInfo {
  /// Available geography scope type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub available_geography_scope_type: String,
  /// Available geography shop info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub available_geography_shop_info: Option<AvailableGeographyShopInfo>,
}

/// Available geography shop info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AvailableGeographyShopInfo {
  /// Available shop ids.
  #[serde(default)]
  pub available_shop_ids: Vec<String>,
}

/// Voucher available goods info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherAvailableGoodsInfo {
  /// Goods name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub goods_name: String,
  /// Goods description.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub goods_description: String,
  /// Origin amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub origin_amount: String,
  /// Available goods sku ids.
  #[serde(default)]
  pub available_goods_sku_ids: Vec<String>,
  /// Excluded goods sku ids.
  #[serde(default)]
  pub exclude_goods_sku_ids: Vec<String>,
}

/// Voucher use rule info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherUseRuleInfo {
  /// Voucher max use times.
  #[serde(default)]
  pub voucher_max_use_times: i64,
  /// Quantity limit per user.
  #[serde(default)]
  pub quantity_limit_per_user: i64,
  /// Quantity limit per user period type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub quantity_limit_per_user_period_type: String,
  /// Voucher use time info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_use_time_info: Option<VoucherUseTimeInfo>,
}

/// Voucher use time info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherUseTimeInfo {
  /// Period type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub period_type: String,
  /// Absolute period info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub absolute_period_info: Option<AbsolutePeriodInfo>,
  /// Relative period info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub relative_period_info: Option<RelativePeriodInfo>,
}

/// Absolute period info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AbsolutePeriodInfo {
  /// Valid begin time.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub valid_begin_time: String,
  /// Valid end time.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub valid_end_time: String,
  /// Time restrict info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_restrict_info: Option<TimeRestrictInfo>,
}

/// Time restrict info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TimeRestrictInfo {
  /// Usable period info.
  #[serde(default)]
  pub usable_period_info: Vec<UsablePeriodInfoItem>,
  /// Disable period info.
  #[serde(default)]
  pub disable_period_info: Vec<DisablePeriodInfoItem>,
}

/// Usable period info item.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsablePeriodInfoItem {
  /// Rule type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub rule_type: String,
  /// Week rule info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub week_rule_info: Option<WeekRuleInfo>,
}

/// Week rule info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WeekRuleInfo {
  /// Week day.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub week_day: String,
  /// Time range info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_range_info: Option<TimeRangeInfo>,
}

/// Time range info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TimeRangeInfo {
  /// Begin time.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub begin_time: String,
  /// End time info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub end_time_info: Option<EndTimeInfo>,
}

/// End time info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EndTimeInfo {
  /// End time type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub end_time_type: String,
  /// End time.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub end_time: String,
}

/// Disable period info item.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DisablePeriodInfoItem {
  /// Rule type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub rule_type: String,
  /// Date rule info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub date_rule_info: Option<DateRuleInfo>,
  /// Holiday rule info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub holiday_rule_info: Option<HolidayRuleInfo>,
}

/// Date rule info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DateRuleInfo {
  /// Date range info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub date_range_info: Option<DateRangeInfo>,
  /// Time range info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_range_info: Option<TimeRangeInfo>,
}

/// Date range info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DateRangeInfo {
  /// Begin date.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub begin_date: String,
  /// End date.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub end_date: String,
}

/// Holiday rule info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HolidayRuleInfo {
  /// Time range info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_range_info: Option<TimeRangeInfo>,
}

/// Relative period info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RelativePeriodInfo {
  /// Wait days after receive.
  #[serde(default)]
  pub wait_days_after_receive: i64,
  /// Valid days after receive.
  #[serde(default)]
  pub valid_days_after_receive: i64,
  /// Time restrict info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub time_restrict_info: Option<TimeRestrictInfo>,
}

/// Voucher display pattern info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherDisplayPatternInfo {
  /// Brand name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub brand_name: String,
  /// Brand logo URL.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub brand_logo_url: String,
  /// Voucher name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_name: String,
  /// Voucher description.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_description: String,
  /// Voucher image.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_image: String,
  /// Voucher image URL.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_image_url: String,
  /// Voucher detail images.
  #[serde(default)]
  pub voucher_detail_images: Vec<String>,
  /// Voucher detail image URLs.
  #[serde(default)]
  pub voucher_detail_image_urls: Vec<String>,
  /// Customer service mobile.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub customer_service_mobile: String,
  /// Customer service URL.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub customer_service_url: String,
}

/// Voucher customer guide info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherCustomerGuideInfo {
  /// Voucher use guide info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_use_guide_info: Option<VoucherUseGuideInfo>,
}

/// Voucher use guide info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherUseGuideInfo {
  /// Use guide mode.
  #[serde(default)]
  pub use_guide_mode: Vec<String>,
  /// Mini app use guide info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub mini_app_use_guide_info: Option<MiniAppUseGuideInfo>,
}

/// Mini app use guide info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MiniAppUseGuideInfo {
  /// Mini app URL.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub mini_app_url: String,
  /// Mini app service codes.
  #[serde(default)]
  pub mini_app_service_codes: Vec<String>,
}

/// Voucher budget supply info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherBudgetSupplyInfo {
  /// Budget type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub budget_type: String,
  /// Voucher recharge info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_recharge_info: Option<VoucherRechargeInfo>,
}

/// Voucher recharge info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherRechargeInfo {
  /// Recharge type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub recharge_type: String,
  /// Voucher balance recharge info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_balance_recharge_info: Option<VoucherBalanceRechargeInfo>,
}

/// Voucher balance recharge info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherBalanceRechargeInfo {
  /// Logon id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub logon_id: String,
  /// Partner id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub partner_id: String,
  /// Amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub amount: String,
}

/// Voucher inventory info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherInventoryInfo {
  /// Send count.
  #[serde(default)]
  pub send_count: i64,
  /// Use count.
  #[serde(default)]
  pub use_count: i64,
}

/// Voucher available scope result info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherAvailableScopeResultInfo {
  /// Voucher available geography scope result info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_available_geography_scope_result_info: Option<VoucherAvailableGeographyScopeResultInfo>,
}

/// Voucher available geography scope result info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherAvailableGeographyScopeResultInfo {
  /// Available geography shop result info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub available_geography_shop_result_info: Option<AvailableGeographyShopResultInfo>,
}

/// Available geography shop result info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AvailableGeographyShopResultInfo {
  /// Successfully available shop ids.
  #[serde(default)]
  pub success_available_shop_ids: Vec<String>,
  /// Failed available shop infos.
  #[serde(default)]
  pub fail_available_shop_infos: Vec<FailAvailableShopInfo>,
  /// Available geography all-shop result info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub available_geography_all_shop_result_info: Option<AvailableGeographyAllShopResultInfo>,
}

/// Failed available shop info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FailAvailableShopInfo {
  /// Shop id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub shop_id: String,
  /// Fail reasons.
  #[serde(default)]
  pub fail_reasons: Vec<String>,
  /// Fail message.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub fail_message: String,
}

/// Available geography all-shop result info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AvailableGeographyAllShopResultInfo {
  /// Successfully excluded shop ids.
  #[serde(default)]
  pub success_exclude_shop_ids: Vec<String>,
  /// Failed excluded shop infos.
  #[serde(default)]
  pub fail_exclude_shop_infos: Vec<FailExcludeShopInfo>,
}

/// Failed excluded shop info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FailExcludeShopInfo {
  /// Shop id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub shop_id: String,
  /// Real shop id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub real_shop_id: String,
  /// Fail reasons.
  #[serde(default)]
  pub fail_reasons: Vec<String>,
  /// Fail message.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub fail_message: String,
}

/// Failed voucher code detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FailVoucherCodeDetail {
  /// Voucher code.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_code: String,
  /// Error code.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub error_code: String,
  /// Error message.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub error_msg: String,
}

/// Voucher use detail result info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherUseDetailResultInfo {
  /// Voucher max un-used times.
  #[serde(default)]
  pub voucher_max_un_use_times: i64,
}

/// Activity lite info returned by batch query.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ActivityLiteInfo {
  /// Activity base info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub activity_base_info: Option<ActivityBaseInfo>,
  /// Voucher deduct info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_deduct_info: Option<VoucherDeductInfo>,
  /// Voucher display pattern info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_display_pattern_info: Option<VoucherDisplayPatternInfo>,
  /// Voucher available scope info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_available_scope_info: Option<VoucherAvailableScopeInfo>,
}

/// Activity consult result info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConsultResultInfo {
  /// Activity id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub activity_id: String,
  /// Consult result code.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub consult_result_code: String,
}

/// Activity available merchant info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantInfo {
  /// Merchant id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub merchant_id: String,
  /// Merchant id type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub merchant_id_type: String,
}

/// Activity available mini app info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppInfo {
  /// Mini app id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub mini_app_id: String,
}

/// Activity available shop info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ShopInfo {
  /// Shop id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub shop_id: String,
  /// Shop type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub shop_type: String,
  /// Shop name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub shop_name: String,
  /// Longitude.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub longitude: String,
  /// Latitude.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub latitude: String,
}

/// Activity available app item info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppItemInfo {
  /// Item id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub item_id: String,
  /// Item use type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub item_use_type: String,
  /// Out item id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub out_item_id: String,
  /// Mini app id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub mini_app_id: String,
}

/// Activity available goods info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GoodsInfo {
  /// Goods id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub goods_id: String,
  /// Goods use type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub goods_use_type: String,
}

/// User voucher info returned by batch query.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserVoucherInfo {
  /// User voucher base info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub user_voucher_base_info: Option<UserVoucherBaseInfo>,
  /// Activity base info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub activity_base_info: Option<ActivityBaseInfo>,
  /// Voucher send mode info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_send_mode_info: Option<VoucherSendModeInfo>,
  /// Voucher deduct info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_deduct_info: Option<VoucherDeductInfo>,
  /// Voucher display pattern info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_display_pattern_info: Option<VoucherDisplayPatternInfo>,
  /// Voucher available scope info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_available_scope_info: Option<VoucherAvailableScopeInfo>,
  /// Voucher customer guide info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub voucher_customer_guide_info: Option<VoucherCustomerGuideInfo>,
}

/// User voucher base info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserVoucherBaseInfo {
  /// Voucher id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_id: String,
  /// Voucher code.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_code: String,
  /// Voucher name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_name: String,
  /// Voucher status.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub voucher_status: String,
  /// Create time.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub create_time: String,
  /// Valid begin time.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub valid_begin_time: String,
  /// Valid end time.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub valid_end_time: String,
  /// Associate trade no.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub associate_trade_no: String,
  /// Voucher max use times.
  #[serde(default)]
  pub voucher_max_use_times: i64,
  /// Voucher used times.
  #[serde(default)]
  pub voucher_used_times: i64,
  /// Belong merchant id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub belong_merchant_id: String,
}

/// Delivery base info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliveryBaseInfo {
  /// Delivery name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub delivery_name: String,
  /// Delivery begin time.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub delivery_begin_time: String,
  /// Delivery end time.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub delivery_end_time: String,
}

/// Delivery play config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliveryPlayConfig {
  /// Delivery single-send config.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub delivery_single_send_config: Option<DeliverySingleSendConfig>,
  /// Delivery full-send config.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub delivery_full_send_config: Option<DeliveryFullSendConfig>,
}

/// Delivery single-send config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliverySingleSendConfig {
  /// Delivery content info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub delivery_content_info: Option<DeliveryContentInfo>,
}

/// Delivery full-send config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliveryFullSendConfig {
  /// Delivery floor amount.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub delivery_floor_amount: String,
  /// Delivery content info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub delivery_content_info: Option<DeliveryContentInfo>,
}

/// Delivery content info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliveryContentInfo {
  /// Delivery content type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub delivery_content_type: String,
  /// Delivery activity content.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub delivery_activity_content: Option<DeliveryActivityContent>,
  /// Delivery app content.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub delivery_app_content: Option<DeliveryAppContent>,
  /// Delivery display info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub delivery_display_info: Option<DeliveryDisplayInfo>,
}

/// Delivery activity content.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliveryActivityContent {
  /// Activity id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub activity_id: String,
}

/// Delivery app content.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliveryAppContent {
  /// Mini app id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub mini_app_id: String,
  /// Service code list.
  #[serde(default)]
  pub service_code_list: Vec<String>,
  /// Mini app delivery type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub mini_app_delivery_type: String,
}

/// Delivery display info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliveryDisplayInfo {
  /// Main title.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub main_title: String,
  /// Sub title.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub sub_title: String,
}

/// Delivery target rule.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliveryTargetRule {
  /// Delivery merchant rule.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub delivery_merchant_rule: Option<DeliveryMerchantRule>,
  /// Delivery city code rule.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub delivery_city_code_rule: Option<DeliveryCityCodeRule>,
  /// Delivery promo tags.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub delivery_promo_tags: String,
}

/// Delivery merchant rule.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliveryMerchantRule {
  /// Delivery merchant mode.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub delivery_merchant_mode: String,
  /// Delivery merchant infos.
  #[serde(default)]
  pub delivery_merchant_infos: Vec<DeliveryMerchantInfo>,
}

/// Delivery merchant info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliveryMerchantInfo {
  /// Merchant id type.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub merchant_id_type: String,
  /// Merchant id.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub merchant_id: String,
}

/// Delivery city code rule.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeliveryCityCodeRule {
  /// City codes.
  #[serde(default)]
  pub city_codes: Vec<String>,
  /// Whether all cities are included.
  #[serde(default)]
  pub all_city: bool,
}

// ============================================================================
// Legacy MAPI customs (报关 / 报关查询) request models
// ============================================================================

/// Request parameters of the legacy MAPI `alipay.acquire.customs` API.
///
/// The legacy MAPI endpoint signs flat form parameters with RSA (SHA-1)
/// instead of the JSON `biz_content` envelope used by openapi v2.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AcquireCustomsBiz {
  /// Alipay partner id (PID).
  pub partner: String,
  /// Merchant customs request number.
  pub out_request_no: String,
  /// Alipay trade number.
  pub trade_no: String,
  /// Merchant customs code.
  pub merchant_customs_code: String,
  /// Merchant customs name.
  pub merchant_customs_name: String,
  /// Declaration amount as a yuan string.
  pub amount: String,
  /// Customs place, e.g. `HANGZHOU_ZS`.
  pub customs_place: String,
  /// Buyer name (optional).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_name: Option<String>,
  /// Buyer id (optional).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_id: Option<String>,
  /// Buyer phone (optional).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_phone: Option<String>,
  /// Extra scalar parameters merged into the form request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Request parameters of the legacy MAPI `alipay.overseas.acquire.customs.query` API.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AcquireCustomsQueryBiz {
  /// Alipay partner id (PID).
  pub partner: String,
  /// Comma-separated merchant customs request numbers.
  pub out_request_nos: String,
  /// Extra scalar parameters merged into the form request.
  #[serde(flatten)]
  pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

// ============================================================================
// Face verification / certification / liveness (人脸核身 / 活体检测) models
// ============================================================================

/// Response of `datadigital.fincloud.generalsaas.face.verification.initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceVerificationInitializeResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
  /// Web URL.
  #[serde(default)]
  pub web_url: Option<String>,
}

/// Response of `datadigital.fincloud.generalsaas.face.verification.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceVerificationQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Certify state.
  #[serde(default)]
  pub certify_state: Option<String>,
  /// Score.
  #[serde(default)]
  pub score: Option<String>,
  /// Quality.
  #[serde(default)]
  pub quality: Option<String>,
  /// Alive photo.
  #[serde(default)]
  pub alive_photo: Option<String>,
  /// Attack flag.
  #[serde(default)]
  pub attack_flag: Option<String>,
}

/// Response of `datadigital.fincloud.generalsaas.face.certify.initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceCertifyInitializeResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
}

/// Response of `datadigital.fincloud.generalsaas.face.certify.verify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceCertifyVerifyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Certify URL.
  #[serde(default)]
  pub certify_url: Option<String>,
}

/// Response of `datadigital.fincloud.generalsaas.face.certify.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceCertifyQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Passed flag.
  #[serde(default)]
  pub passed: Option<String>,
}

/// Response of `datadigital.fincloud.generalsaas.face.source.certify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceSourceCertifyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Certify no.
  #[serde(default)]
  pub certify_no: Option<String>,
  /// Passed flag.
  #[serde(default)]
  pub passed: Option<String>,
  /// Score.
  #[serde(default)]
  pub score: Option<String>,
  /// Quality.
  #[serde(default)]
  pub quality: Option<String>,
  /// Mismatch reason.
  #[serde(default)]
  pub mismatch_reason: Option<String>,
}

/// Response of `datadigital.fincloud.generalsaas.face.check.initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceCheckInitializeResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
  /// Web URL.
  #[serde(default)]
  pub web_url: Option<String>,
}

/// Response of `datadigital.fincloud.generalsaas.face.check.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceCheckQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Certify state.
  #[serde(default)]
  pub certify_state: Option<String>,
  /// Quality.
  #[serde(default)]
  pub quality: Option<String>,
  /// Alive photo.
  #[serde(default)]
  pub alive_photo: Option<String>,
}

// ============================================================================
// OCR (文字识别) models
// ============================================================================

/// Response of `datadigital.fincloud.generalsaas.ocr.server.detect`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OcrServerDetectResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// OCR data.
  #[serde(default)]
  pub ocr_data: Option<String>,
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
}

/// Response of `datadigital.fincloud.generalsaas.ocr.mobile.initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OcrMobileInitializeResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
}

/// Response of `datadigital.fincloud.generalsaas.ocr.common.detect`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OcrCommonDetectResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
  /// OCR data.
  #[serde(default)]
  pub ocr_data: Option<String>,
}

// ============================================================================
// Smilepay (刷脸支付) models
// ============================================================================

/// Response of `zoloz.authentication.smilepay.initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZolozAuthenticationSmilepayInitializeResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Sub return code.
  #[serde(default)]
  pub ret_code_sub: Option<String>,
  /// Sub return message.
  #[serde(default)]
  pub ret_message_sub: Option<String>,
  /// Zim id.
  #[serde(default)]
  pub zim_id: Option<String>,
  /// Zim init client data.
  #[serde(default)]
  pub zim_init_client_data: Option<String>,
}

/// One user/tel pair in a smilepay ftoken query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UidTelPair {
  /// User id.
  #[serde(default)]
  pub user_id: String,
  /// Open id.
  #[serde(default)]
  pub open_id: String,
}

/// Response of `zoloz.authentication.customer.ftoken.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZolozAuthenticationCustomerFtokenQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Uid.
  #[serde(default)]
  pub uid: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
  /// Uid/tel pair list.
  #[serde(default)]
  pub uid_tel_pair_list: Vec<UidTelPair>,
  /// Age check result.
  #[serde(default)]
  pub age_check_result: Option<String>,
  /// Cert no.
  #[serde(default)]
  pub cert_no: Option<String>,
  /// Cert name.
  #[serde(default)]
  pub cert_name: Option<String>,
  /// Face id.
  #[serde(default)]
  pub face_id: Option<String>,
}

// ============================================================================
// Data & bills (数据 / 余额 / 账务明细 / 电子回单) models
// ============================================================================

/// Response of `alipay.data.bill.balance.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataBillBalanceQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Available amount.
  #[serde(default)]
  pub available_amount: Option<String>,
  /// Frozen amount.
  #[serde(default)]
  pub freeze_amount: Option<String>,
  /// Settle amount.
  #[serde(default)]
  pub settle_amount: Option<String>,
}

/// One account log entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountLogItem {
  /// Transaction date.
  #[serde(default)]
  pub trans_dt: String,
  /// Account log id.
  #[serde(default)]
  pub account_log_id: String,
  /// Alipay order no.
  #[serde(default)]
  pub alipay_order_no: String,
  /// Merchant order no.
  #[serde(default)]
  pub merchant_order_no: String,
  /// Transaction amount.
  #[serde(default)]
  pub trans_amount: String,
  /// Balance.
  #[serde(default)]
  pub balance: String,
  /// Type.
  #[serde(default)]
  pub r#type: String,
  /// Other account.
  #[serde(default)]
  pub other_account: String,
  /// Transaction memo.
  #[serde(default)]
  pub trans_memo: String,
  /// Direction.
  #[serde(default)]
  pub direction: String,
  /// Bill source.
  #[serde(default)]
  pub bill_source: String,
  /// Biz nos.
  #[serde(default)]
  pub biz_nos: String,
  /// Original biz no.
  #[serde(default)]
  pub biz_orig_no: String,
  /// Biz description.
  #[serde(default)]
  pub biz_desc: String,
  /// Merchant refund no.
  #[serde(default)]
  pub merchant_out_refund_no: String,
  /// Complement info.
  #[serde(default)]
  pub complement_info: String,
  /// Store name.
  #[serde(default)]
  pub store_name: String,
}

/// Response of `alipay.data.bill.accountlog.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataBillAccountLogQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Page no.
  #[serde(default)]
  pub page_no: Option<String>,
  /// Page size.
  #[serde(default)]
  pub page_size: Option<String>,
  /// Total size.
  #[serde(default)]
  pub total_size: Option<String>,
  /// Detail list.
  #[serde(default)]
  pub detail_list: Vec<AccountLogItem>,
}

/// Response of `alipay.data.bill.ereceipt.apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataBillEreceiptApplyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// File id.
  #[serde(default)]
  pub file_id: Option<String>,
}

/// Response of `alipay.data.bill.ereceipt.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataBillEreceiptQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
  /// Download URL.
  #[serde(default)]
  pub download_url: Option<String>,
  /// Error message.
  #[serde(default)]
  pub error_message: Option<String>,
}

// ============================================================================
// Ad (广告投放 / 转化 / 推广页) models
// ============================================================================

/// Response of `alipay.data.dataservice.ad.conversion.upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataServiceAdConversionUploadResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// One ad conversion datum.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdConversionData {
  /// Conversion type.
  #[serde(default)]
  pub conversion_type: String,
  /// Conversion type name.
  #[serde(default)]
  pub conversion_type_name: String,
  /// Conversion result.
  #[serde(default)]
  pub conversion_result: String,
}

/// One ad report data detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdReportDataDetail {
  /// Data id.
  #[serde(default)]
  pub data_id: String,
  /// Biz date.
  #[serde(default)]
  pub biz_date: String,
  /// Impressions.
  #[serde(default)]
  pub impression: i64,
  /// Clicks.
  #[serde(default)]
  pub click: i64,
  /// Cost in cents.
  #[serde(default)]
  pub cost: i64,
  /// Plan name.
  #[serde(default)]
  pub plan_name: String,
  /// Plan id.
  #[serde(default)]
  pub plan_id: String,
  /// Group id.
  #[serde(default)]
  pub group_id: String,
  /// Group name.
  #[serde(default)]
  pub group_name: String,
  /// Order id.
  #[serde(default)]
  pub order_id: String,
  /// Order name.
  #[serde(default)]
  pub order_name: String,
  /// Creative name.
  #[serde(default)]
  pub creative_name: String,
  /// Creative id.
  #[serde(default)]
  pub creative_id: String,
  /// Market target name.
  #[serde(default)]
  pub market_target_name: String,
  /// Scene name.
  #[serde(default)]
  pub scene_name: String,
  /// Principal alipay account.
  #[serde(default)]
  pub principal_alipay_account: String,
  /// Principal name.
  #[serde(default)]
  pub principal_name: String,
  /// Principal pid.
  #[serde(default)]
  pub principal_pid: String,
  /// Formatted cost.
  #[serde(default)]
  pub cost_format: String,
  /// CPM.
  #[serde(default)]
  pub cpm: String,
  /// Click rate.
  #[serde(default)]
  pub click_rate: String,
  /// CPC.
  #[serde(default)]
  pub cpc: String,
  /// Conversion result.
  #[serde(default)]
  pub conv_result: String,
  /// CVR.
  #[serde(default)]
  pub cvr: String,
  /// Average conversion cost.
  #[serde(default)]
  pub avg_conv_cost: String,
  /// Agent name.
  #[serde(default)]
  pub agent_name: String,
  /// Agent alipay account.
  #[serde(default)]
  pub agent_alipay_account: String,
  /// Main picture id.
  #[serde(default)]
  pub main_picture_id: String,
  /// Main picture name.
  #[serde(default)]
  pub main_picture_name: String,
  /// Main picture URL.
  #[serde(default)]
  pub main_picture_url: String,
  /// Main picture width.
  #[serde(default)]
  pub main_picture_width: String,
  /// Main picture height.
  #[serde(default)]
  pub main_picture_height: String,
  /// Main video id.
  #[serde(default)]
  pub main_video_id: String,
  /// Main video name.
  #[serde(default)]
  pub main_video_name: String,
  /// Main video URL.
  #[serde(default)]
  pub main_video_url: String,
  /// Main video width.
  #[serde(default)]
  pub main_video_width: i64,
  /// Main video height.
  #[serde(default)]
  pub main_video_height: i64,
  /// Main title id.
  #[serde(default)]
  pub main_title_id: String,
  /// Main title.
  #[serde(default)]
  pub main_title: String,
  /// Sub title id.
  #[serde(default)]
  pub sub_title_id: String,
  /// Sub title.
  #[serde(default)]
  pub sub_title: String,
  /// Action point id.
  #[serde(default)]
  pub action_point_id: String,
  /// Action point.
  #[serde(default)]
  pub action_point: String,
  /// Conversion data list.
  #[serde(default)]
  pub conversion_data_list: Vec<AdConversionData>,
}

/// Response of `alipay.data.dataservice.ad.reportdata.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataServiceAdReportdataQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Data list.
  #[serde(default)]
  pub data_list: Vec<AdReportDataDetail>,
  /// Total count.
  #[serde(default)]
  pub total: i64,
}

/// One promote page property.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PromotePageProperty {
  /// Property key.
  #[serde(default)]
  pub key: String,
  /// Property name.
  #[serde(default)]
  pub name: String,
  /// Property type.
  #[serde(default)]
  pub r#type: String,
  /// Property value.
  #[serde(default)]
  pub value: String,
}

/// One promote page detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PromotePageDetail {
  /// Promote page id.
  #[serde(default)]
  pub id: i64,
  /// Promote page type.
  #[serde(default)]
  pub r#type: String,
  /// Promote page name.
  #[serde(default)]
  pub name: String,
  /// Create time.
  #[serde(default)]
  pub gmt_create: String,
  /// Property list.
  #[serde(default)]
  pub property_list: Vec<PromotePageProperty>,
}

/// Response of `alipay.data.dataservice.ad.promotepage.batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataServiceAdPromotepageBatchqueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Page no.
  #[serde(default)]
  pub page_no: i64,
  /// Page size.
  #[serde(default)]
  pub page_size: i64,
  /// Total count.
  #[serde(default)]
  pub total: i64,
  /// List.
  #[serde(default)]
  pub list: Vec<PromotePageDetail>,
}

/// One promote page lead datum.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PromotePageData {
  /// Biz no.
  #[serde(default)]
  pub biz_no: String,
  /// Property list.
  #[serde(default)]
  pub property_list: Vec<PromotePageProperty>,
  /// Encrypted uid.
  #[serde(default)]
  pub encrypt_uid: String,
}

/// Response of `alipay.data.dataservice.ad.promotepage.download`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataServiceAdPromotepageDownloadResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Page no.
  #[serde(default)]
  pub page_no: i64,
  /// Page size.
  #[serde(default)]
  pub page_size: i64,
  /// Total count.
  #[serde(default)]
  pub total: i64,
  /// Conversion event id.
  #[serde(default)]
  pub conversion_id: Option<String>,
  /// Lead data list.
  #[serde(default)]
  pub list: Vec<PromotePageData>,
}

/// Response of `alipay.data.dataservice.xlight.task.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataServiceXlightTaskQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Task status (`FINISHED` / `UNFINISHED`).
  #[serde(default)]
  pub status: Option<String>,
  /// Finish time.
  #[serde(default)]
  pub finish_time: Option<String>,
  /// Suggested max reward amount in cents.
  #[serde(default)]
  pub task_reward_amount: Option<String>,
}

// ============================================================================
// Special fee rate (特殊费率) models
// ============================================================================

/// Response of `alipay.open.fee.adjust.apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenFeeAdjustApplyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

// ============================================================================
// Risk: consumer complaints & risk recognition (风控 / 投诉) models
// ============================================================================

/// Response of `alipay.security.risk.complaint.process.finish`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityRiskComplaintProcessFinishResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Whether the complaint was processed successfully.
  #[serde(default)]
  pub complaint_process_success: bool,
}

/// Response of `alipay.security.risk.complaint.file.upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityRiskComplaintFileUploadResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// File name.
  #[serde(default)]
  pub file_name: Option<String>,
  /// File key.
  #[serde(default)]
  pub file_key: Option<String>,
  /// File URL.
  #[serde(default)]
  pub file_url: Option<String>,
}

/// One trade related to a consumer complaint.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintTradeInfo {
  /// Id.
  #[serde(default)]
  pub id: i64,
  /// Complaint record id.
  #[serde(default)]
  pub complaint_record_id: i64,
  /// Alipay trade no.
  #[serde(default)]
  pub trade_no: String,
  /// Merchant order no.
  #[serde(default)]
  pub out_no: String,
  /// Trade time.
  #[serde(default)]
  pub gmt_trade: String,
  /// Refund time.
  #[serde(default)]
  pub gmt_refund: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Status description.
  #[serde(default)]
  pub status_description: String,
  /// Amount.
  #[serde(default)]
  pub amount: String,
}

/// Complaint detail shared by query and batch query responses.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplaintDetail {
  /// Complaint id.
  #[serde(default)]
  pub id: i64,
  /// Opposite pid.
  #[serde(default)]
  pub opposite_pid: String,
  /// Opposite name.
  #[serde(default)]
  pub opposite_name: String,
  /// Complain amount.
  #[serde(default)]
  pub complain_amount: String,
  /// Contact.
  #[serde(default)]
  pub contact: String,
  /// Complaint time.
  #[serde(default)]
  pub gmt_complain: String,
  /// Process time.
  #[serde(default)]
  pub gmt_process: String,
  /// Overdue time.
  #[serde(default)]
  pub gmt_overdue: String,
  /// Complaint content.
  #[serde(default)]
  pub complain_content: String,
  /// Alipay trade no.
  #[serde(default)]
  pub trade_no: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Status description.
  #[serde(default)]
  pub status_description: String,
  /// Process code.
  #[serde(default)]
  pub process_code: String,
  /// Process message.
  #[serde(default)]
  pub process_message: String,
  /// Process remark.
  #[serde(default)]
  pub process_remark: String,
  /// Process image URL list.
  #[serde(default)]
  pub process_img_url_list: Vec<String>,
  /// Risk finish time.
  #[serde(default)]
  pub gmt_risk_finish_time: String,
  /// Complaint trade info list.
  #[serde(default)]
  pub complaint_trade_info_list: Vec<ComplaintTradeInfo>,
  /// Task id.
  #[serde(default)]
  pub task_id: String,
}

/// Response of `alipay.security.risk.complaint.info.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityRiskComplaintInfoQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Complaint detail.
  #[serde(flatten)]
  pub detail: ComplaintDetail,
}

/// Response of `alipay.security.risk.complaint.info.batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityRiskComplaintInfoBatchqueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Total size.
  #[serde(default)]
  pub total_size: i64,
  /// Current page.
  #[serde(default)]
  pub current_page: i64,
  /// Page size.
  #[serde(default)]
  pub page_size: i64,
  /// Complaint list.
  #[serde(default)]
  pub complaint_list: Vec<ComplaintDetail>,
}

/// One risk query result.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RiskQueryResult {
  /// Risk type.
  #[serde(default)]
  pub risk_type: String,
  /// Risk value.
  #[serde(default)]
  pub risk_value: String,
  /// Risk description.
  #[serde(default)]
  pub risk_desc: String,
  /// Info code.
  #[serde(default)]
  pub info_code: String,
}

/// Response of `alipay.security.risk.marketing.awarding.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityRiskMarketingAwardingQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Risk result list.
  #[serde(default)]
  pub risk_result: Vec<RiskQueryResult>,
}

/// Response of `alipay.security.risk.marketing.purchase.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityRiskMarketingPurchaseQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Risk result list.
  #[serde(default)]
  pub risk_result: Vec<RiskQueryResult>,
}

/// Response of `alipay.security.risk.industry.scalper.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityRiskIndustryScalperQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Risk result list.
  #[serde(default)]
  pub risk_result: Vec<RiskQueryResult>,
}

/// Response of `alipay.security.risk.industry.farming.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityRiskIndustryFarmingQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Risk result list.
  #[serde(default)]
  pub risk_result: Vec<RiskQueryResult>,
}

/// Response of `alipay.security.risk.industry.nsf.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityRiskIndustryNsfQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Risk result list.
  #[serde(default)]
  pub risk_result: Vec<RiskQueryResult>,
}

/// One sub check label of a content risk detection.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubCheckLabel {
  /// Hit strategy.
  #[serde(default)]
  pub hit_strategy: i64,
  /// Sub label.
  #[serde(default)]
  pub sub_label: String,
  /// Rate.
  #[serde(default)]
  pub rate: String,
}

/// Content risk detection labels.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DetectCheckLabel {
  /// Label.
  #[serde(default)]
  pub label: String,
  /// Rate.
  #[serde(default)]
  pub rate: String,
  /// Sub check labels.
  #[serde(default)]
  pub sub_check_labels: Vec<SubCheckLabel>,
}

/// Response of `alipay.security.risk.content.sync.detect`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityRiskContentSyncDetectResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Request id.
  #[serde(default)]
  pub request_id: Option<String>,
  /// Result code.
  #[serde(default)]
  pub result_code: Option<String>,
  /// Result message.
  #[serde(default)]
  pub result_msg: Option<String>,
  /// Suggestion (`pass` / `block` / `review`).
  #[serde(default)]
  pub suggestion: Option<String>,
  /// Whether metered.
  #[serde(default)]
  pub is_meter: bool,
  /// Meter products.
  #[serde(default)]
  pub meter_products: Option<String>,
  /// Whether synchronous.
  #[serde(default)]
  pub is_sync: bool,
  /// Detection check labels.
  #[serde(default)]
  pub detect_check_labels: Option<DetectCheckLabel>,
}

// ============================================================================
// Commerce (交通 NFC / 航司电话订票 / 游戏营销权益) models
// ============================================================================

/// Response of `alipay.commerce.transport.nfccard.send`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommerceTransportNfccardSendResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.commerce.air.callcenter.trade.apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommerceAirCallcenterTradeApplyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.commerce.operation.gamemarketing.benefit.apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommerceBenefitApplyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Applied voucher code list.
  #[serde(default)]
  pub apply_voucher_code_list: Option<String>,
}

/// Response of `alipay.commerce.operation.gamemarketing.benefit.verify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommerceBenefitVerifyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Whether the voucher was verified.
  #[serde(default)]
  pub voucher_verify_status: bool,
}

// ============================================================================
// Ant merchant shop (蚂蚁店铺) models
// ============================================================================

/// Business address of a shop.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusinessAddress {
  /// City code.
  #[serde(default)]
  pub city_code: String,
  /// District code.
  #[serde(default)]
  pub district_code: String,
  /// Address.
  #[serde(default)]
  pub address: String,
  /// Province code.
  #[serde(default)]
  pub province_code: String,
  /// Poiid.
  #[serde(default)]
  pub poiid: String,
  /// Longitude.
  #[serde(default)]
  pub longitude: String,
  /// Latitude.
  #[serde(default)]
  pub latitude: String,
  /// Address type.
  #[serde(default)]
  pub r#type: String,
}

/// Business hours of a shop.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BusinessTime {
  /// Week day.
  #[serde(default)]
  pub week_day: i64,
  /// Open time.
  #[serde(default)]
  pub open_time: String,
  /// Close time.
  #[serde(default)]
  pub close_time: String,
}

/// One shop info in a page query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntShopInfo {
  /// Shop id.
  #[serde(default)]
  pub shop_id: String,
  /// Business address.
  #[serde(default)]
  pub business_address: Option<BusinessAddress>,
  /// Shop category.
  #[serde(default)]
  pub shop_category: String,
  /// New shop category.
  #[serde(default)]
  pub new_shop_category: String,
  /// Store id.
  #[serde(default)]
  pub store_id: String,
  /// Shop type.
  #[serde(default)]
  pub shop_type: String,
  /// Shop name.
  #[serde(default)]
  pub shop_name: String,
  /// Contact phone.
  #[serde(default)]
  pub contact_phone: String,
  /// Contact mobile.
  #[serde(default)]
  pub contact_mobile: String,
  /// Business time.
  #[serde(default)]
  pub business_time: Vec<BusinessTime>,
  /// Shop status.
  #[serde(default)]
  pub shop_status: String,
  /// Shop info status.
  #[serde(default)]
  pub shop_info_status: String,
}

/// One MCC info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MccInfo {
  /// Level 1 MCC.
  #[serde(default)]
  pub mcc_level_1: String,
  /// Level 1 MCC name.
  #[serde(default)]
  pub mcc_level_1_name: String,
  /// Level 2 MCC.
  #[serde(default)]
  pub mcc_level_2: String,
  /// Level 2 MCC name.
  #[serde(default)]
  pub mcc_level_2_name: String,
  /// Whether special.
  #[serde(default)]
  pub is_special: bool,
  /// Whether special qualification required.
  #[serde(default)]
  pub special_qual_required: bool,
  /// MCC requirements.
  #[serde(default)]
  pub mcc_requirements: String,
}

/// Response of `ant.merchant.expand.shop.modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantShopModifyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
}

/// Response of `ant.merchant.expand.shop.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantShopCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
}

/// Response of `ant.merchant.expand.shop.consult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantShopConsultResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Whether account audit is required.
  #[serde(default)]
  pub account_audit: bool,
  /// Whether risk audit is required.
  #[serde(default)]
  pub risk_audit: bool,
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
}

/// Response of `ant.merchant.expand.order.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantOrderQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// IP role ids.
  #[serde(default)]
  pub ip_role_id: Vec<String>,
  /// Merchant name.
  #[serde(default)]
  pub merchant_name: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Apply time.
  #[serde(default)]
  pub apply_time: String,
  /// Ext info.
  #[serde(default)]
  pub ext_info: String,
}

/// Response of `ant.merchant.expand.shop.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantShopQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Shop id.
  #[serde(default)]
  pub shop_id: Option<String>,
  /// Business address.
  #[serde(default)]
  pub business_address: Option<BusinessAddress>,
  /// Shop category.
  #[serde(default)]
  pub shop_category: Option<String>,
  /// Store id.
  #[serde(default)]
  pub store_id: Option<String>,
  /// Shop type.
  #[serde(default)]
  pub shop_type: Option<String>,
  /// IP role id.
  #[serde(default)]
  pub ip_role_id: Option<String>,
  /// Shop name.
  #[serde(default)]
  pub shop_name: Option<String>,
  /// Contact phone.
  #[serde(default)]
  pub contact_phone: Option<String>,
  /// Contact mobile.
  #[serde(default)]
  pub contact_mobile: Option<String>,
  /// Cert no.
  #[serde(default)]
  pub cert_no: Option<String>,
  /// Outdoor images.
  #[serde(default)]
  pub out_door_images: Vec<String>,
  /// Qualifications (raw JSON).
  #[serde(default)]
  pub qualifications: Vec<serde_json::Value>,
  /// Cert type.
  #[serde(default)]
  pub cert_type: Option<String>,
  /// Cert name.
  #[serde(default)]
  pub cert_name: Option<String>,
  /// Cert image.
  #[serde(default)]
  pub cert_image: Option<String>,
  /// Legal name.
  #[serde(default)]
  pub legal_name: Option<String>,
  /// Legal cert no.
  #[serde(default)]
  pub legal_cert_no: Option<String>,
  /// License auth letter image.
  #[serde(default)]
  pub license_auth_letter_image: Option<String>,
  /// Settlement alipay logon id.
  #[serde(default)]
  pub settle_alipay_logon_id: Option<String>,
  /// Ext infos (raw JSON).
  #[serde(default)]
  pub ext_infos: Vec<serde_json::Value>,
  /// Business time.
  #[serde(default)]
  pub business_time: Vec<BusinessTime>,
  /// Contact infos (raw JSON).
  #[serde(default)]
  pub contact_infos: Vec<serde_json::Value>,
  /// Memo.
  #[serde(default)]
  pub memo: Option<String>,
  /// Brand id.
  #[serde(default)]
  pub brand_id: Option<String>,
  /// Scene.
  #[serde(default)]
  pub scene: Option<String>,
  /// New shop category.
  #[serde(default)]
  pub new_shop_category: Option<String>,
}

/// Response of `ant.merchant.expand.shop.page.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantShopPageQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Shop infos.
  #[serde(default)]
  pub shop_infos: Vec<AntShopInfo>,
  /// Total pages.
  #[serde(default)]
  pub total_pages: i64,
  /// Alipay poiid.
  #[serde(default)]
  pub alipay_poiid: Option<String>,
}

/// Response of `ant.merchant.expand.shop.close`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantShopCloseResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `ant.merchant.expand.indirect.image.upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantExpandIndirectImageUploadResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Image id.
  #[serde(default)]
  pub image_id: Option<String>,
}

/// Response of `ant.merchant.expand.mcc.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantExpandMccQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// MCC info list.
  #[serde(default)]
  pub mcc_info_list: Vec<MccInfo>,
}

/// Response of `ant.merchant.expand.shop.receiptaccount.save`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantExpandShopReceiptAccountSaveResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

// ============================================================================
// Koubei (口碑) models
// ============================================================================

/// One discount detail in an aggregate consult response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiscountDetailInfo {
  /// Id.
  #[serde(default)]
  pub id: String,
  /// Name.
  #[serde(default)]
  pub name: String,
  /// Type.
  #[serde(default)]
  pub r#type: String,
  /// Amount.
  #[serde(default)]
  pub amount: String,
}

/// Response of `koubei.trade.order.aggregate.consult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiTradeOrderAggregateConsultResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Out order no.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Order no.
  #[serde(default)]
  pub order_no: Option<String>,
  /// Trade no.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Buyer id.
  #[serde(default)]
  pub buyer_id: Option<String>,
  /// Buyer id type.
  #[serde(default)]
  pub buyer_id_type: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Receipt amount.
  #[serde(default)]
  pub receipt_amount: Option<String>,
  /// Buyer pay amount.
  #[serde(default)]
  pub buyer_pay_amount: Option<String>,
  /// Merchant discount amount.
  #[serde(default)]
  pub merchant_discount_amount: Option<String>,
  /// Platform discount amount.
  #[serde(default)]
  pub platform_discount_amount: Option<String>,
  /// Discount detail list.
  #[serde(default)]
  pub discount_detail_list: Vec<DiscountDetailInfo>,
  /// Order status.
  #[serde(default)]
  pub order_status: Option<String>,
  /// Pay channel.
  #[serde(default)]
  pub pay_channel: Option<String>,
  /// Create time.
  #[serde(default)]
  pub create_time: Option<String>,
  /// Payment time.
  #[serde(default)]
  pub gmt_payment_time: Option<String>,
}

/// Response of `koubei.trade.order.precreate`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiTradeOrderPrecreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Order no.
  #[serde(default)]
  pub order_no: Option<String>,
  /// QR code.
  #[serde(default)]
  pub qr_code: Option<String>,
}

/// Response of `koubei.trade.itemorder.buy`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiTradeItemorderBuyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Order no.
  #[serde(default)]
  pub order_no: Option<String>,
  /// Trade no.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Cashier order id.
  #[serde(default)]
  pub cashier_order_id: Option<String>,
}

/// M-card detail of a koubei order consult response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiMCardDetail {
  /// Name.
  #[serde(default)]
  pub name: String,
  /// Available amount.
  #[serde(default)]
  pub available_amount: String,
  /// Pay amount.
  #[serde(default)]
  pub pay_amount: String,
}

/// Discount detail of a koubei order consult response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiDiscountDetail {
  /// Id.
  #[serde(default)]
  pub id: String,
  /// Discount descriptions.
  #[serde(default)]
  pub discount_desc: Vec<String>,
  /// Discount type.
  #[serde(default)]
  pub discount_type: String,
  /// Is hit.
  #[serde(default)]
  pub is_hit: String,
  /// Is purchased.
  #[serde(default)]
  pub is_purchased: String,
  /// Name.
  #[serde(default)]
  pub name: String,
  /// Discount amount.
  #[serde(default)]
  pub discount_amount: String,
}

/// Response of `koubei.trade.order.consult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiTradeOrderConsultResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Buyer pay amount.
  #[serde(default)]
  pub buyer_pay_amount: Option<String>,
  /// Request id.
  #[serde(default)]
  pub request_id: Option<String>,
  /// M-card detail.
  #[serde(default)]
  pub m_card_detail: Option<KoubeiMCardDetail>,
  /// Discount detail.
  #[serde(default)]
  pub discount_detail: Option<KoubeiDiscountDetail>,
}

/// Response of `koubei.trade.itemorder.refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiTradeItemorderRefundResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Order no.
  #[serde(default)]
  pub order_no: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Real refund amount.
  #[serde(default)]
  pub real_refund_amount: Option<String>,
}

/// One item order in a koubei item order query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiItemOrder {
  /// Item order no.
  #[serde(default)]
  pub item_order_no: String,
  /// Sku id.
  #[serde(default)]
  pub sku_id: String,
  /// Quantity.
  #[serde(default)]
  pub quantity: i64,
  /// Price.
  #[serde(default)]
  pub price: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Merchant fund.
  #[serde(default)]
  pub merchant_fund: String,
  /// Platform fund.
  #[serde(default)]
  pub platform_fund: String,
  /// Ext info.
  #[serde(default)]
  pub ext_info: String,
}

/// Response of `koubei.trade.itemorder.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiTradeItemorderQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Order no.
  #[serde(default)]
  pub order_no: Option<String>,
  /// Out order no.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Partner id.
  #[serde(default)]
  pub partner_id: Option<String>,
  /// Trade no.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
  /// Buyer id.
  #[serde(default)]
  pub buyer_id: Option<String>,
  /// Biz product.
  #[serde(default)]
  pub biz_product: Option<String>,
  /// Create time.
  #[serde(default)]
  pub gmt_create: Option<String>,
  /// Seller id.
  #[serde(default)]
  pub seller_id: Option<String>,
  /// Payment time.
  #[serde(default)]
  pub gmt_payment: Option<String>,
  /// Modified time.
  #[serde(default)]
  pub gmt_modified: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Real pay amount.
  #[serde(default)]
  pub real_pay_amount: Option<String>,
  /// Discount amount.
  #[serde(default)]
  pub discount_amount: Option<String>,
  /// Deliver seller real amount.
  #[serde(default)]
  pub deliver_seller_real_amount: Option<String>,
  /// Item order list.
  #[serde(default)]
  pub item_order_vo: Vec<KoubeiItemOrder>,
}

/// Response of `koubei.trade.ticket.ticketcode.send`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiTradeTicketTicketcodeSendResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Request id.
  #[serde(default)]
  pub request_id: Option<String>,
  /// Biz code.
  #[serde(default)]
  pub biz_code: Option<String>,
}

/// Response of `koubei.trade.ticket.ticketcode.delay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiTradeTicketTicketcodeDelayResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Request id.
  #[serde(default)]
  pub request_id: Option<String>,
  /// Biz code.
  #[serde(default)]
  pub biz_code: Option<String>,
}

/// One ticket transaction info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TicketTransInfo {
  /// Ticket transaction id.
  #[serde(default)]
  pub ticket_trans_id: String,
  /// Ticket transaction type.
  #[serde(default)]
  pub ticket_trans_type: String,
  /// Create time.
  #[serde(default)]
  pub create_time: String,
  /// Last modify time.
  #[serde(default)]
  pub last_modify_time: String,
  /// Quantity.
  #[serde(default)]
  pub quantity: String,
}

/// Response of `koubei.trade.ticket.ticketcode.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiTradeTicketTicketcodeQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Ticket code.
  #[serde(default)]
  pub ticket_code: Option<String>,
  /// Ticket status.
  #[serde(default)]
  pub ticket_status: Option<String>,
  /// Ticket status description.
  #[serde(default)]
  pub ticket_status_desc: Option<String>,
  /// Item name.
  #[serde(default)]
  pub item_name: Option<String>,
  /// Item id.
  #[serde(default)]
  pub item_id: Option<String>,
  /// Original price.
  #[serde(default)]
  pub original_price: Option<String>,
  /// Current price.
  #[serde(default)]
  pub current_price: Option<String>,
  /// Effect date.
  #[serde(default)]
  pub effect_date: Option<String>,
  /// Expire date.
  #[serde(default)]
  pub expire_date: Option<String>,
  /// Voucher id.
  #[serde(default)]
  pub voucher_id: Option<String>,
  /// Order no.
  #[serde(default)]
  pub order_no: Option<String>,
  /// Available quantity.
  #[serde(default)]
  pub available_quantity: Option<String>,
  /// Total quantity.
  #[serde(default)]
  pub total_quantity: Option<String>,
  /// Item alias.
  #[serde(default)]
  pub item_alias: Option<String>,
  /// Time cards.
  #[serde(default)]
  pub time_cards: Option<String>,
  /// Ticket transaction info list.
  #[serde(default)]
  pub ticket_trans_info_list: Vec<TicketTransInfo>,
}

/// Response of `koubei.trade.ticket.ticketcode.cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KoubeiTradeTicketTicketcodeCancelResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Request id.
  #[serde(default)]
  pub request_id: Option<String>,
  /// Biz code.
  #[serde(default)]
  pub biz_code: Option<String>,
}

// ============================================================================
// Qipan (棋盘密云: crowds, tags, analysis) models
// ============================================================================

/// Response of `alipay.merchant.qipan.crowd.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantQipanCrowdCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Crowd code.
  #[serde(default)]
  pub crowd_code: Option<String>,
}

/// Response of `alipay.merchant.qipan.crowduser.add`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantQipanCrowdUserAddResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.merchant.qipan.crowduser.delete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantQipanCrowdUserDeleteResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// One operation tag item.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OperationTagItem {
  /// Tag code.
  #[serde(default)]
  pub tag_code: String,
  /// Tag name.
  #[serde(default)]
  pub tag_name: String,
  /// Tag description.
  #[serde(default)]
  pub tag_desc: String,
}

/// Response of `alipay.marketing.qipan.tagbase.batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanTagBaseBatchQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Operation tag list.
  #[serde(default)]
  pub operation_tag_list: Vec<OperationTagItem>,
}

/// One selectable option.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanOption {
  /// Id.
  #[serde(default)]
  pub id: i64,
  /// Value.
  #[serde(default)]
  pub value: String,
  /// Text.
  #[serde(default)]
  pub text: String,
  /// Description.
  #[serde(default)]
  pub desc: String,
  /// Parent id.
  #[serde(default)]
  pub parent_id: String,
  /// Parent value.
  #[serde(default)]
  pub parent_value: String,
}

/// One operation option item.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OperationOptionItem {
  /// Option code.
  #[serde(default)]
  pub option_code: String,
  /// Option name.
  #[serde(default)]
  pub option_name: String,
  /// Option data type.
  #[serde(default)]
  pub option_data_type: String,
  /// Option list.
  #[serde(default)]
  pub option_list: Vec<QipanOption>,
}

/// Operation tag detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OperationTag {
  /// Tag code.
  #[serde(default)]
  pub tag_code: String,
  /// Tag name.
  #[serde(default)]
  pub tag_name: String,
  /// Tag description.
  #[serde(default)]
  pub tag_desc: String,
  /// Operation option list.
  #[serde(default)]
  pub operation_option_list: Vec<OperationOptionItem>,
}

/// Response of `alipay.marketing.qipan.tag.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanTagQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Operation tag.
  #[serde(default)]
  pub operation_tag: Option<OperationTag>,
}

/// Response of `alipay.marketing.qipan.crowdoperation.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanCrowdOperationCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Crowd code.
  #[serde(default)]
  pub crowd_code: Option<String>,
}

/// One tag option child.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanTagOptionChild {
  /// Text.
  #[serde(default)]
  pub text: String,
  /// Value.
  #[serde(default)]
  pub value: String,
}

/// One tag option.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanTagOption {
  /// Text.
  #[serde(default)]
  pub text: String,
  /// Value.
  #[serde(default)]
  pub value: String,
  /// Children.
  #[serde(default)]
  pub children: Vec<QipanTagOptionChild>,
}

/// One category tag option.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CategoryTagOption {
  /// Category id.
  #[serde(default)]
  pub tag_option_category_id: i64,
  /// Category name.
  #[serde(default)]
  pub tag_option_category_name: String,
  /// Tag option list.
  #[serde(default)]
  pub tag_option_list: Vec<QipanTagOption>,
}

/// One select tag.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SelectTag {
  /// Tag id.
  #[serde(default)]
  pub tag_id: i64,
  /// Tag name.
  #[serde(default)]
  pub tag_name: String,
  /// Category tag option list.
  #[serde(default)]
  pub category_tag_option_list: Vec<CategoryTagOption>,
}

/// Response of `alipay.marketing.qipan.crowdtag.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanCrowdTagQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Select tag list.
  #[serde(default)]
  pub select_tag_list: Vec<SelectTag>,
}

/// Response of `alipay.marketing.qipan.crowdwithtag.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanCrowdWithTagCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Crowd id.
  #[serde(default)]
  pub crowd_id: Option<String>,
}

/// Response of `alipay.marketing.qipan.crowdwithtag.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanCrowdWithTagQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Count range.
  #[serde(default)]
  pub count_range: Option<String>,
}

/// One crowd entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanCrowd {
  /// Crowd code.
  #[serde(default)]
  pub crowd_code: String,
  /// Crowd name.
  #[serde(default)]
  pub crowd_name: String,
  /// Crowd description.
  #[serde(default)]
  pub crowd_desc: String,
  /// External crowd code.
  #[serde(default)]
  pub external_crowd_code: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Processable.
  #[serde(default)]
  pub processable: bool,
  /// Apply channel list.
  #[serde(default)]
  pub apply_channel_list: Vec<String>,
  /// Crowd size.
  #[serde(default)]
  pub crowd_size: String,
  /// Hidden.
  #[serde(default)]
  pub hidden: bool,
}

/// Response of `alipay.merchant.qipan.crowd.batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanCrowdBatchQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Total number.
  #[serde(default)]
  pub total_number: Option<String>,
  /// Crowd list.
  #[serde(default)]
  pub crowd_list: Vec<QipanCrowd>,
}

/// Response of `alipay.merchant.qipan.crowd.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanCrowdQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Crowd info.
  #[serde(default)]
  pub crowd_info: Option<QipanCrowd>,
}

/// Response of `alipay.merchant.qipan.crowd.modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanCrowdModifyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// One board index item.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanIndex {
  /// Index key.
  #[serde(default)]
  pub index_key: String,
  /// Index name.
  #[serde(default)]
  pub index_name: String,
  /// Index description.
  #[serde(default)]
  pub index_desc: String,
  /// Index value.
  #[serde(default)]
  pub index_value: String,
  /// Report date.
  #[serde(default)]
  pub report_date: String,
}

/// Response of `alipay.merchant.qipan.board.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanBoardQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Index list.
  #[serde(default)]
  pub index_list: Vec<QipanIndex>,
}

/// One portrait data item.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanDataItem {
  /// Value.
  #[serde(default)]
  pub value: String,
  /// Num.
  #[serde(default)]
  pub num: String,
}

/// One portrait data entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanPortraitData {
  /// Portrait key.
  #[serde(default)]
  pub portrait_key: String,
  /// Portrait name.
  #[serde(default)]
  pub portrait_name: String,
  /// Portrait description.
  #[serde(default)]
  pub portrait_desc: String,
  /// Coverage.
  #[serde(default)]
  pub coverage: String,
  /// Report date.
  #[serde(default)]
  pub report_date: String,
  /// Data list.
  #[serde(default)]
  pub data_list: Vec<QipanDataItem>,
}

/// Response of `alipay.merchant.qipan.insight.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanInsightQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Portrait data list.
  #[serde(default)]
  pub portrait_data_list: Vec<QipanPortraitData>,
}

/// One multi data entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanMultiData {
  /// Object type.
  #[serde(default)]
  pub object_type: String,
  /// Object id.
  #[serde(default)]
  pub object_id: String,
  /// Object name.
  #[serde(default)]
  pub object_name: String,
  /// Feature key.
  #[serde(default)]
  pub feature_key: String,
  /// User count.
  #[serde(default)]
  pub user_cnt: String,
  /// User ratio.
  #[serde(default)]
  pub user_ratio: String,
  /// Average num.
  #[serde(default)]
  pub avg_num: String,
}

/// Response of `alipay.merchant.qipan.behavior.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanBehaviorQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Multi data list.
  #[serde(default)]
  pub multi_data_list: Vec<QipanMultiData>,
}

/// One index trend result.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanIndexTrendResult {
  /// Index key.
  #[serde(default)]
  pub index_key: String,
  /// Index name.
  #[serde(default)]
  pub index_name: String,
  /// Index description.
  #[serde(default)]
  pub index_desc: String,
  /// Index value.
  #[serde(default)]
  pub index_value: String,
  /// Report date.
  #[serde(default)]
  pub report_date: String,
  /// Start date.
  #[serde(default)]
  pub start_date: String,
  /// End date.
  #[serde(default)]
  pub end_date: String,
}

/// Response of `alipay.merchant.qipan.trend.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanTrendQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Index trend results.
  #[serde(default)]
  pub index_trend_results: Vec<QipanIndexTrendResult>,
}

/// One city entry in an insight city response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanCity {
  /// Portrait value.
  #[serde(default)]
  pub portrait_value: String,
  /// Area code.
  #[serde(default)]
  pub area_code: String,
  /// Num.
  #[serde(default)]
  pub num: i64,
}

/// One city group in an insight city response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanCityData {
  /// Portrait value.
  #[serde(default)]
  pub portrait_value: String,
  /// Num.
  #[serde(default)]
  pub num: i64,
  /// Area code.
  #[serde(default)]
  pub area_code: String,
  /// City list.
  #[serde(default)]
  pub city_list: Vec<QipanCity>,
}

/// Response of `alipay.merchant.qipan.insightcity.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanInsightCityQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Portrait key.
  #[serde(default)]
  pub portrait_key: Option<String>,
  /// Portrait name.
  #[serde(default)]
  pub portrait_name: Option<String>,
  /// Portrait description.
  #[serde(default)]
  pub portrait_desc: Option<String>,
  /// Coverage.
  #[serde(default)]
  pub coverage: Option<String>,
  /// Report date.
  #[serde(default)]
  pub report_date: Option<String>,
  /// Data list.
  #[serde(default)]
  pub data_list: Vec<QipanCityData>,
}

/// One file part for a multipart openapi v2 upload request.
#[derive(Debug, Clone)]
pub struct AlipayUploadFile {
  /// Form field name (e.g. `file_content`, `image_content`, `attachment`).
  pub field: String,
  /// File name sent in the `Content-Disposition` header.
  pub file_name: String,
  /// Raw file bytes.
  pub content: Vec<u8>,
}

impl AlipayUploadFile {
  /// Create a file part.
  pub fn new(field: impl Into<String>, file_name: impl Into<String>, content: impl Into<Vec<u8>>) -> Self {
    Self {
      field: field.into(),
      file_name: file_name.into(),
      content: content.into(),
    }
  }
}

// ============================================================================
// Third-party app dev (第三方应用开发) models
// ============================================================================

/// One API sensitive field entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAppApiField {
  /// API name.
  #[serde(default)]
  pub api_name: String,
  /// Field name.
  #[serde(default)]
  pub field_name: String,
  /// Package code.
  #[serde(default)]
  pub package_code: String,
}

/// Response of `alipay.open.app.api.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAppApiQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// APIs.
  #[serde(default)]
  pub apis: Vec<OpenAppApiField>,
}

/// Response of `alipay.open.app.api.field.apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAppApiFieldApplyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// One auth field scene.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuthFieldScene {
  /// Scene code.
  #[serde(default)]
  pub scene_code: String,
  /// Scene description.
  #[serde(default)]
  pub scene_desc: String,
}

/// Response of `alipay.open.app.api.scene.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAppApiSceneQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Auth field scene list.
  #[serde(default)]
  pub auth_field_scene: Vec<AuthFieldScene>,
}

/// One auth field record.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuthFieldRecord {
  /// User app id.
  #[serde(default)]
  pub user_app_id: String,
  /// API name.
  #[serde(default)]
  pub api_name: String,
  /// Field name.
  #[serde(default)]
  pub field_name: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Reason.
  #[serde(default)]
  pub reason: String,
  /// Package code.
  #[serde(default)]
  pub package_code: String,
}

/// Auth field response body.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuthFieldResponse {
  /// Records.
  #[serde(default)]
  pub records: Vec<AuthFieldRecord>,
}

/// Response of `alipay.open.app.api.field.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAppApiFieldQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Auth field response body.
  #[serde(default)]
  pub auth_field_response: Option<AuthFieldResponse>,
}

/// Response of `alipay.open.appinfo.modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAppInfoModifyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.open.appinfo.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAppInfoQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Open id config (JSON string).
  #[serde(default)]
  pub open_id_config: Option<String>,
}

// ============================================================================
// Marketing card extras (会员卡开卡表单 / 消息通知) models
// ============================================================================

/// Response of `alipay.marketing.card.formtemplate.set`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardFormTemplateSetResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.marketing.card.message.notify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardMessageNotifyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Result code.
  #[serde(default)]
  pub result_code: Option<String>,
}

// ============================================================================
// Fund batch transfer / fund trans app & page pay (批次转账 / 现金红包支付) models
// ============================================================================

/// Response of `alipay.fund.batch.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundBatchCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Out batch no.
  #[serde(default)]
  pub out_batch_no: Option<String>,
  /// Batch trans id.
  #[serde(default)]
  pub batch_trans_id: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
}

/// Response of `alipay.fund.batch.close`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundBatchCloseResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Batch trans id.
  #[serde(default)]
  pub batch_trans_id: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
}

/// One payee info in a batch detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundBatchPayeeInfo {
  /// Payee account.
  #[serde(default)]
  pub payee_account: String,
  /// Payee type.
  #[serde(default)]
  pub payee_type: String,
  /// Payee name.
  #[serde(default)]
  pub payee_name: String,
}

/// One cert info in a batch detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundBatchCertInfo {
  /// Cert no.
  #[serde(default)]
  pub cert_no: String,
  /// Cert type.
  #[serde(default)]
  pub cert_type: String,
}

/// One exchange rate in a batch detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundBatchExchangeRate {
  /// Rate.
  #[serde(default)]
  pub rate: String,
  /// Base currency.
  #[serde(default)]
  pub base_currency: String,
  /// Exchange currency.
  #[serde(default)]
  pub exchange_currency: String,
}

/// One batch detail entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundBatchDetailItem {
  /// Detail no.
  #[serde(default)]
  pub detail_no: String,
  /// Payment amount.
  #[serde(default)]
  pub payment_amount: String,
  /// Payment currency.
  #[serde(default)]
  pub payment_currency: String,
  /// Trans amount.
  #[serde(default)]
  pub trans_amount: String,
  /// Trans currency.
  #[serde(default)]
  pub trans_currency: String,
  /// Settlement amount.
  #[serde(default)]
  pub settlement_amount: String,
  /// Settlement currency.
  #[serde(default)]
  pub settlement_currency: String,
  /// Payee info.
  #[serde(default)]
  pub payee_info: Option<FundBatchPayeeInfo>,
  /// Cert info.
  #[serde(default)]
  pub cert_info: Option<FundBatchCertInfo>,
  /// Remark.
  #[serde(default)]
  pub remark: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Exchange rate.
  #[serde(default)]
  pub exchange_rate: Option<FundBatchExchangeRate>,
  /// Need retry.
  #[serde(default)]
  pub need_retry: String,
  /// Alipay order no.
  #[serde(default)]
  pub alipay_order_no: String,
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: String,
  /// Detail id.
  #[serde(default)]
  pub detail_id: String,
  /// Error code.
  #[serde(default)]
  pub error_code: String,
  /// Error message.
  #[serde(default)]
  pub error_msg: String,
  /// Create time.
  #[serde(default)]
  pub gmt_create: String,
  /// Finish time.
  #[serde(default)]
  pub gmt_finish: String,
  /// Sub status.
  #[serde(default)]
  pub sub_status: String,
}

/// Response of `alipay.fund.batch.detail.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundBatchDetailQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Batch trans id.
  #[serde(default)]
  pub batch_trans_id: Option<String>,
  /// Batch no.
  #[serde(default)]
  pub batch_no: Option<String>,
  /// Biz code.
  #[serde(default)]
  pub biz_code: Option<String>,
  /// Biz scene.
  #[serde(default)]
  pub biz_scene: Option<String>,
  /// Batch status.
  #[serde(default)]
  pub batch_status: Option<String>,
  /// Approval status.
  #[serde(default)]
  pub approval_status: Option<String>,
  /// Error code.
  #[serde(default)]
  pub error_code: Option<String>,
  /// Fail reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Sign principal.
  #[serde(default)]
  pub sign_principal: Option<String>,
  /// Payment amount.
  #[serde(default)]
  pub payment_amount: Option<String>,
  /// Payment currency.
  #[serde(default)]
  pub payment_currency: Option<String>,
  /// Page size.
  #[serde(default)]
  pub page_size: i64,
  /// Page num.
  #[serde(default)]
  pub page_num: i64,
  /// Product code.
  #[serde(default)]
  pub product_code: Option<String>,
  /// Total page count.
  #[serde(default)]
  pub total_page_count: Option<String>,
  /// Out batch no.
  #[serde(default)]
  pub out_batch_no: Option<String>,
  /// Finish time.
  #[serde(default)]
  pub gmt_finish: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Pay finish time.
  #[serde(default)]
  pub gmt_pay_finish: Option<String>,
  /// Payer id.
  #[serde(default)]
  pub payer_id: Option<String>,
  /// Success amount.
  #[serde(default)]
  pub success_amount: Option<String>,
  /// Fail amount.
  #[serde(default)]
  pub fail_amount: Option<String>,
  /// Fail count.
  #[serde(default)]
  pub fail_count: Option<String>,
  /// Success count.
  #[serde(default)]
  pub success_count: Option<String>,
  /// Total item count.
  #[serde(default)]
  pub total_item_count: Option<String>,
  /// Detail list.
  #[serde(default)]
  pub acc_detail_list: Vec<FundBatchDetailItem>,
}

/// Response of `alipay.fund.trans.page.pay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransPagePayResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
}

// ============================================================================
// Trade advance consult / Huabei settle / Mybank order / repaybill (订单咨询 / 花呗结算 / 网商订单 / 还款账单) models
// ============================================================================

/// One waiting repayment order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WaitRepaymentOrderInfo {
  /// Advance order id.
  #[serde(default)]
  pub advance_order_id: String,
  /// Alipay user id.
  #[serde(default)]
  pub alipay_user_id: String,
  /// Original biz order id.
  #[serde(default)]
  pub orig_biz_order_id: String,
  /// Biz product.
  #[serde(default)]
  pub biz_product: String,
  /// Waiting repayment amount.
  #[serde(default)]
  pub wait_repayment_amount: String,
}

/// Response of `alipay.trade.advance.consult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeAdvanceConsultResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Whether referred.
  #[serde(default)]
  pub refer_result: bool,
  /// Waiting repayment order infos.
  #[serde(default)]
  pub wait_repayment_order_infos: Vec<WaitRepaymentOrderInfo>,
  /// Waiting repayment amount.
  #[serde(default)]
  pub wait_repayment_amount: Option<String>,
  /// Waiting repayment order count.
  #[serde(default)]
  pub wait_repayment_order_count: Option<String>,
  /// Risk level.
  #[serde(default)]
  pub risk_level: Option<String>,
  /// Result message.
  #[serde(default)]
  pub result_message: Option<String>,
  /// Result code.
  #[serde(default)]
  pub result_code: Option<String>,
}

/// Response of `alipay.pcredit.huabei.auth.settle.apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PcreditHuabeiAuthSettleApplyResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Fail reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
}

/// Response of `mybank.payment.trade.order.create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentTradeOrderCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
}

/// Response of `alipay.trade.repaybill.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeRepaybillQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Bill no.
  #[serde(default)]
  pub bill_no: Option<String>,
  /// Bill amount.
  #[serde(default)]
  pub bill_amount: Option<String>,
  /// Bill overdue amount.
  #[serde(default)]
  pub bill_overdue_amount: Option<String>,
  /// Bill paid amount.
  #[serde(default)]
  pub bill_paid_amount: Option<String>,
  /// Bill paid revoked amount.
  #[serde(default)]
  pub bill_paid_revoked_amount: Option<String>,
  /// Bill revoked amount.
  #[serde(default)]
  pub bill_revoked_amount: Option<String>,
  /// Bill status.
  #[serde(default)]
  pub bill_status: Option<String>,
}

// ============================================================================
// Ad data query (v2 legacy) models
// ============================================================================

/// One conversion data detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConversionDataDetail {
  /// Conversion id.
  #[serde(default)]
  pub conversion_id: String,
  /// Conversion result.
  #[serde(default)]
  pub conversion_result: String,
}

/// One ad data detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdDataDetail {
  /// Outer id.
  #[serde(default)]
  pub outer_id: String,
  /// Impressions.
  #[serde(default)]
  pub impression: i64,
  /// Clicks.
  #[serde(default)]
  pub click: i64,
  /// Cost in cents.
  #[serde(default)]
  pub cost: i64,
  /// Conversion data list.
  #[serde(default)]
  pub conversion_data_list: Vec<ConversionDataDetail>,
  /// Biz date.
  #[serde(default)]
  pub biz_date: String,
}

/// Response of `alipay.data.dataservice.ad.data.query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataDataserviceAdDataQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Data list.
  #[serde(default)]
  pub data_list: Vec<AdDataDetail>,
}

/// One fund channel entry in an Alipay asynchronous notification
/// (`fund_bill_list` JSON element).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyFundBill {
  /// Amount from this channel.
  #[serde(default)]
  pub amount: String,
  /// Fund channel, e.g. `ALIPAYACCOUNT`, `BANKCARD`.
  #[serde(default, alias = "fundChannel", alias = "fund_channel")]
  pub fund_channel: String,
}

/// Contribution breakdown entry in a notification voucher detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyContributeDetail {
  /// Contribution type.
  #[serde(default, alias = "contributeType", alias = "contribute_type")]
  pub contribute_type: String,
  /// Contribution amount.
  #[serde(default, alias = "contributeAmount", alias = "contribute_amount")]
  pub contribute_amount: String,
}

/// Voucher detail entry in an Alipay asynchronous notification
/// (`voucher_detail_list` JSON element).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyVoucherDetail {
  /// Voucher id.
  #[serde(default, alias = "voucherId", alias = "voucher_id")]
  pub voucher_id: String,
  /// Template id.
  #[serde(default, alias = "templateId")]
  pub template_id: String,
  /// Voucher name.
  #[serde(default)]
  pub name: String,
  /// Voucher type.
  #[serde(default, rename = "type")]
  pub voucher_type: String,
  /// Voucher amount.
  #[serde(default)]
  pub amount: String,
  /// Merchant contribution.
  #[serde(default, alias = "merchantContribute", alias = "merchant_contribute")]
  pub merchant_contribute: String,
  /// Other contribution.
  #[serde(default, alias = "otherContribute", alias = "other_contribute")]
  pub other_contribute: String,
  /// Other contribution detail.
  #[serde(default, alias = "otherContributeDetail", alias = "other_contribute_detail")]
  pub other_contribute_detail: Vec<NotifyContributeDetail>,
  /// Memo.
  #[serde(default)]
  pub memo: String,
  /// Voucher id (`id`).
  #[serde(default)]
  pub id: String,
  /// Purchase buyer contribution.
  #[serde(default)]
  pub purchase_buyer_contribute: String,
  /// Purchase merchant contribution.
  #[serde(default)]
  pub purchase_merchant_contribute: String,
  /// Purchase Ant contribution.
  #[serde(default)]
  pub purchase_ant_contribute: String,
}

/// Typed Alipay asynchronous notification (`ParseNotifyResult` parity).
///
/// All fields are optional because Alipay adds fields over time; unknown
/// fields remain available via the raw parameter map returned by
/// [`crate::AlipayClient::verify_notify_params`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlipayNotify {
  /// Notification time.
  #[serde(default)]
  pub notify_time: String,
  /// Notification type.
  #[serde(default)]
  pub notify_type: String,
  /// Notification id.
  #[serde(default)]
  pub notify_id: String,
  /// App id.
  #[serde(default)]
  pub app_id: String,
  /// Charset.
  #[serde(default)]
  pub charset: String,
  /// Version.
  #[serde(default)]
  pub version: String,
  /// Sign type.
  #[serde(default)]
  pub sign_type: String,
  /// Signature.
  #[serde(default)]
  pub sign: String,
  /// Authorized app id.
  #[serde(default)]
  pub auth_app_id: String,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Merchant out biz number.
  #[serde(default)]
  pub out_biz_no: String,
  /// Buyer user id.
  #[serde(default)]
  pub buyer_id: String,
  /// Buyer login id.
  #[serde(default)]
  pub buyer_logon_id: String,
  /// Seller id.
  #[serde(default)]
  pub seller_id: String,
  /// Seller email.
  #[serde(default)]
  pub seller_email: String,
  /// Trade status.
  #[serde(default)]
  pub trade_status: String,
  /// Total amount.
  #[serde(default)]
  pub total_amount: String,
  /// Receipt amount.
  #[serde(default)]
  pub receipt_amount: String,
  /// Invoice amount.
  #[serde(default)]
  pub invoice_amount: String,
  /// Buyer-paid amount.
  #[serde(default)]
  pub buyer_pay_amount: String,
  /// Point amount.
  #[serde(default)]
  pub point_amount: String,
  /// Refund fee.
  #[serde(default)]
  pub refund_fee: String,
  /// Subject.
  #[serde(default)]
  pub subject: String,
  /// Body.
  #[serde(default)]
  pub body: String,
  /// Creation time.
  #[serde(default)]
  pub gmt_create: String,
  /// Payment time.
  #[serde(default)]
  pub gmt_payment: String,
  /// Refund time.
  #[serde(default)]
  pub gmt_refund: String,
  /// Close time.
  #[serde(default)]
  pub gmt_close: String,
  /// Fund channel breakdown.
  #[serde(default)]
  pub fund_bill_list: Vec<NotifyFundBill>,
  /// Passback params.
  #[serde(default)]
  pub passback_params: String,
  /// Voucher detail list.
  #[serde(default)]
  pub voucher_detail_list: Vec<NotifyVoucherDetail>,
  /// Method (page pay return_url).
  #[serde(default)]
  pub method: String,
  /// Timestamp (page pay return_url).
  #[serde(default)]
  pub timestamp: String,
  /// Raw url-decoded parameters.
  #[serde(skip)]
  pub raw: std::collections::BTreeMap<String, String>,
}
