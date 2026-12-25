//! Wire models for the Alipay OpenAPI v3 endpoints used by this crate.
//!
//! Unlike openapi v2, v3 endpoints take and return flat JSON documents; there
//! is no `biz_content` envelope.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Error payload returned by Alipay OpenAPI v3.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ErrorResponse {
  /// Machine-readable error code, e.g. `invalid-parameter` or `ACQ.TRADE_NOT_EXIST`.
  #[serde(default)]
  pub code: String,
  /// Human-readable error message.
  #[serde(default)]
  pub message: String,
  /// Optional sub code.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_code: Option<String>,
  /// Optional sub message.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_msg: Option<String>,
  /// Alipay trace id, when present.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub trace_id: Option<String>,
  /// Optional structured error details.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub details: Option<Value>,
  /// Optional documentation links.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub links: Option<Value>,
}

impl ErrorResponse {
  /// Convert into a channel error.
  pub fn into_channel_error(self) -> rspay_core::ChannelError {
    let code = if self.code.is_empty() {
      "unknown".to_string()
    } else {
      self.code
    };
    rspay_core::ChannelError::new(code, self.message).with_sub(self.sub_code, self.sub_msg)
  }
}

// ============================================================================
// Trade pay (alipay.trade.pay — 付款码支付)
// ============================================================================

/// Request body of `POST /v3/alipay/trade/pay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradePayRequest {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Total amount as a yuan string.
  pub total_amount: String,
  /// Order subject.
  pub subject: String,
  /// Buyer's payment barcode.
  pub auth_code: String,
  /// Payment scene, e.g. `bar_code`, `wave_code`, `security_code`.
  pub scene: String,
  /// Product code, e.g. `FACE_TO_FACE_PAYMENT`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub product_code: Option<String>,
  /// Buyer id (legacy).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_id: Option<String>,
  /// Buyer open id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_open_id: Option<String>,
  /// Order description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Absolute expiry time, `yyyy-MM-dd HH:mm:ss`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub time_expire: Option<String>,
  /// Relative expiry, e.g. `30m`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub timeout_express: Option<String>,
  /// Asynchronous notification URL.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// Pass-through parameter returned in notifications.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub passback_params: Option<String>,
  /// Store id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub store_id: Option<String>,
  /// Operator id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub operator_id: Option<String>,
  /// Terminal id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub terminal_id: Option<String>,
  /// Extra fields merged into the JSON body.
  #[serde(flatten)]
  pub extra: BTreeMap<String, Value>,
}

/// Response of `POST /v3/alipay/trade/pay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradePayResponse {
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Buyer login id (masked).
  #[serde(default)]
  pub buyer_logon_id: Option<String>,
  /// Order total amount as a yuan string.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Amount actually received by the merchant.
  #[serde(default)]
  pub receipt_amount: Option<String>,
  /// Amount paid by the buyer.
  #[serde(default)]
  pub buyer_pay_amount: Option<String>,
  /// Points paid amount.
  #[serde(default)]
  pub point_amount: Option<String>,
  /// Invoiceable amount.
  #[serde(default)]
  pub invoice_amount: Option<String>,
  /// Payment time, `yyyy-MM-dd HH:mm:ss`.
  #[serde(default)]
  pub gmt_payment: Option<String>,
  /// Fund channel breakdown.
  #[serde(default)]
  pub fund_bill_list: Vec<FundBill>,
  /// Store name.
  #[serde(default)]
  pub store_name: Option<String>,
  /// Discount goods detail (JSON string).
  #[serde(default)]
  pub discount_goods_detail: Option<String>,
  /// Buyer user id.
  #[serde(default)]
  pub buyer_user_id: Option<String>,
  /// Buyer open id.
  #[serde(default)]
  pub buyer_open_id: Option<String>,
  /// Voucher detail list.
  #[serde(default)]
  pub voucher_detail_list: Vec<VoucherDetail>,
  /// Merchant discount amount.
  #[serde(default)]
  pub mdiscount_amount: Option<String>,
  /// Platform discount amount.
  #[serde(default)]
  pub discount_amount: Option<String>,
}

/// One fund channel entry in a trade response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundBill {
  /// Fund channel, e.g. `ALIPAYACCOUNT`, `PCREDIT`.
  #[serde(default)]
  pub fund_channel: String,
  /// Amount from this channel.
  #[serde(default)]
  pub amount: String,
  /// Real amount from this channel.
  #[serde(default)]
  pub real_amount: Option<String>,
}

/// One voucher entry in a trade response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherDetail {
  /// Voucher id.
  #[serde(default)]
  pub id: Option<String>,
  /// Voucher name.
  #[serde(default)]
  pub name: Option<String>,
  /// Voucher type.
  #[serde(rename = "type", default)]
  pub voucher_type: Option<String>,
  /// Voucher amount.
  #[serde(default)]
  pub amount: Option<String>,
  /// Merchant contribution.
  #[serde(default)]
  pub merchant_contribute: Option<String>,
  /// Other contribution.
  #[serde(default)]
  pub other_contribute: Option<String>,
  /// Memo.
  #[serde(default)]
  pub memo: Option<String>,
  /// Template id.
  #[serde(default)]
  pub template_id: Option<String>,
  /// Purchase buyer contribution.
  #[serde(default)]
  pub purchase_buyer_contribute: Option<String>,
  /// Purchase merchant contribution.
  #[serde(default)]
  pub purchase_merchant_contribute: Option<String>,
  /// Purchase Ant contribution.
  #[serde(default)]
  pub purchase_ant_contribute: Option<String>,
}

// ============================================================================
// Trade precreate / create
// ============================================================================

/// Request body of `POST /v3/alipay/trade/precreate`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradePrecreateRequest {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Total amount as a yuan string.
  pub total_amount: String,
  /// Order subject.
  pub subject: String,
  /// Product code, e.g. `FACE_TO_FACE_PAYMENT`, `QR_CODE_OFFLINE`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub product_code: Option<String>,
  /// Order description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Absolute expiry time, `yyyy-MM-dd HH:mm:ss`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub time_expire: Option<String>,
  /// Relative expiry, e.g. `30m`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub timeout_express: Option<String>,
  /// Asynchronous notification URL.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// Pass-through parameter returned in notifications.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub passback_params: Option<String>,
  /// Buyer login id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_logon_id: Option<String>,
  /// Store id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub store_id: Option<String>,
  /// Operator id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub operator_id: Option<String>,
  /// Terminal id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub terminal_id: Option<String>,
  /// Extra fields merged into the JSON body.
  #[serde(flatten)]
  pub extra: BTreeMap<String, Value>,
}

/// Response of `POST /v3/alipay/trade/precreate`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradePrecreateResponse {
  /// Merchant order number echoed back.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// QR code content the buyer scans.
  #[serde(default)]
  pub qr_code: Option<String>,
  /// Share code (吱口令).
  #[serde(default)]
  pub share_code: Option<String>,
}

/// Request body of `POST /v3/alipay/trade/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeCreateRequest {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Total amount as a yuan string.
  pub total_amount: String,
  /// Order subject.
  pub subject: String,
  /// Product code, e.g. `JSAPI_PAY`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub product_code: Option<String>,
  /// Buyer id (legacy).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_id: Option<String>,
  /// Buyer open id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub buyer_open_id: Option<String>,
  /// Mini program app id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub op_app_id: Option<String>,
  /// Mini program buyer open id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub op_buyer_open_id: Option<String>,
  /// Order description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Absolute expiry time, `yyyy-MM-dd HH:mm:ss`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub time_expire: Option<String>,
  /// Relative expiry, e.g. `30m`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub timeout_express: Option<String>,
  /// Asynchronous notification URL.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// Pass-through parameter returned in notifications.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub passback_params: Option<String>,
  /// Store id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub store_id: Option<String>,
  /// Operator id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub operator_id: Option<String>,
  /// Terminal id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub terminal_id: Option<String>,
  /// Extra fields merged into the JSON body.
  #[serde(flatten)]
  pub extra: BTreeMap<String, Value>,
}

/// Response of `POST /v3/alipay/trade/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeCreateResponse {
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
}

// ============================================================================
// Trade query / close / cancel
// ============================================================================

/// Request body of `POST /v3/alipay/trade/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeQueryRequest {
  /// Merchant order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// Alipay trade number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
  /// Extra query options, e.g. `trade_settle_info`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub query_options: Option<Vec<String>>,
  /// Original merchant id for sub-merchant queries.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub org_pid: Option<String>,
  /// Extra fields merged into the JSON body.
  #[serde(flatten)]
  pub extra: BTreeMap<String, Value>,
}

/// Response of `POST /v3/alipay/trade/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeQueryResponse {
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Trade status: `WAIT_BUYER_PAY`, `TRADE_SUCCESS`, `TRADE_FINISHED`, `TRADE_CLOSED`.
  #[serde(default)]
  pub trade_status: Option<String>,
  /// Order total amount as a yuan string.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Amount actually received by the merchant.
  #[serde(default)]
  pub receipt_amount: Option<String>,
  /// Amount paid by the buyer.
  #[serde(default)]
  pub buyer_pay_amount: Option<String>,
  /// Points paid amount.
  #[serde(default)]
  pub point_amount: Option<String>,
  /// Invoiceable amount.
  #[serde(default)]
  pub invoice_amount: Option<String>,
  /// Buyer user id.
  #[serde(default)]
  pub buyer_user_id: Option<String>,
  /// Buyer login id (masked).
  #[serde(default)]
  pub buyer_logon_id: Option<String>,
  /// Buyer open id.
  #[serde(default)]
  pub buyer_open_id: Option<String>,
  /// Buyer user type.
  #[serde(default)]
  pub buyer_user_type: Option<String>,
  /// Payment time, `yyyy-MM-dd HH:mm:ss`.
  #[serde(default)]
  pub send_pay_date: Option<String>,
  /// Store id.
  #[serde(default)]
  pub store_id: Option<String>,
  /// Terminal id.
  #[serde(default)]
  pub terminal_id: Option<String>,
  /// Store name.
  #[serde(default)]
  pub store_name: Option<String>,
  /// Fund channel breakdown.
  #[serde(default)]
  pub fund_bill_list: Vec<FundBill>,
  /// Merchant discount amount.
  #[serde(default)]
  pub mdiscount_amount: Option<String>,
  /// Platform discount amount.
  #[serde(default)]
  pub discount_amount: Option<String>,
  /// Extra info (JSON string).
  #[serde(default)]
  pub ext_infos: Option<String>,
  /// Order subject.
  #[serde(default)]
  pub subject: Option<String>,
  /// Order description.
  #[serde(default)]
  pub body: Option<String>,
}

/// Request body of `POST /v3/alipay/trade/close`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeCloseRequest {
  /// Merchant order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// Alipay trade number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
  /// Operator id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub operator_id: Option<String>,
  /// Asynchronous notification URL.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// Extra fields merged into the JSON body.
  #[serde(flatten)]
  pub extra: BTreeMap<String, Value>,
}

/// Response of `POST /v3/alipay/trade/close`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeCloseResponse {
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
}

/// Request body of `POST /v3/alipay/trade/cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeCancelRequest {
  /// Merchant order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// Alipay trade number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
  /// Extra fields merged into the JSON body.
  #[serde(flatten)]
  pub extra: BTreeMap<String, Value>,
}

/// Response of `POST /v3/alipay/trade/cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeCancelResponse {
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// `Y` when the cancellation should be retried.
  #[serde(default)]
  pub retry_flag: Option<String>,
  /// Action triggered: `close` or `refund`.
  #[serde(default)]
  pub action: Option<String>,
  /// Refund time when the cancel triggered a refund.
  #[serde(default)]
  pub gmt_refund_pay: Option<String>,
  /// Refund settlement id when the cancel triggered a refund.
  #[serde(default)]
  pub refund_settlement_id: Option<String>,
}

// ============================================================================
// Trade refund / refund query
// ============================================================================

/// Request body of `POST /v3/alipay/trade/refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeRefundRequest {
  /// Merchant order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// Alipay trade number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
  /// Merchant refund request number (`out_request_no`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_request_no: Option<String>,
  /// Refund amount as a yuan string.
  pub refund_amount: String,
  /// Refund reason.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub refund_reason: Option<String>,
  /// Refund currency.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub refund_currency: Option<String>,
  /// Operator id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub operator_id: Option<String>,
  /// Store id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub store_id: Option<String>,
  /// Terminal id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub terminal_id: Option<String>,
  /// Extra query options.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub query_options: Option<Vec<String>>,
  /// Extra fields merged into the JSON body.
  #[serde(flatten)]
  pub extra: BTreeMap<String, Value>,
}

/// Response of `POST /v3/alipay/trade/refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeRefundResponse {
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Buyer login id.
  #[serde(default)]
  pub buyer_logon_id: Option<String>,
  /// `Y` when funds actually moved.
  #[serde(default)]
  pub fund_change: Option<String>,
  /// Total refunded amount as a yuan string.
  #[serde(default)]
  pub refund_fee: Option<String>,
  /// Refund fund channel breakdown.
  #[serde(default)]
  pub refund_detail_item_list: Vec<RefundDetailItem>,
  /// Store name.
  #[serde(default)]
  pub store_name: Option<String>,
  /// Buyer user id.
  #[serde(default)]
  pub buyer_user_id: Option<String>,
  /// Buyer open id.
  #[serde(default)]
  pub buyer_open_id: Option<String>,
  /// Fee returned to the merchant.
  #[serde(default)]
  pub send_back_fee: Option<String>,
  /// Refund 惠营宝 amount.
  #[serde(default)]
  pub refund_hyb_amount: Option<String>,
  /// Refund charge info list.
  #[serde(default)]
  pub refund_charge_info_list: Vec<RefundChargeInfo>,
  /// Refund voucher detail list.
  #[serde(default)]
  pub refund_voucher_detail_list: Vec<RefundVoucherDetail>,
  /// Refund payment time.
  #[serde(default)]
  pub gmt_refund_pay: Option<String>,
  /// Refund settlement id.
  #[serde(default)]
  pub refund_settlement_id: Option<String>,
  /// Refund currency.
  #[serde(default)]
  pub refund_currency: Option<String>,
}

/// One fund channel entry in a refund response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundDetailItem {
  /// Fund channel.
  #[serde(default)]
  pub fund_channel: String,
  /// Amount.
  #[serde(default)]
  pub amount: String,
  /// Real amount.
  #[serde(default)]
  pub real_amount: Option<String>,
  /// Fund type.
  #[serde(default)]
  pub fund_type: Option<String>,
}

/// Refund fee charge info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundChargeInfo {
  /// Refund charge fee.
  #[serde(default)]
  pub refund_charge_fee: Option<String>,
  /// Switch fee rate.
  #[serde(default)]
  pub switch_fee_rate: Option<String>,
  /// Charge type.
  #[serde(default)]
  pub charge_type: Option<String>,
  /// Sub fee details.
  #[serde(default)]
  pub refund_sub_fee_detail_list: Vec<RefundSubFeeDetail>,
}

/// Refund sub fee detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundSubFeeDetail {
  /// Refund charge fee.
  #[serde(default)]
  pub refund_charge_fee: Option<String>,
  /// Switch fee rate.
  #[serde(default)]
  pub switch_fee_rate: Option<String>,
}

/// Refund voucher detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundVoucherDetail {
  /// Voucher id.
  #[serde(default)]
  pub id: Option<String>,
  /// Voucher name.
  #[serde(default)]
  pub name: Option<String>,
  /// Voucher type.
  #[serde(rename = "type", default)]
  pub voucher_type: Option<String>,
  /// Amount.
  #[serde(default)]
  pub amount: Option<String>,
  /// Merchant contribution.
  #[serde(default)]
  pub merchant_contribute: Option<String>,
  /// Other contribution.
  #[serde(default)]
  pub other_contribute: Option<String>,
  /// Memo.
  #[serde(default)]
  pub memo: Option<String>,
  /// Template id.
  #[serde(default)]
  pub template_id: Option<String>,
  /// Other contribution detail list.
  #[serde(default)]
  pub other_contribute_detail: Vec<OtherContributeDetail>,
  /// Purchase buyer contribution.
  #[serde(default)]
  pub purchase_buyer_contribute: Option<String>,
  /// Purchase merchant contribution.
  #[serde(default)]
  pub purchase_merchant_contribute: Option<String>,
  /// Purchase Ant contribution.
  #[serde(default)]
  pub purchase_ant_contribute: Option<String>,
}

/// Other contribution detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OtherContributeDetail {
  /// Contribution type.
  #[serde(default)]
  pub contribute_type: Option<String>,
  /// Contribution amount.
  #[serde(default)]
  pub contribute_amount: Option<String>,
}

/// Request body of `POST /v3/alipay/trade/fastpay/refund/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeFastPayRefundQueryRequest {
  /// Merchant order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// Alipay trade number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
  /// Merchant refund request number.
  pub out_request_no: String,
  /// Extra query options.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub query_options: Option<Vec<String>>,
  /// Original merchant id for sub-merchant queries.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub org_pid: Option<String>,
  /// Extra fields merged into the JSON body.
  #[serde(flatten)]
  pub extra: BTreeMap<String, Value>,
}

/// Response of `POST /v3/alipay/trade/fastpay/refund/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeFastPayRefundQueryResponse {
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Merchant refund request number.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Original order total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Refunded amount.
  #[serde(default)]
  pub refund_amount: Option<String>,
  /// Refund status: `REFUND_SUCCESS` when the refund succeeded.
  #[serde(default)]
  pub refund_status: Option<String>,
  /// Refund royalty list.
  #[serde(default)]
  pub refund_royaltys: Vec<RefundRoyalty>,
  /// Refund payment time.
  #[serde(default)]
  pub gmt_refund_pay: Option<String>,
  /// Refund fund channel breakdown.
  #[serde(default)]
  pub refund_detail_item_list: Vec<RefundDetailItem>,
  /// Fee returned to the merchant.
  #[serde(default)]
  pub send_back_fee: Option<String>,
  /// Deposit back info.
  #[serde(default)]
  pub deposit_back_info: Option<DepositBackInfo>,
  /// Refund 惠营宝 amount.
  #[serde(default)]
  pub refund_hyb_amount: Option<String>,
  /// Refund charge info list.
  #[serde(default)]
  pub refund_charge_info_list: Vec<RefundChargeInfo>,
  /// Refund voucher detail list.
  #[serde(default)]
  pub refund_voucher_detail_list: Vec<RefundVoucherDetail>,
  /// Error code when the refund failed.
  #[serde(default)]
  pub error_code: Option<String>,
  /// Refund reason.
  #[serde(default)]
  pub refund_reason: Option<String>,
}

/// One royalty entry in a refund query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundRoyalty {
  /// Refund amount.
  #[serde(default)]
  pub refund_amount: Option<String>,
  /// Royalty type.
  #[serde(default)]
  pub royalty_type: Option<String>,
  /// Result code.
  #[serde(default)]
  pub result_code: Option<String>,
  /// Payer account.
  #[serde(default)]
  pub trans_out: Option<String>,
  /// Payer email.
  #[serde(default)]
  pub trans_out_email: Option<String>,
  /// Receiver account.
  #[serde(default)]
  pub trans_in: Option<String>,
  /// Receiver email.
  #[serde(default)]
  pub trans_in_email: Option<String>,
  /// Original payer.
  #[serde(default)]
  pub ori_trans_out: Option<String>,
  /// Original receiver.
  #[serde(default)]
  pub ori_trans_in: Option<String>,
}

/// Bank card deposit-back info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DepositBackInfo {
  /// Whether a deposit back exists.
  #[serde(default)]
  pub has_deposit_back: Option<String>,
  /// Deposit back status.
  #[serde(default)]
  pub dback_status: Option<String>,
  /// Deposit back amount.
  #[serde(default)]
  pub dback_amount: Option<String>,
  /// Bank acknowledgement time.
  #[serde(default)]
  pub bank_ack_time: Option<String>,
  /// Estimated bank receipt time.
  #[serde(default)]
  pub est_bank_receipt_time: Option<String>,
}

// ============================================================================
// Settlement (分账)
// ============================================================================

/// One receiver entry in `alipay.trade.order.settle`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RoyaltyParameter {
  /// `transfer` (分账) or `repay` (回退).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub royalty_type: Option<String>,
  /// Payer account.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trans_out: Option<String>,
  /// Payer account type.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trans_out_type: Option<String>,
  /// Receiver account type.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trans_in_type: Option<String>,
  /// Receiver account.
  pub trans_in: String,
  /// Receiver name (optional name consistency check).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trans_in_name: Option<String>,
  /// Amount as a yuan string.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub amount: Option<String>,
  /// Description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub desc: Option<String>,
  /// Percentage (integer 1..=100).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub amount_percentage: Option<i64>,
  /// Royalty scene.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub royalty_scene: Option<String>,
}

/// Request body of `POST /v3/alipay/trade/order/settle`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeOrderSettleRequest {
  /// Merchant settlement request number (`out_request_no`).
  pub out_request_no: String,
  /// Alipay trade number of the order to settle.
  pub trade_no: String,
  /// Receiver list.
  pub royalty_parameters: Vec<RoyaltyParameter>,
  /// Operator id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub operator_id: Option<String>,
  /// Royalty mode: `sync` (default) or `async`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub royalty_mode: Option<String>,
  /// Extended settle parameters.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub extend_params: Option<Value>,
  /// Extra fields merged into the JSON body.
  #[serde(flatten)]
  pub extra: BTreeMap<String, Value>,
}

/// Response of `POST /v3/alipay/trade/order/settle`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeOrderSettleResponse {
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Alipay settlement number.
  #[serde(default)]
  pub settle_no: Option<String>,
}

/// Query parameters of `GET /v3/alipay/trade/order/settle/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeOrderSettleQueryRequest {
  /// Alipay settlement number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub settle_no: Option<String>,
  /// Merchant settlement request number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_request_no: Option<String>,
  /// Alipay trade number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
}

/// Response of `GET /v3/alipay/trade/order/settle/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeOrderSettleQueryResponse {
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

/// One royalty detail entry in a settlement query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RoyaltyDetail {
  /// Operation type (`transfer` / `repay` / ...).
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
  /// Payer open id.
  #[serde(default)]
  pub trans_out_open_id: Option<String>,
  /// Receiver account.
  #[serde(default)]
  pub trans_in: Option<String>,
  /// Receiver account type.
  #[serde(default)]
  pub trans_in_type: Option<String>,
  /// Receiver open id.
  #[serde(default)]
  pub trans_in_open_id: Option<String>,
  /// Amount as a yuan string.
  #[serde(default)]
  pub amount: Option<String>,
  /// Detail state, e.g. `SUCCESS` / `FAIL` / `PROCESSING`.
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

// ============================================================================
// Transfers (转账)
// ============================================================================

/// Payee / payer information in `alipay.fund.trans.uni.transfer`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayeeInfo {
  /// Participant identity (user id, login id, openid or bank card number).
  pub identity: String,
  /// Identity type, e.g. `ALIPAY_LOGON_ID`, `ALIPAY_USER_ID`, `ALIPAY_OPEN_ID`.
  pub identity_type: String,
  /// Participant real name.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<String>,
  /// Certificate number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub cert_no: Option<String>,
  /// Certificate type.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub cert_type: Option<String>,
  /// Extra fields merged into the JSON object.
  #[serde(flatten)]
  pub extra: BTreeMap<String, Value>,
}

/// Request body of `POST /v3/alipay/fund/trans/uni/transfer`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransUniTransferRequest {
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
  /// Business parameters (JSON string).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub business_params: Option<String>,
  /// Payer information.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub payer_info: Option<PayeeInfo>,
  /// Pass-through parameter returned in notifications.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub passback_params: Option<String>,
  /// Extra fields merged into the JSON body.
  #[serde(flatten)]
  pub extra: BTreeMap<String, Value>,
}

/// Response of `POST /v3/alipay/fund/trans/uni/transfer`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransUniTransferResponse {
  /// Merchant transfer order number.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Alipay transfer order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Alipay fund order id.
  #[serde(default)]
  pub pay_fund_order_id: Option<String>,
  /// Transfer time.
  #[serde(default)]
  pub trans_date: Option<String>,
  /// Transfer status, e.g. `SUCCESS`, `FAIL`, `DEALING`.
  #[serde(default)]
  pub status: Option<String>,
  /// Transfer amount.
  #[serde(default)]
  pub amount: Option<String>,
  /// Settlement serial number.
  #[serde(default)]
  pub settle_serial_no: Option<String>,
}

/// Query parameters of `GET /v3/alipay/fund/trans/common/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransCommonQueryRequest {
  /// Product code.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub product_code: Option<String>,
  /// Business scene.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub biz_scene: Option<String>,
  /// Merchant transfer order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_biz_no: Option<String>,
  /// Alipay transfer order id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub order_id: Option<String>,
  /// Alipay fund order id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub pay_fund_order_id: Option<String>,
}

/// Response of `GET /v3/alipay/fund/trans/common/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransCommonQueryResponse {
  /// Alipay transfer order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Merchant transfer order number.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Alipay fund order id.
  #[serde(default)]
  pub pay_fund_order_id: Option<String>,
  /// Transfer status.
  #[serde(default)]
  pub status: Option<String>,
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
  /// Estimated arrival time.
  #[serde(default)]
  pub arrival_time_end: Option<String>,
  /// Fee amount.
  #[serde(default)]
  pub order_fee: Option<String>,
  /// Settlement serial number.
  #[serde(default)]
  pub settle_serial_no: Option<String>,
  /// Sub-order status.
  #[serde(default)]
  pub sub_order_status: Option<String>,
  /// Sub-order error code.
  #[serde(default)]
  pub sub_order_error_code: Option<String>,
  /// Sub-order failure reason.
  #[serde(default)]
  pub sub_order_fail_reason: Option<String>,
  /// Pass-through parameter.
  #[serde(default)]
  pub passback_params: Option<String>,
}

// ============================================================================
// Bills (对账单)
// ============================================================================

/// Query parameters of `GET /v3/alipay/data/dataservice/bill/downloadurl/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillDownloadUrlQueryRequest {
  /// Bill type: `trade`, `signcustomer`, `trade_alt`, ...
  pub bill_type: String,
  /// Bill date (`yyyy-MM-dd`) or month (`yyyy-MM`).
  pub bill_date: String,
  /// Sub-merchant smid (only for certain bill types).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub smid: Option<String>,
}

/// Response of `GET /v3/alipay/data/dataservice/bill/downloadurl/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillDownloadUrlQueryResponse {
  /// Temporary download URL for the bill file.
  #[serde(default)]
  pub bill_download_url: Option<String>,
  /// Bill file code.
  #[serde(default)]
  pub bill_file_code: Option<String>,
}
