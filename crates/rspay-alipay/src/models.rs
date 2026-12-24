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
