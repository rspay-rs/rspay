//! Wire models for the Alipay OpenAPI v3 endpoints used by this crate.
//!
//! Unlike openapi v2, v3 endpoints take and return flat JSON documents; there
//! is no `biz_content` envelope.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

// The v3 marketing APIs reuse the v2 voucher/campaign model shapes.
use crate::models::{
  ActivityBaseInfo, ActivityLiteInfo, AppInfo, AppItemInfo, CashCampaignInfo, ConsultResultInfo,
  DeliveryActivityContent, DeliveryCityCodeRule, FailVoucherCodeDetail, GoodsInfo, ShopInfo,
  UserVoucherBaseInfo, UserVoucherInfo, VoucherAvailableScopeInfo, VoucherAvailableScopeResultInfo,
  VoucherCustomerGuideInfo, VoucherDeductInfo, VoucherDisplayPatternInfo, VoucherInventoryInfo,
  VoucherSendModeInfo, VoucherUseDetailResultInfo, VoucherUseRuleInfo,
};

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

// ============================================================================
// Marketing — order voucher activities (商家券活动 / v3)
// ============================================================================

/// Response of `POST /v3/alipay/marketing/ordervoucher/activity`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherCreateResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// Available scope result info.
  #[serde(default)]
  pub voucher_available_scope_result_info: Option<VoucherAvailableScopeResultInfo>,
  /// Voucher use rule result (raw JSON).
  #[serde(default)]
  pub voucher_use_rule_result: Option<Value>,
}

/// Response of `POST /v3/alipay/marketing/ordervoucher/activity/{activity_id}/voucher/codedeposit`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherCodeDepositResponse {
  /// Success count.
  #[serde(default)]
  pub success_count: i64,
  /// Fail count.
  #[serde(default)]
  pub fail_count: i64,
  /// Successfully deposited voucher codes.
  #[serde(default)]
  pub success_voucher_code_list: Vec<String>,
  /// Failed voucher code details.
  #[serde(default)]
  pub fail_voucher_code_detail_list: Vec<FailVoucherCodeDetail>,
}

/// Response of `PATCH /v3/alipay/marketing/ordervoucher/activity/{activity_id}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherModifyResponse {
  /// Available scope result info.
  #[serde(default)]
  pub voucher_available_scope_result_info: Option<VoucherAvailableScopeResultInfo>,
}

/// Response of `PATCH /v3/alipay/marketing/ordervoucher/activity/{activity_id}/stop`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherStopResponse {}

/// Response of `PATCH /v3/alipay/marketing/ordervoucher/activity/{activity_id}/append`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherAppendResponse {}

/// Response of `POST /v3/alipay/marketing/ordervoucher/activity/{activity_id}/voucher/{voucher_code}/use`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherUseResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// Voucher use detail result info.
  #[serde(default)]
  pub voucher_use_detail_result_info: Option<VoucherUseDetailResultInfo>,
}

/// Response of `POST /v3/alipay/marketing/ordervoucher/activity/{activity_id}/voucher/{voucher_code}/refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherRefundResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// Voucher use detail result info.
  #[serde(default)]
  pub voucher_use_detail_result_info: Option<VoucherUseDetailResultInfo>,
}

/// Response of `POST /v3/alipay/marketing/activity/consult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityConsultResponse {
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

/// Response of `GET /v3/alipay/marketing/activity/ordervoucher/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherQueryResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// Activity name.
  #[serde(default)]
  pub activity_name: Option<String>,
  /// Activity operation status.
  #[serde(default)]
  pub activity_operation_status: Option<String>,
  /// Activity status.
  #[serde(default)]
  pub activity_status: Option<String>,
  /// Publish start time.
  #[serde(default)]
  pub publish_start_time: Option<String>,
  /// Publish end time.
  #[serde(default)]
  pub publish_end_time: Option<String>,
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
  /// Audit result info (raw JSON).
  #[serde(default)]
  pub audit_result_info: Option<Value>,
  /// Summary (raw JSON).
  #[serde(default)]
  pub summary: Option<Value>,
}

/// Response of `GET /v3/alipay/marketing/activity/{activity_id}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// Activity name.
  #[serde(default)]
  pub activity_name: Option<String>,
  /// Activity status.
  #[serde(default)]
  pub activity_status: Option<String>,
  /// Belong merchant id.
  #[serde(default)]
  pub belong_merchant_id: Option<String>,
  /// Publish start time.
  #[serde(default)]
  pub publish_start_time: Option<String>,
  /// Publish end time.
  #[serde(default)]
  pub publish_end_time: Option<String>,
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
  /// Audit result info (raw JSON).
  #[serde(default)]
  pub audit_result_info: Option<Value>,
}

/// Response of `GET /v3/alipay/marketing/ordervoucher/activity/{activity_id}/voucher/codecount`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityOrderVoucherCodeCountResponse {
  /// Success count.
  #[serde(default)]
  pub success_count: i64,
}

/// Response of `POST /v3/alipay/marketing/activity/batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityBatchQueryResponse {
  /// Activity lite infos.
  #[serde(default)]
  pub activity_lite_infos: Vec<ActivityLiteInfo>,
  /// Page number.
  #[serde(default)]
  pub page_num: i64,
  /// Page size.
  #[serde(default)]
  pub page_size: i64,
  /// Total size.
  #[serde(default)]
  pub total_size: String,
}

/// Response of `GET /v3/alipay/marketing/activity/ordervoucher/user/batchqueryvoucher`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryUserBatchQueryVoucherResponse {
  /// User voucher infos.
  #[serde(default)]
  pub user_voucher_infos: Vec<UserVoucherInfo>,
  /// Page number.
  #[serde(default)]
  pub page_num: i64,
  /// Page size.
  #[serde(default)]
  pub page_size: i64,
  /// Total size.
  #[serde(default)]
  pub total_size: i64,
}

/// Response of `GET /v3/alipay/marketing/activity/ordervoucher/user/voucher`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryUserQueryVoucherResponse {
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

/// Response of `GET /v3/alipay/marketing/activity/{activity_id}/app/batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryAppBatchQueryResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// App infos.
  #[serde(default)]
  pub app_infos: Vec<AppInfo>,
  /// Page number.
  #[serde(default)]
  pub page_num: i64,
  /// Page size.
  #[serde(default)]
  pub page_size: i64,
  /// Total size.
  #[serde(default)]
  pub total_size: i64,
}

/// Response of `GET /v3/alipay/marketing/activity/{activity_id}/shop/batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryShopBatchQueryResponse {
  /// Activity id.
  #[serde(default)]
  pub activity_id: Option<String>,
  /// Shop infos.
  #[serde(default)]
  pub shop_infos: Vec<ShopInfo>,
  /// Page number.
  #[serde(default)]
  pub page_num: i64,
  /// Page size.
  #[serde(default)]
  pub page_size: i64,
  /// Total size.
  #[serde(default)]
  pub total_size: i64,
}

/// Response of `GET /v3/alipay/marketing/activity/{activity_id}/goods/batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityQueryGoodsBatchQueryResponse {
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
  pub page_num: i64,
  /// Page size.
  #[serde(default)]
  pub page_size: i64,
  /// Total size.
  #[serde(default)]
  pub total_size: i64,
}

// ============================================================================
// Marketing — activity delivery & material upload (v3)
// ============================================================================

/// Response of `POST /v3/alipay/marketing/delivery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityDeliveryCreateResponse {
  /// Delivery id.
  #[serde(default)]
  pub delivery_id: Option<String>,
  /// Delivery guide preview URL.
  #[serde(default)]
  pub delivery_guide_preview_url: Option<String>,
}

/// Response of `POST /v3/alipay/marketing/delivery/{delivery_id}/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityDeliveryQueryResponse {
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
  pub delivery_base_info: Option<V3DeliveryBaseInfo>,
  /// Delivery play config.
  #[serde(default)]
  pub delivery_play_config: Option<V3DeliveryPlayConfig>,
  /// Delivery target rule.
  #[serde(default)]
  pub delivery_target_rule: Option<V3DeliveryTargetRule>,
}

/// Response of `PATCH /v3/alipay/marketing/delivery/{delivery_id}/stop`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingActivityDeliveryStopResponse {
  /// Delivery id.
  #[serde(default)]
  pub delivery_id: Option<String>,
}

/// Response of `POST /v3/alipay/marketing/material/image`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingMaterialImageUploadResponse {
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

/// v3 delivery base info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3DeliveryBaseInfo {
  /// Delivery name.
  #[serde(default)]
  pub delivery_name: String,
  /// Delivery begin time.
  #[serde(default)]
  pub delivery_begin_time: String,
  /// Delivery end time.
  #[serde(default)]
  pub delivery_end_time: String,
  /// Delivery material.
  #[serde(default)]
  pub delivery_material: Option<V3DeliveryMaterial>,
}

/// v3 delivery material.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3DeliveryMaterial {
  /// Single material.
  #[serde(default)]
  pub delivery_single_material: Option<V3DeliverySingleMaterial>,
}

/// v3 delivery single material.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3DeliverySingleMaterial {
  /// Delivery image.
  #[serde(default)]
  pub delivery_image: String,
}

/// v3 delivery play config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3DeliveryPlayConfig {
  /// Delivery single-send config.
  #[serde(default)]
  pub delivery_single_send_config: Option<V3DeliverySingleSendConfig>,
}

/// v3 delivery single-send config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3DeliverySingleSendConfig {
  /// Delivery content info.
  #[serde(default)]
  pub delivery_content_info: Option<V3DeliveryContentInfo>,
  /// Delivery content config.
  #[serde(default)]
  pub delivery_content_config: Option<V3DeliveryContentConfig>,
}

/// v3 delivery content info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3DeliveryContentInfo {
  /// Delivery content type.
  #[serde(default)]
  pub delivery_content_type: String,
  /// Delivery activity content.
  #[serde(default)]
  pub delivery_activity_content: Option<DeliveryActivityContent>,
}

/// v3 delivery content config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3DeliveryContentConfig {
  /// Delivery send guide.
  #[serde(default)]
  pub delivery_send_guide: Option<V3DeliverySendGuide>,
}

/// v3 delivery send guide.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3DeliverySendGuide {
  /// Delivery guide URL.
  #[serde(default)]
  pub delivery_guide_url: String,
}

/// v3 delivery target rule.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3DeliveryTargetRule {
  /// Delivery city code rule.
  #[serde(default)]
  pub delivery_city_code_rule: Option<DeliveryCityCodeRule>,
  /// Delivery recall mode.
  #[serde(default)]
  pub delivery_recall_mode: String,
}

// ============================================================================
// Marketing — cash campaigns (现金红包 / v3)
// ============================================================================

/// Response of `POST /v3/alipay/marketing/campaign/cash/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignCashCreateResponse {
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

/// Response of `POST /v3/alipay/marketing/campaign/cash/trigger`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignCashTriggerResponse {
  /// Trigger result.
  #[serde(default)]
  pub trigger_result: Option<String>,
  /// Prize amount.
  #[serde(default)]
  pub prize_amount: Option<String>,
  /// Repeat trigger flag.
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

/// Response of `POST /v3/alipay/marketing/campaign/cash/status/modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignCashStatusModifyResponse {}

/// Response of `GET /v3/alipay/marketing/campaign/cash/list/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignCashListQueryResponse {
  /// Page size.
  #[serde(default)]
  pub page_size: String,
  /// Campaign list.
  #[serde(default)]
  pub camp_list: Vec<CashCampaignInfo>,
  /// Page index.
  #[serde(default)]
  pub page_index: String,
  /// Total size.
  #[serde(default)]
  pub total_size: String,
}

/// Response of `GET /v3/alipay/marketing/campaign/cash/detail/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignCashDetailQueryResponse {
  /// Crowd no.
  #[serde(default)]
  pub crowd_no: String,
  /// Coupon name.
  #[serde(default)]
  pub coupon_name: String,
  /// Prize message.
  #[serde(default)]
  pub prize_msg: String,
  /// Prize type.
  #[serde(default)]
  pub prize_type: String,
  /// Start time.
  #[serde(default)]
  pub start_time: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
  /// Total amount.
  #[serde(default)]
  pub total_amount: f64,
  /// Sent amount.
  #[serde(default)]
  pub send_amount: f64,
  /// Total count.
  #[serde(default)]
  pub total_num: i64,
  /// Sent count.
  #[serde(default)]
  pub total_count: i64,
  /// Original crowd no.
  #[serde(default)]
  pub origin_crowd_no: String,
  /// Campaign status.
  #[serde(default)]
  pub camp_status: String,
}

/// Response of `POST /v3/alipay/marketing/campaign/order/voucher/consult`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCampaignOrderVoucherConsultResponse {
  /// Optimal total promotion amount.
  #[serde(default)]
  pub optimal_total_promo_amount: Option<String>,
  /// Voucher consult list.
  #[serde(default)]
  pub voucher_consult_list: Vec<VoucherConsultInfo>,
}

/// Voucher consult info (v3).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoucherConsultInfo {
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
  /// Promotion amount.
  #[serde(default)]
  pub promo_amount: String,
  /// Whether optimal.
  #[serde(default)]
  pub optimal: bool,
  /// Threshold amount.
  #[serde(default)]
  pub threshold_amount: String,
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
  /// Promotion text.
  #[serde(default)]
  pub promo_text: String,
  /// Item promotion info.
  #[serde(default)]
  pub item_promo_info: Option<ItemPromoInfo>,
}

/// Item promotion info (v3).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ItemPromoInfo {
  /// Item name.
  #[serde(default)]
  pub item_name: String,
  /// Item consult list.
  #[serde(default)]
  pub item_consult_list: Vec<ItemConsultInfo>,
  /// Item description.
  #[serde(default)]
  pub item_desc: String,
  /// Item cover picture.
  #[serde(default)]
  pub item_cover_pic: String,
  /// Item detail picture list.
  #[serde(default)]
  pub item_detail_pic_list: Vec<String>,
}

/// Item consult info (v3).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ItemConsultInfo {
  /// Item id.
  #[serde(default)]
  pub item_id: String,
  /// Promotion amount.
  #[serde(default)]
  pub promo_amount: String,
  /// Promotion count.
  #[serde(default)]
  pub promo_count: String,
}

// ============================================================================
// Marketing — member card (会员卡 / v3)
// ============================================================================

/// Response of `POST /v3/alipay/marketing/card/template/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardTemplateCreateResponse {
  /// Template id.
  #[serde(default)]
  pub template_id: Option<String>,
}

/// Response of `GET /v3/alipay/marketing/card/template/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardTemplateQueryResponse {
  /// Access version.
  #[serde(default)]
  pub access_version: String,
  /// Template style info.
  #[serde(default)]
  pub template_style_info: Option<V3CardTemplateStyleInfo>,
  /// Card level configs.
  #[serde(default)]
  pub card_level_confs: Vec<V3CardLevelConf>,
  /// Template form config.
  #[serde(default)]
  pub template_form_config: Option<V3CardTemplateFormConfig>,
  /// SPI app id.
  #[serde(default)]
  pub spi_app_id: String,
}

/// v3 card template style info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3CardTemplateStyleInfo {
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

/// v3 card level config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3CardLevelConf {
  /// Level.
  #[serde(default)]
  pub level: String,
  /// Level show name.
  #[serde(default)]
  pub level_show_name: String,
  /// Level icon.
  #[serde(default)]
  pub level_icon: String,
  /// Level description.
  #[serde(default)]
  pub level_desc: String,
}

/// v3 card template form config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3CardTemplateFormConfig {
  /// Fields.
  #[serde(default)]
  pub fields: Option<V3CardTemplateFormFields>,
  /// Open card mini app id.
  #[serde(default)]
  pub open_card_mini_app_id: String,
}

/// v3 card template form fields.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3CardTemplateFormFields {
  /// Required fields.
  #[serde(default)]
  pub required: Vec<String>,
  /// Optional fields.
  #[serde(default)]
  pub optional: Vec<String>,
}

/// Response of `POST /v3/alipay/marketing/card/template/modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardTemplateModifyResponse {
  /// Template id.
  #[serde(default)]
  pub template_id: Option<String>,
}

/// Response of `POST /v3/alipay/marketing/card/formtemplate/set`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardFormTemplateSetResponse {}

/// Response of `POST /v3/alipay/marketing/card/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardQueryResponse {
  /// Card info.
  #[serde(default)]
  pub card_info: Option<V3CardInfo>,
  /// Schema URL.
  #[serde(default)]
  pub schema_url: String,
  /// Pass id.
  #[serde(default)]
  pub pass_id: String,
  /// Paid outer card info.
  #[serde(default)]
  pub paid_outer_card_info: Option<V3PaidOuterCardInfo>,
}

/// v3 card info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3CardInfo {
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
  /// Mdcode info.
  #[serde(default)]
  pub mdcode_info: Option<V3CardMdcodeInfo>,
  /// Front text list.
  #[serde(default)]
  pub front_text_list: Vec<V3CardFrontText>,
  /// Front image id.
  #[serde(default)]
  pub front_image_id: String,
}

/// v3 card mdcode info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3CardMdcodeInfo {
  /// Code status.
  #[serde(default)]
  pub code_status: String,
  /// Code value.
  #[serde(default)]
  pub code_value: String,
  /// Expire time.
  #[serde(default)]
  pub expire_time: String,
  /// Timestamp.
  #[serde(default)]
  pub time_stamp: i64,
}

/// v3 card front text.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3CardFrontText {
  /// Label.
  #[serde(default)]
  pub label: String,
  /// Value.
  #[serde(default)]
  pub value: String,
}

/// v3 paid outer card info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3PaidOuterCardInfo {
  /// Action.
  #[serde(default)]
  pub action: String,
  /// Purchase info.
  #[serde(default)]
  pub purchase_info: Option<V3PaidOuterCardPurchaseInfo>,
  /// Cycle info.
  #[serde(default)]
  pub cycle_info: Option<V3PaidOuterCardCycleInfo>,
}

/// v3 paid outer card purchase info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3PaidOuterCardPurchaseInfo {
  /// Source.
  #[serde(default)]
  pub source: String,
  /// Price.
  #[serde(default)]
  pub price: String,
  /// Action date.
  #[serde(default)]
  pub action_date: String,
  /// Out trade no.
  #[serde(default)]
  pub out_trade_no: String,
  /// Alipay trade no.
  #[serde(default)]
  pub alipay_trade_no: String,
}

/// v3 paid outer card cycle info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3PaidOuterCardCycleInfo {
  /// Open status.
  #[serde(default)]
  pub open_status: String,
  /// Close reason.
  #[serde(default)]
  pub close_reason: String,
  /// Cycle type.
  #[serde(default)]
  pub cycle_type: String,
  /// Alipay deduct scene.
  #[serde(default)]
  pub alipay_deduct_scene: String,
  /// Alipay deduct product code.
  #[serde(default)]
  pub alipay_deduct_product_code: String,
  /// Alipay deduct agreement.
  #[serde(default)]
  pub alipay_deduct_agreement: String,
}

/// Response of `POST /v3/alipay/marketing/card/update`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardUpdateResponse {
  /// Result code.
  #[serde(default)]
  pub result_code: Option<String>,
}

/// Response of `DELETE /v3/alipay/marketing/card/delete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardDeleteResponse {
  /// Biz serial no.
  #[serde(default)]
  pub biz_serial_no: Option<String>,
}

/// Response of `POST /v3/alipay/marketing/card/message/notify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingCardMessageNotifyResponse {
  /// Result code.
  #[serde(default)]
  pub result_code: Option<String>,
}

/// Response of `POST /v3/alipay/offline/material/image/upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OfflineMaterialImageUploadResponse {
  /// Image id.
  #[serde(default)]
  pub image_id: Option<String>,
  /// Image URL.
  #[serde(default)]
  pub image_url: Option<String>,
}

/// Response of `POST /v3/alipay/merchant/item/file/upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantItemFileUploadResponse {
  /// Material id.
  #[serde(default)]
  pub material_id: Option<String>,
  /// Material key.
  #[serde(default)]
  pub material_key: Option<String>,
}
