//! Wire models for the Alipay OpenAPI v3 endpoints used by this crate.
//!
//! Unlike openapi v2, v3 endpoints take and return flat JSON documents; there
//! is no `biz_content` envelope.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

// The v3 marketing APIs reuse the v2 voucher/campaign model shapes.
use crate::models::{
  ActivityBaseInfo, ActivityLiteInfo, AdConversionData, AppInfo, AppItemInfo, CashCampaignInfo,
  ConsultResultInfo, DeliveryActivityContent, DeliveryCityCodeRule, FailVoucherCodeDetail, GoodsInfo,
  ShopInfo, UserVoucherBaseInfo, UserVoucherInfo, VoucherAvailableScopeInfo, VoucherAvailableScopeResultInfo,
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

// ============================================================================
// Member / user (会员 / 用户授权 / 协议) models
// ============================================================================

/// Response of `POST /v3/alipay/system/oauth/token`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SystemOauthTokenResponse {
  /// Access token.
  #[serde(default)]
  pub access_token: Option<String>,
  /// Refresh token.
  #[serde(default)]
  pub refresh_token: Option<String>,
  /// Union id.
  #[serde(default)]
  pub union_id: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
  /// User id (legacy).
  #[serde(default)]
  pub user_id: Option<String>,
  /// Refresh token expiry in seconds.
  #[serde(default)]
  pub re_expires_in: Option<i64>,
  /// Auth start time.
  #[serde(default)]
  pub auth_start: Option<String>,
  /// Access token expiry in seconds.
  #[serde(default)]
  pub expires_in: Option<i64>,
}

/// Response of `POST /v3/alipay/user/certify/open/initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserCertifyOpenInitializeResponse {
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
}

/// Response of `GET /v3/alipay/user/certify/open/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserCertifyOpenQueryResponse {
  /// Passed flag.
  #[serde(default)]
  pub passed: Option<String>,
  /// Identity info (JSON string).
  #[serde(default)]
  pub identity_info: Option<String>,
  /// Material info (JSON string).
  #[serde(default)]
  pub material_info: Option<String>,
  /// Fail reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
}

/// Response of `POST /v3/alipay/user/info/share`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserInfoShareResponse {
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
  /// Avatar.
  #[serde(default)]
  pub avatar: Option<String>,
  /// City.
  #[serde(default)]
  pub city: Option<String>,
  /// Nick name.
  #[serde(default)]
  pub nick_name: Option<String>,
  /// Province.
  #[serde(default)]
  pub province: Option<String>,
  /// Gender.
  #[serde(default)]
  pub gender: Option<String>,
  /// Address.
  #[serde(default)]
  pub address: Option<String>,
  /// Age.
  #[serde(default)]
  pub age: Option<String>,
  /// Area.
  #[serde(default)]
  pub area: Option<String>,
  /// Business scope.
  #[serde(default)]
  pub business_scope: Option<String>,
  /// Cert no.
  #[serde(default)]
  pub cert_no: Option<String>,
  /// Cert type.
  #[serde(default)]
  pub cert_type: Option<String>,
  /// College name.
  #[serde(default)]
  pub college_name: Option<String>,
  /// Country code.
  #[serde(default)]
  pub country_code: Option<String>,
  /// Degree.
  #[serde(default)]
  pub degree: Option<String>,
  /// Display name.
  #[serde(default)]
  pub display_name: Option<String>,
  /// Email.
  #[serde(default)]
  pub email: Option<String>,
  /// Institution or corporation.
  #[serde(default)]
  pub inst_or_corp: Option<String>,
  /// Is adult.
  #[serde(default)]
  pub is_adult: Option<String>,
  /// Is balance frozen.
  #[serde(default)]
  pub is_balance_frozen: Option<String>,
  /// Is blocked.
  #[serde(default)]
  pub is_blocked: Option<String>,
  /// Is certified.
  #[serde(default)]
  pub is_certified: Option<String>,
  /// Member grade.
  #[serde(default)]
  pub member_grade: Option<String>,
  /// Mobile.
  #[serde(default)]
  pub mobile: Option<String>,
  /// Organization code.
  #[serde(default)]
  pub organization_code: Option<String>,
  /// Person birthday.
  #[serde(default)]
  pub person_birthday: Option<String>,
  /// Person birthday without year.
  #[serde(default)]
  pub person_birthday_without_year: Option<String>,
  /// Phone.
  #[serde(default)]
  pub phone: Option<String>,
  /// User name.
  #[serde(default)]
  pub user_name: Option<String>,
  /// User status.
  #[serde(default)]
  pub user_status: Option<String>,
  /// User type.
  #[serde(default)]
  pub user_type: Option<String>,
}

/// Response of `GET /v3/alipay/open/auth/userauth/relationship/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAuthRelationshipQueryResponse {
  /// Query detail (JSON string).
  #[serde(default)]
  pub query_detail: Option<String>,
}

/// One de-authorized detail entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3DelOauthDetail {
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

/// Response of `POST /v3/alipay/user/deloauth/detail/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserDelOauthDetailQueryResponse {
  /// Details.
  #[serde(default)]
  pub details: Vec<V3DelOauthDetail>,
}

/// One execution plan of an agreement.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExecutionPlan {
  /// Single amount.
  #[serde(default)]
  pub single_amount: String,
  /// Period id.
  #[serde(default)]
  pub period_id: String,
  /// Execute time.
  #[serde(default)]
  pub execute_time: String,
  /// Latest execute time.
  #[serde(default)]
  pub latest_execute_time: String,
}

/// Response of `GET /v3/alipay/user/agreement/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAgreementQueryResponse {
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
  /// Zm open id.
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
  /// Execution plans.
  #[serde(default)]
  pub execution_plans: Vec<ExecutionPlan>,
}

/// Response of `POST /v3/alipay/user/agreement/unsign`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserAgreementUnsignResponse {}

// ============================================================================
// Royalty relation & rate (分账关系 / 分账比例) models
// ============================================================================

/// Response of `POST /v3/alipay/trade/royalty/relation/bind` and `unbind`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeRelationResponse {
  /// Result code.
  #[serde(default)]
  pub result_code: Option<String>,
}

/// One royalty receiver.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3Receiver {
  /// Receiver type (`userId` / `loginName` / `openId`).
  #[serde(default, rename = "type")]
  pub receiver_type: String,
  /// Account.
  #[serde(default)]
  pub account: String,
  /// Account open id.
  #[serde(default)]
  pub account_open_id: String,
  /// Memo.
  #[serde(default)]
  pub memo: String,
  /// Login name.
  #[serde(default)]
  pub login_name: String,
  /// Bind login name.
  #[serde(default)]
  pub bind_login_name: String,
}

/// Response of `POST /v3/alipay/trade/royalty/relation/batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeRelationBatchQueryResponse {
  /// Result code.
  #[serde(default)]
  pub result_code: Option<String>,
  /// Receiver list.
  #[serde(default)]
  pub receiver_list: Vec<V3Receiver>,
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

/// Response of `GET /v3/alipay/trade/royalty/rate/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeRoyaltyRateQueryResponse {
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
  /// Max ratio.
  #[serde(default)]
  pub max_ratio: Option<i64>,
}

/// Response of `GET /v3/alipay/trade/order/onsettle/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeOrderOnSettleQueryResponse {
  /// Unsettled amount.
  #[serde(default)]
  pub unsettled_amount: Option<String>,
}

/// Response of `POST /v3/alipay/trade/orderinfo/sync`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeOrderInfoSyncResponse {
  /// Trade no.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Out trade no.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Buyer user id.
  #[serde(default)]
  pub buyer_user_id: Option<String>,
  /// Buyer open id.
  #[serde(default)]
  pub buyer_open_id: Option<String>,
}

// ============================================================================
// Fund auth / account / quota / multistep transfer (资金授权 / 账户 / 额度 / 多步转账) models
// ============================================================================

/// Response of `POST /v3/alipay/fund/auth/operation/detail/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOperationDetailQueryResponse {
  /// Auth no.
  #[serde(default)]
  pub auth_no: Option<String>,
  /// Out order no.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Order status.
  #[serde(default)]
  pub order_status: Option<String>,
  /// Total freeze amount.
  #[serde(default)]
  pub total_freeze_amount: Option<String>,
  /// Rest amount.
  #[serde(default)]
  pub rest_amount: Option<String>,
  /// Total pay amount.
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
  /// Payer open id.
  #[serde(default)]
  pub payer_open_id: Option<String>,
  /// Extra param.
  #[serde(default)]
  pub extra_param: Option<String>,
  /// Operation id.
  #[serde(default)]
  pub operation_id: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Amount.
  #[serde(default)]
  pub amount: Option<String>,
  /// Operation type.
  #[serde(default)]
  pub operation_type: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
  /// Remark.
  #[serde(default)]
  pub remark: Option<String>,
  /// Create time.
  #[serde(default)]
  pub gmt_create: Option<String>,
  /// Trans time.
  #[serde(default)]
  pub gmt_trans: Option<String>,
  /// Pre auth type.
  #[serde(default)]
  pub pre_auth_type: Option<String>,
  /// Trans currency.
  #[serde(default)]
  pub trans_currency: Option<String>,
  /// Total freeze credit amount.
  #[serde(default)]
  pub total_freeze_credit_amount: Option<String>,
  /// Total freeze fund amount.
  #[serde(default)]
  pub total_freeze_fund_amount: Option<String>,
  /// Total pay credit amount.
  #[serde(default)]
  pub total_pay_credit_amount: Option<String>,
  /// Total pay fund amount.
  #[serde(default)]
  pub total_pay_fund_amount: Option<String>,
  /// Rest credit amount.
  #[serde(default)]
  pub rest_credit_amount: Option<String>,
  /// Rest fund amount.
  #[serde(default)]
  pub rest_fund_amount: Option<String>,
  /// Credit amount.
  #[serde(default)]
  pub credit_amount: Option<String>,
  /// Fund amount.
  #[serde(default)]
  pub fund_amount: Option<String>,
  /// Credit merchant ext.
  #[serde(default)]
  pub credit_merchant_ext: Option<String>,
}

/// Response of `POST /v3/alipay/fund/auth/order/freeze`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOrderFreezeResponse {
  /// Auth no.
  #[serde(default)]
  pub auth_no: Option<String>,
  /// Out order no.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Operation id.
  #[serde(default)]
  pub operation_id: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Amount.
  #[serde(default)]
  pub amount: Option<String>,
  /// Payer user id.
  #[serde(default)]
  pub payer_user_id: Option<String>,
  /// Payer open id.
  #[serde(default)]
  pub payer_open_id: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
  /// Payer logon id.
  #[serde(default)]
  pub payer_logon_id: Option<String>,
  /// Trans time.
  #[serde(default)]
  pub gmt_trans: Option<String>,
  /// Pre auth type.
  #[serde(default)]
  pub pre_auth_type: Option<String>,
  /// Trans currency.
  #[serde(default)]
  pub trans_currency: Option<String>,
  /// Credit amount.
  #[serde(default)]
  pub credit_amount: Option<String>,
  /// Fund amount.
  #[serde(default)]
  pub fund_amount: Option<String>,
}

/// Response of `POST /v3/alipay/fund/auth/order/unfreeze`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOrderUnfreezeResponse {
  /// Auth no.
  #[serde(default)]
  pub auth_no: Option<String>,
  /// Out order no.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Operation id.
  #[serde(default)]
  pub operation_id: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Amount.
  #[serde(default)]
  pub amount: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
  /// Trans time.
  #[serde(default)]
  pub gmt_trans: Option<String>,
  /// Credit amount.
  #[serde(default)]
  pub credit_amount: Option<String>,
  /// Fund amount.
  #[serde(default)]
  pub fund_amount: Option<String>,
}

/// Response of `POST /v3/alipay/fund/auth/order/voucher/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAuthOrderVoucherCreateResponse {
  /// Out order no.
  #[serde(default)]
  pub out_order_no: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Code type.
  #[serde(default)]
  pub code_type: Option<String>,
  /// Code value.
  #[serde(default)]
  pub code_value: Option<String>,
  /// Code URL.
  #[serde(default)]
  pub code_url: Option<String>,
}

/// Response of `GET /v3/alipay/fund/account/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAccountQueryResponse {
  /// Available amount.
  #[serde(default)]
  pub available_amount: Option<String>,
  /// Freeze amount.
  #[serde(default)]
  pub freeze_amount: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Amount detail.
  #[serde(default)]
  pub amount_detail: Option<FundAmountDetail>,
}

/// Fund amount detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAmountDetail {
  /// Acs.
  #[serde(default)]
  pub acs: String,
  /// Bank.
  #[serde(default)]
  pub bank: String,
}

/// Response of `GET /v3/alipay/fund/quota/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundQuotaQueryResponse {
  /// To corporate daily available amount.
  #[serde(default)]
  pub to_corporate_daily_available_amount: Option<String>,
  /// To private daily available amount.
  #[serde(default)]
  pub to_private_daily_available_amount: Option<String>,
  /// To corporate monthly available amount.
  #[serde(default)]
  pub to_corporate_monthly_available_amount: Option<String>,
  /// To private monthly available amount.
  #[serde(default)]
  pub to_private_monthly_available_amount: Option<String>,
}

/// Response of `POST /v3/alipay/fund/trans/multistep/transfer`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransMultistepTransferResponse {
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Order status.
  #[serde(default)]
  pub order_status: Option<String>,
}

/// One order detail of a multistep transfer.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MultistepOrderDetail {
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: String,
  /// Request user id.
  #[serde(default)]
  pub request_user_id: String,
  /// Open id.
  #[serde(default)]
  pub open_id: String,
  /// Order id.
  #[serde(default)]
  pub order_id: String,
  /// Amount.
  #[serde(default)]
  pub amount: String,
  /// Payer info (raw JSON).
  #[serde(default)]
  pub payer_info: Option<Value>,
  /// Payee info (raw JSON).
  #[serde(default)]
  pub payee_info: Option<Value>,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Payment time.
  #[serde(default)]
  pub gmt_pay: String,
  /// Order title.
  #[serde(default)]
  pub order_title: String,
  /// Order seq.
  #[serde(default)]
  pub order_seq: i64,
  /// Remark.
  #[serde(default)]
  pub remark: String,
}

/// Response of `POST /v3/alipay/fund/trans/multistep/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransMultistepQueryResponse {
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Request user id.
  #[serde(default)]
  pub request_user_id: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Total count.
  #[serde(default)]
  pub total_count: Option<String>,
  /// Remark.
  #[serde(default)]
  pub remark: Option<String>,
  /// Order details.
  #[serde(default)]
  pub order_details: Vec<MultistepOrderDetail>,
}

/// Response of `POST /v3/alipay/fund/trans/refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransRefundResponse {
  /// Refund order id.
  #[serde(default)]
  pub refund_order_id: Option<String>,
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
  /// Refund amount.
  #[serde(default)]
  pub refund_amount: Option<String>,
  /// Refund date.
  #[serde(default)]
  pub refund_date: Option<String>,
}

// ============================================================================
// Face verification / two-meta checks / OCR (v3) models
// ============================================================================

/// Meta info of a face verification response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MetaInfo {
  /// Device type.
  #[serde(default)]
  pub device_type: String,
}

/// Response of `POST /v3/datadigital/fincloud/generalsaas/face/verification/initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceVerificationInitializeResponse {
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
  /// Web URL.
  #[serde(default)]
  pub web_url: Option<String>,
}

/// Response of `GET /v3/datadigital/fincloud/generalsaas/face/verification/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceVerificationQueryResponse {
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
  /// Meta info.
  #[serde(default)]
  pub meta_info: Option<MetaInfo>,
}

/// Response of `POST /v3/datadigital/fincloud/generalsaas/face/certify/initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceCertifyInitializeResponse {
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
}

/// Response of `POST /v3/datadigital/fincloud/generalsaas/face/certify/verify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceCertifyVerifyResponse {
  /// Certify URL.
  #[serde(default)]
  pub certify_url: Option<String>,
}

/// Response of `GET /v3/datadigital/fincloud/generalsaas/face/certify/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceCertifyQueryResponse {
  /// Passed flag.
  #[serde(default)]
  pub passed: Option<String>,
}

/// Response of `POST /v3/datadigital/fincloud/generalsaas/face/source/certify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceSourceCertifyResponse {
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

/// Response of `POST /v3/datadigital/fincloud/generalsaas/face/check/initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceCheckInitializeResponse {
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
  /// Web URL.
  #[serde(default)]
  pub web_url: Option<String>,
}

/// Response of `GET /v3/datadigital/fincloud/generalsaas/face/check/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FaceCheckQueryResponse {
  /// Certify state.
  #[serde(default)]
  pub certify_state: Option<String>,
  /// Quality.
  #[serde(default)]
  pub quality: Option<String>,
  /// Alive photo.
  #[serde(default)]
  pub alive_photo: Option<String>,
  /// Meta info.
  #[serde(default)]
  pub meta_info: Option<MetaInfo>,
}

/// Response of `POST /v3/datadigital/fincloud/generalsaas/twometa/check`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IDCardTwoMetaCheckResponse {
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
  /// Match result.
  #[serde(default)]
  pub r#match: Option<String>,
}

/// Response of `POST /v3/datadigital/fincloud/generalsaas/bankcard/check`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BankCardCheckResponse {
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
  /// Match result.
  #[serde(default)]
  pub r#match: Option<String>,
  /// Detail.
  #[serde(default)]
  pub detail: Option<String>,
}

/// Response of `POST /v3/datadigital/fincloud/generalsaas/mobilethreemeta/simple/check`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MobileThreeMetaSimpleCheckResponse {
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
  /// Match result.
  #[serde(default)]
  pub r#match: Option<String>,
  /// ISP.
  #[serde(default)]
  pub isp: Option<String>,
  /// Detail.
  #[serde(default)]
  pub detail: Option<String>,
}

/// Response of `POST /v3/datadigital/fincloud/generalsaas/mobilethreemeta/detail/check`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MobileThreeMetaDetailCheckResponse {
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
  /// Match result.
  #[serde(default)]
  pub r#match: Option<String>,
  /// ISP.
  #[serde(default)]
  pub isp: Option<String>,
  /// Detail.
  #[serde(default)]
  pub detail: Option<String>,
}

/// Response of `POST /v3/datadigital/fincloud/generalsaas/ocr/server/detect`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OcrServerDetectResponse {
  /// OCR data.
  #[serde(default)]
  pub ocr_data: Option<String>,
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
}

/// Response of `POST /v3/datadigital/fincloud/generalsaas/ocr/mobile/initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OcrMobileInitializeResponse {
  /// Certify id.
  #[serde(default)]
  pub certify_id: Option<String>,
}

// ============================================================================
// ZmGo (芝麻 GO v3) models
// ============================================================================

/// Response of `PUT /v3/zhima/credit/pe/zmgo/preorder/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoPreorderCreateResponse {
  /// Order string.
  #[serde(default)]
  pub order_str: Option<String>,
}

/// Response of `POST /v3/zhima/merchant/zmgo/cumulate/sync`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoCumulateSyncResponse {
  /// Agreement id.
  #[serde(default)]
  pub agreement_id: Option<String>,
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Fail reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
}

/// Response of `GET /v3/zhima/merchant/zmgo/cumulate/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoCumulateQueryResponse {
  /// Agreement id.
  #[serde(default)]
  pub agreement_id: Option<String>,
  /// Aggregated amount.
  #[serde(default)]
  pub aggr_amount: i64,
  /// Aggregated times.
  #[serde(default)]
  pub aggr_times: i64,
  /// Aggregated discount amount.
  #[serde(default)]
  pub aggr_discount_amount: i64,
  /// Page no.
  #[serde(default)]
  pub page_no: i64,
  /// Page size.
  #[serde(default)]
  pub page_size: i64,
}

/// Response of `POST /v3/zhima/credit/pe/zmgo/settle/apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoSettleApplyResponse {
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
  /// Fail reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
}

/// Response of `POST /v3/zhima/credit/pe/zmgo/settle/refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoSettleRefundResponse {
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Withhold plan no.
  #[serde(default)]
  pub withhold_plan_no: Option<String>,
  /// Refund amount.
  #[serde(default)]
  pub refund_amount: Option<String>,
  /// Refund opt no.
  #[serde(default)]
  pub refund_opt_no: Option<String>,
  /// Fail reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Retry flag.
  #[serde(default)]
  pub retry: bool,
}

/// Response of `GET /v3/zhima/credit/pe/zmgo/agreement/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoAgreementQueryResponse {
  /// Agreement id.
  #[serde(default)]
  pub agreement_id: Option<String>,
  /// Agreement name.
  #[serde(default)]
  pub agreement_name: Option<String>,
  /// Agreement status.
  #[serde(default)]
  pub agreement_status: Option<String>,
  /// Biz type.
  #[serde(default)]
  pub biz_type: Option<String>,
  /// Sign time.
  #[serde(default)]
  pub sign_time: Option<String>,
  /// Start time.
  #[serde(default)]
  pub start_time: Option<String>,
}

/// Response of `POST /v3/zhima/credit/pe/zmgo/agreement/unsign`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoAgreementUnsignResponse {
  /// Agreement id.
  #[serde(default)]
  pub agreement_id: Option<String>,
  /// Withhold plan no.
  #[serde(default)]
  pub withhold_plan_no: Option<String>,
}

/// Response of `POST /v3/zhima/merchant/zmgo/template/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoTemplateCreateResponse {
  /// Template no.
  #[serde(default)]
  pub template_no: Option<String>,
}

/// Basic config of a ZmGo template query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoTemplateBasicConfig {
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

/// Obligation config of a ZmGo template query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoTemplateObligationConfig {
  /// Obligation template.
  #[serde(default)]
  pub obligation_template: String,
  /// Obligation times.
  #[serde(default)]
  pub obligation_times: String,
  /// Obligation amount.
  #[serde(default)]
  pub obligation_amount: f64,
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

/// Right config of a ZmGo template query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoTemplateRightConfig {
  /// Custom benefit description.
  #[serde(default)]
  pub custom_benefit_desc: String,
  /// Custom sub benefit description.
  #[serde(default)]
  pub custom_sub_benefit_desc: String,
  /// Cumulative preferential redirect schema.
  #[serde(default)]
  pub cumulative_preferential_redirect_schema: String,
}

/// Open config of a ZmGo template query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct ZmGoTemplateOpenConfig {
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
  /// Whether to show sign success page.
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
pub struct ZmGoCycleFlexWithholdConfig {
  /// Total period count.
  #[serde(default)]
  pub cycle_flex_withhold_total_period_count: i64,
  /// Max price.
  #[serde(default)]
  pub cycle_flex_withhold_max_price: f64,
  /// Fee name.
  #[serde(default)]
  pub cycle_flex_withhold_fee_name: String,
}

/// Cycle withhold config.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct ZmGoCycleWithholdConfig {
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

/// Settlement config of a ZmGo template query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoTemplateSettlementConfig {
  /// Settlement type.
  #[serde(default)]
  pub settlement_type: String,
  /// Custom fee name.
  #[serde(default)]
  pub custom_fee_name: String,
  /// Cycle flex withhold config.
  #[serde(default)]
  pub cycle_flex_withhold_config: Option<ZmGoCycleFlexWithholdConfig>,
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
  pub cycle_withhold_config: Option<ZmGoCycleWithholdConfig>,
}

/// Quit config of a ZmGo template query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoTemplateQuitConfig {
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

/// Ext config of a ZmGo template query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoTemplateExtConfig {
  /// Text content fill rule id.
  #[serde(default)]
  pub text_content_fill_rule_id: String,
  /// Text content fill variable.
  #[serde(default)]
  pub text_content_fill_variable: String,
}

/// Response of `GET /v3/zhima/merchant/zmgo/template/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZmGoTemplateQueryResponse {
  /// Basic config.
  #[serde(default)]
  pub basic_config: Option<ZmGoTemplateBasicConfig>,
  /// Obligation config.
  #[serde(default)]
  pub obligation_config: Option<ZmGoTemplateObligationConfig>,
  /// Right config.
  #[serde(default)]
  pub right_config: Option<ZmGoTemplateRightConfig>,
  /// Open config.
  #[serde(default)]
  pub open_config: Option<ZmGoTemplateOpenConfig>,
  /// Settlement config.
  #[serde(default)]
  pub settlement_config: Option<ZmGoTemplateSettlementConfig>,
  /// Quit config.
  #[serde(default)]
  pub quit_config: Option<ZmGoTemplateQuitConfig>,
  /// Ext config.
  #[serde(default)]
  pub ext_config: Option<ZmGoTemplateExtConfig>,
}

// ============================================================================
// Ad (v3) models
// ============================================================================

/// Response of `POST /v3/alipay/data/dataservice/ad/conversion/upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdConversionUploadResponse {}

/// One ad report data entry (v3).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdReportData {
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
  /// Group name.
  #[serde(default)]
  pub group_name: String,
  /// Group id.
  #[serde(default)]
  pub group_id: String,
  /// Order name.
  #[serde(default)]
  pub order_name: String,
  /// Order id.
  #[serde(default)]
  pub order_id: String,
  /// Creative name.
  #[serde(default)]
  pub creative_name: String,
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
  /// Conversion data list.
  #[serde(default)]
  pub conversion_data_list: Vec<AdConversionData>,
}

/// Response of `POST /v3/alipay/data/dataservice/ad/reportdata/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdReportdataQueryResponse {
  /// Data list.
  #[serde(default)]
  pub data_list: Vec<AdReportData>,
  /// Total count.
  #[serde(default)]
  pub total: i64,
}

/// One property of a promote page.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdProperty {
  /// Key.
  #[serde(default)]
  pub key: String,
  /// Name.
  #[serde(default)]
  pub name: String,
  /// Type.
  #[serde(default)]
  pub r#type: String,
}

/// One promote page.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdPromotepage {
  /// Id.
  #[serde(default)]
  pub id: i64,
  /// Type.
  #[serde(default)]
  pub r#type: String,
  /// Name.
  #[serde(default)]
  pub name: String,
  /// Create time.
  #[serde(default)]
  pub gmt_create: String,
  /// Property list.
  #[serde(default)]
  pub property_list: Vec<AdProperty>,
}

/// Response of `GET /v3/alipay/data/dataservice/ad/promotepage/batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdPromotepageBatchqueryResponse {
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
  pub list: Vec<AdPromotepage>,
}

/// One property of promote page lead data.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdPropertyData {
  /// Key.
  #[serde(default)]
  pub key: String,
  /// Name.
  #[serde(default)]
  pub name: String,
  /// Value.
  #[serde(default)]
  pub value: String,
  /// Type.
  #[serde(default)]
  pub r#type: String,
}

/// One promote page lead datum.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdPromotepageData {
  /// Biz no.
  #[serde(default)]
  pub biz_no: String,
  /// Property list.
  #[serde(default)]
  pub property_list: Vec<AdPropertyData>,
  /// Encrypted uid.
  #[serde(default)]
  pub encrypt_uid: String,
}

/// Response of `GET /v3/alipay/data/dataservice/ad/promotepage/download`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdPromotepageDownloadResponse {
  /// Conversion id.
  #[serde(default)]
  pub conversion_id: Option<String>,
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
  pub list: Vec<AdPromotepageData>,
}

/// Response of `POST /v3/alipay/data/dataservice/xlight/task/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct XlightTaskQueryResponse {
  /// Task status.
  #[serde(default)]
  pub task_status: Option<String>,
  /// Task result.
  #[serde(default)]
  pub task_result: Option<String>,
  /// Task reward amount.
  #[serde(default)]
  pub task_reward_amount: Option<String>,
}

/// One ad consume history entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdConsumehistoryData {
  /// Biz date.
  #[serde(default)]
  pub biz_date: String,
  /// Principal name.
  #[serde(default)]
  pub principal_name: String,
  /// Alipay account.
  #[serde(default)]
  pub alipay_account: String,
  /// Sell mode name.
  #[serde(default)]
  pub sell_mode_name: String,
  /// Scene type name.
  #[serde(default)]
  pub scene_type_name: String,
  /// Cut amount formatted.
  #[serde(default)]
  pub cut_amount_format: String,
  /// Cash amount formatted.
  #[serde(default)]
  pub cash_amount_format: String,
  /// Credit amount formatted.
  #[serde(default)]
  pub credit_amount_format: String,
  /// Red packet amount formatted.
  #[serde(default)]
  pub red_packet_amount_format: String,
  /// Rebate red packet amount formatted.
  #[serde(default)]
  pub rebate_red_packet_amount_format: String,
}

/// Response of `POST /v3/alipay/data/dataservice/ad/consumehistory/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdConsumehistoryQueryResponse {
  /// Data list.
  #[serde(default)]
  pub data_list: Vec<AdConsumehistoryData>,
  /// Total count.
  #[serde(default)]
  pub total: i64,
}

/// Response of `POST /v3/alipay/data/dataservice/product/landinginfo/createormodify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProductLandinginfoCreateOrModifyResponse {
  /// Item id.
  #[serde(default)]
  pub item_id: Option<String>,
  /// Out item id.
  #[serde(default)]
  pub out_item_id: Option<String>,
}

/// Landing info detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProductLandingInfo {
  /// Landing id.
  #[serde(default)]
  pub landing_id: String,
  /// Landing name.
  #[serde(default)]
  pub landing_name: String,
  /// Landing URL.
  #[serde(default)]
  pub landing_url: String,
  /// Landing type.
  #[serde(default)]
  pub landing_type: String,
  /// Picture info list.
  #[serde(default)]
  pub pic_info_list: Vec<String>,
  /// Landing actions (raw JSON).
  #[serde(default)]
  pub landing_act: Vec<Value>,
  /// Product videos (raw JSON).
  #[serde(default)]
  pub product_videos: Vec<Value>,
}

/// Response of `POST /v3/alipay/data/dataservice/product/landinginfo/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProductLandinginfoQueryResponse {
  /// Item id.
  #[serde(default)]
  pub item_id: Option<String>,
  /// Out item id.
  #[serde(default)]
  pub out_item_id: Option<String>,
  /// Landing info.
  #[serde(default)]
  pub landing: Option<ProductLandingInfo>,
}

/// One agent report data entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdAgentReportData {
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
  /// Group name.
  #[serde(default)]
  pub group_name: String,
  /// Group id.
  #[serde(default)]
  pub group_id: String,
  /// Order name.
  #[serde(default)]
  pub order_name: String,
  /// Order id.
  #[serde(default)]
  pub order_id: String,
  /// Creative name.
  #[serde(default)]
  pub creative_name: String,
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
  /// Cost formatted.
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
  /// Conversion data list.
  #[serde(default)]
  pub conversion_data_list: Vec<AdConversionData>,
}

/// Response of `POST /v3/alipay/data/dataservice/ad/agentreportdata/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdAgentreportdataQueryResponse {
  /// Data list.
  #[serde(default)]
  pub data_list: Vec<AdAgentReportData>,
  /// Total count.
  #[serde(default)]
  pub total: i64,
}

// ============================================================================
// Ant merchant shop (v3) models
// ============================================================================

/// Business address (v3).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3BusinessAddress {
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
  /// Type.
  #[serde(default)]
  pub r#type: String,
}

/// Business hours (v3).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3BusinessTime {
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

/// Response of `POST /v3/ant/merchant/shop`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantShopCreateResponse {
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Existing shop id.
  #[serde(default)]
  pub exist_shop_id: Option<String>,
}

/// Response of `GET /v3/ant/merchant/shop`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantShopQueryResponse {
  /// Business address.
  #[serde(default)]
  pub business_address: Option<V3BusinessAddress>,
  /// Shop category.
  #[serde(default)]
  pub shop_category: String,
  /// Store id.
  #[serde(default)]
  pub store_id: String,
  /// Shop type.
  #[serde(default)]
  pub shop_type: String,
  /// IP role id.
  #[serde(default)]
  pub ip_role_id: String,
  /// Shop name.
  #[serde(default)]
  pub shop_name: String,
  /// Shop id.
  #[serde(default)]
  pub shop_id: String,
  /// Contact phone.
  #[serde(default)]
  pub contact_phone: String,
  /// Contact mobile.
  #[serde(default)]
  pub contact_mobile: String,
  /// Cert no.
  #[serde(default)]
  pub cert_no: String,
  /// Outdoor images.
  #[serde(default)]
  pub out_door_images: Vec<String>,
  /// Cert type.
  #[serde(default)]
  pub cert_type: String,
  /// Cert name.
  #[serde(default)]
  pub cert_name: String,
  /// Cert image.
  #[serde(default)]
  pub cert_image: String,
  /// Legal name.
  #[serde(default)]
  pub legal_name: String,
  /// Legal cert no.
  #[serde(default)]
  pub legal_cert_no: String,
  /// License auth letter image.
  #[serde(default)]
  pub license_auth_letter_image: String,
  /// Settlement alipay logon id.
  #[serde(default)]
  pub settle_alipay_logon_id: String,
  /// Ext infos (raw JSON).
  #[serde(default)]
  pub ext_infos: Vec<Value>,
  /// Business time.
  #[serde(default)]
  pub business_time: Vec<V3BusinessTime>,
  /// Contact infos (raw JSON).
  #[serde(default)]
  pub contact_infos: Vec<Value>,
  /// Memo.
  #[serde(default)]
  pub memo: String,
  /// Brand id.
  #[serde(default)]
  pub brand_id: String,
  /// Scene.
  #[serde(default)]
  pub scene: String,
  /// Alipay poiid.
  #[serde(default)]
  pub alipay_poiid: String,
  /// New shop category.
  #[serde(default)]
  pub new_shop_category: String,
  /// Shop info status.
  #[serde(default)]
  pub shop_info_status: String,
  /// Shop recommend info (raw JSON).
  #[serde(default)]
  pub shop_recommend_info: Option<Value>,
}

/// Response of `PATCH /v3/ant/merchant/shop`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantShopModifyResponse {
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
}

/// Response of `PATCH /v3/ant/merchant/shop/close`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantShopCloseResponse {}

/// Response of `GET /v3/ant/merchant/order/{order_id}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantOrderQueryResponse {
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

/// One shop info in a page query response (v3).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3AntShopInfo {
  /// Shop id.
  #[serde(default)]
  pub shop_id: String,
  /// Business address.
  #[serde(default)]
  pub business_address: Option<V3BusinessAddress>,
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
  pub business_time: Vec<V3BusinessTime>,
  /// Shop status.
  #[serde(default)]
  pub shop_status: String,
  /// Shop info status.
  #[serde(default)]
  pub shop_info_status: String,
}

/// Response of `GET /v3/ant/merchant/shop/pagequery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantShopPageQueryResponse {
  /// Shop infos.
  #[serde(default)]
  pub shop_infos: Vec<V3AntShopInfo>,
  /// Total pages.
  #[serde(default)]
  pub total_pages: i64,
  /// Alipay poiid.
  #[serde(default)]
  pub alipay_poiid: Option<String>,
}

/// Response of `POST /v3/ant/merchant/indirect/image`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantExpandIndirectImageUploadResponse {
  /// Image id.
  #[serde(default)]
  pub image_id: Option<String>,
}

/// One MCC info (v3).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3MccInfo {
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

/// Response of `GET /v3/ant/merchant/mcc/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantExpandMccQueryResponse {
  /// MCC info list.
  #[serde(default)]
  pub mcc_info_list: Vec<V3MccInfo>,
}

/// Response of `POST /v3/ant/merchant/expand/shop/receiptaccount/save`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AntMerchantExpandShopReceiptAccountSaveResponse {}

// ============================================================================
// Mini app version management (小程序版本管理) models
// ============================================================================

/// Response of `POST /v3/alipay/open/mini/version/audited/cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionAuditedCancelResponse {}

/// Response of `POST /v3/alipay/open/mini/version/gray/online`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionGrayOnlineResponse {}

/// Response of `POST /v3/alipay/open/mini/version/gray/cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionGrayCancelResponse {}

/// Response of `POST /v3/alipay/open/mini/version/online`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionOnlineResponse {}

/// Response of `POST /v3/alipay/open/mini/version/offline`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionOfflineResponse {}

/// Response of `POST /v3/alipay/open/mini/version/rollback`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionRollbackResponse {}

/// Response of `POST /v3/alipay/open/mini/version/delete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionDeleteResponse {}

/// Response of `POST /v3/alipay/open/mini/version/audit/apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionAuditApplyResponse {
  /// Speed up.
  #[serde(default)]
  pub speed_up: Option<String>,
  /// Speed up memo.
  #[serde(default)]
  pub speed_up_memo: Option<String>,
}

/// Response of `POST /v3/alipay/open/mini/version/upload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionUploadResponse {
  /// Build status.
  #[serde(default)]
  pub build_status: Option<String>,
  /// Need rotation.
  #[serde(default)]
  pub need_rotation: Option<String>,
  /// Create status.
  #[serde(default)]
  pub create_status: Option<String>,
  /// Version created.
  #[serde(default)]
  pub version_created: Option<String>,
}

/// One template usage entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TemplateUsageInfo {
  /// Mini app id.
  #[serde(default)]
  pub mini_app_id: String,
  /// App version.
  #[serde(default)]
  pub app_version: String,
}

/// Response of `GET /v3/alipay/open/mini/template/usage/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniTemplateUsageQueryResponse {
  /// Template usage info list.
  #[serde(default)]
  pub template_usage_info_list: Vec<TemplateUsageInfo>,
}

/// Response of `GET /v3/alipay/open/mini/version/build/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionBuildQueryResponse {
  /// Need rotation.
  #[serde(default)]
  pub need_rotation: Option<String>,
  /// Create status.
  #[serde(default)]
  pub create_status: Option<String>,
}

/// Response of `GET /v3/alipay/open/mini/version/detail/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionDetailQueryResponse {
  /// App version.
  #[serde(default)]
  pub app_version: Option<String>,
  /// App name.
  #[serde(default)]
  pub app_name: Option<String>,
  /// App english name.
  #[serde(default)]
  pub app_english_name: Option<String>,
  /// App logo.
  #[serde(default)]
  pub app_logo: Option<String>,
  /// Version description.
  #[serde(default)]
  pub version_desc: Option<String>,
  /// Gray strategy.
  #[serde(default)]
  pub gray_strategy: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
  /// Reject reason.
  #[serde(default)]
  pub reject_reason: Option<String>,
  /// Scan result.
  #[serde(default)]
  pub scan_result: Option<String>,
  /// Create time.
  #[serde(default)]
  pub gmt_create: Option<String>,
  /// Apply audit time.
  #[serde(default)]
  pub gmt_apply_audit: Option<String>,
  /// Online time.
  #[serde(default)]
  pub gmt_online: Option<String>,
  /// Offline time.
  #[serde(default)]
  pub gmt_offline: Option<String>,
  /// App description.
  #[serde(default)]
  pub app_desc: Option<String>,
  /// Audit end time.
  #[serde(default)]
  pub gmt_audit_end: Option<String>,
  /// Service region type.
  #[serde(default)]
  pub service_region_type: Option<String>,
  /// Service region info (raw JSON).
  #[serde(default)]
  pub service_region_info: Vec<Value>,
  /// Screenshot list.
  #[serde(default)]
  pub screen_shot_list: Vec<String>,
  /// App slogan.
  #[serde(default)]
  pub app_slogan: Option<String>,
  /// Memo.
  #[serde(default)]
  pub memo: Option<String>,
  /// Service phone.
  #[serde(default)]
  pub service_phone: Option<String>,
  /// Service email.
  #[serde(default)]
  pub service_email: Option<String>,
  /// Mini app category info list (raw JSON).
  #[serde(default)]
  pub mini_app_category_info_list: Vec<Value>,
  /// Package info list (raw JSON).
  #[serde(default)]
  pub package_info_list: Vec<Value>,
  /// Mini category info list (raw JSON).
  #[serde(default)]
  pub mini_category_info_list: Vec<Value>,
  /// Base audit.
  #[serde(default)]
  pub base_audit: Option<String>,
  /// Promote audit.
  #[serde(default)]
  pub promote_audit: Option<String>,
  /// Can release.
  #[serde(default)]
  pub can_release: Option<String>,
  /// Base audit record (raw JSON).
  #[serde(default)]
  pub base_audit_record: Option<Value>,
  /// Promote audit record (raw JSON).
  #[serde(default)]
  pub promote_audit_record: Option<Value>,
}

/// One app version info entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppVersionInfo {
  /// Bundle id.
  #[serde(default)]
  pub bundle_id: String,
  /// App version.
  #[serde(default)]
  pub app_version: String,
  /// Version description.
  #[serde(default)]
  pub version_description: String,
  /// Version status.
  #[serde(default)]
  pub version_status: String,
  /// Create time.
  #[serde(default)]
  pub create_time: String,
  /// Base audit.
  #[serde(default)]
  pub base_audit: String,
  /// Promote audit.
  #[serde(default)]
  pub promote_audit: String,
  /// Can release.
  #[serde(default)]
  pub can_release: String,
}

/// Response of `GET /v3/alipay/open/mini/version/list/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniVersionListQueryResponse {
  /// App version infos.
  #[serde(default)]
  pub app_version_infos: Vec<AppVersionInfo>,
  /// App versions.
  #[serde(default)]
  pub app_versions: Vec<String>,
}

/// Response of `POST /v3/alipay/open/mini/experience/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniExperienceCreateResponse {}

/// Response of `GET /v3/alipay/open/mini/experience/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniExperienceQueryResponse {
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
  /// Experience QR code URL.
  #[serde(default)]
  pub exp_qr_code_url: Option<String>,
  /// Experience schema URL.
  #[serde(default)]
  pub exp_schema_url: Option<String>,
}

/// Response of `POST /v3/alipay/open/mini/experience/cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniExperienceCancelResponse {}

// ============================================================================
// Qipan (v3) models
// ============================================================================

/// Response of `POST /v3/alipay/merchant/qipan/crowd/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantQipanCrowdCreateResponse {
  /// Crowd code.
  #[serde(default)]
  pub crowd_code: Option<String>,
}

/// Response of `POST /v3/alipay/merchant/qipan/crowduser/add`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantQipanCrowdUserAddResponse {}

/// Response of `POST /v3/alipay/merchant/qipan/crowduser/delete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantQipanCrowdUserDeleteResponse {}

/// One operation tag item (v3).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct V3OperationTagItem {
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

/// Response of `GET /v3/alipay/marketing/qipan/tagbase/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanTagBaseBatchQueryResponse {
  /// Operation tag list.
  #[serde(default)]
  pub operation_tag_list: Vec<V3OperationTagItem>,
}

/// One operation option value.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenOperationOption {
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

/// One operation option.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenCrowdOperationOption {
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
  pub option_list: Vec<OpenOperationOption>,
}

/// Operation tag detail (v3).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenCrowdOperationTag {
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
  pub operation_option_list: Vec<OpenCrowdOperationOption>,
}

/// Response of `GET /v3/alipay/marketing/qipan/operationnode/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanTagQueryResponse {
  /// Operation tag.
  #[serde(default)]
  pub operation_tag: Option<OpenCrowdOperationTag>,
}

/// One merchant crowd.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QipanMerchantCrowd {
  /// Crowd code.
  #[serde(default)]
  pub crowd_code: String,
  /// Crowd name.
  #[serde(default)]
  pub crowd_name: String,
  /// External crowd code.
  #[serde(default)]
  pub external_crowd_code: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Crowd description.
  #[serde(default)]
  pub crowd_desc: String,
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

/// Response of `POST /v3/alipay/merchant/qipan/crowd/batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanCrowdBatchQueryResponse {
  /// Total number.
  #[serde(default)]
  pub total_number: Option<String>,
  /// Crowd list.
  #[serde(default)]
  pub crowd_list: Vec<QipanMerchantCrowd>,
}

/// Response of `GET /v3/alipay/merchant/qipan/crowd/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanCrowdQueryResponse {
  /// Crowd info.
  #[serde(default)]
  pub crowd_info: Option<QipanMerchantCrowd>,
}

/// Response of `POST /v3/alipay/merchant/qipan/crowd/modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketingQipanCrowdModifyResponse {}

/// Response of `POST /v3/alipay/merchant/qipan/crowd/spread`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantQipanCrowdSpreadResponse {
  /// Crowd code.
  #[serde(default)]
  pub crowd_code: Option<String>,
}

/// Response of `POST /v3/alipay/merchant/qipan/greyblackcrowd/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantQipanGreyBlackCrowdCreateResponse {
  /// Crowd code.
  #[serde(default)]
  pub crowd_code: Option<String>,
}

/// Response of `POST /v3/alipay/merchant/qipan/greyblackcrowduser/add`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantQipanGreyBlackCrowdUserAddResponse {}

/// Response of `POST /v3/alipay/merchant/qipan/greyblackcrowduser/delete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerchantQipanGreyBlackCrowdUserDeleteResponse {}

// ============================================================================
// Data bill e-receipt (v3 电子回单) models
// ============================================================================

/// Response of `POST /v3/alipay/data/bill/ereceipt/apply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataBillEreceiptApplyResponse {
  /// File id.
  #[serde(default)]
  pub file_id: Option<String>,
}

/// Response of `GET /v3/alipay/data/bill/ereceipt/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataBillEreceiptQueryResponse {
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
// Zoloz smile-to-pay (v3 刷脸支付) models
// ============================================================================

/// Response of `POST /v3/zoloz/authentication/smilepay/initialize`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZolozAuthenticationSmilepayInitializeResponse {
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

/// One user/tel pair in a smile-to-pay ftoken query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UidTelPair {
  /// User id.
  #[serde(default)]
  pub user_id: String,
  /// Open id.
  #[serde(default)]
  pub open_id: String,
}

/// Response of `POST /v3/zoloz/authentication/customer/ftoken/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZolozAuthenticationCustomerFtokenQueryResponse {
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
// Zhima pay-after-use (v3 芝麻先享后付) models
// ============================================================================

/// Response of `GET /v3/zhima/credit/payafteruse/creditagreement/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPayAfterUseAgreementQueryResponse {
  /// Agreement status.
  #[serde(default)]
  pub agreement_status: Option<String>,
  /// Alipay user id.
  #[serde(default)]
  pub alipay_user_id: Option<String>,
  /// Biz time.
  #[serde(default)]
  pub biz_time: Option<String>,
  /// Credit agreement id.
  #[serde(default)]
  pub credit_agreement_id: Option<String>,
  /// Ext info.
  #[serde(default)]
  pub ext_info: Option<String>,
  /// Open id.
  #[serde(default)]
  pub open_id: Option<String>,
  /// Out agreement no.
  #[serde(default)]
  pub out_agreement_no: Option<String>,
}

/// Response of `POST /v3/zhima/credit/payafteruse/creditagreement/transfer`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPayAfterUseAgreementTransferResponse {
  /// Credit agreement id.
  #[serde(default)]
  pub credit_agreement_id: Option<String>,
  /// Deduct agreement no.
  #[serde(default)]
  pub deduct_agreement_no: Option<String>,
  /// Out agreement no.
  #[serde(default)]
  pub out_agreement_no: Option<String>,
}

/// Response of `POST /v3/zhima/credit/payafteruse/creditbizorder/order`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPayAfterUseCreditBizOrderResponse {
  /// Credit biz order id.
  #[serde(default)]
  pub credit_biz_order_id: Option<String>,
  /// Out order no.
  #[serde(default)]
  pub out_order_no: Option<String>,
}

/// Response of `GET /v3/zhima/credit/payafteruse/creditbizorder/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPayAfterUseCreditBizOrderQueryResponse {
  /// Create time.
  #[serde(default)]
  pub create_time: Option<String>,
  /// Credit agreement id.
  #[serde(default)]
  pub credit_agreement_id: Option<String>,
  /// Credit biz order id.
  #[serde(default)]
  pub credit_biz_order_id: Option<String>,
  /// Order status.
  #[serde(default)]
  pub order_status: Option<String>,
  /// Product code.
  #[serde(default)]
  pub product_code: Option<String>,
  /// Total amount.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Total credit pay amount.
  #[serde(default)]
  pub total_credit_pay_amount: Option<String>,
  /// Trade no.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Zm service id.
  #[serde(default)]
  pub zm_service_id: Option<String>,
}

/// Response of `POST /v3/zhima/credit/payafteruse/creditbizorder/finish`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZhimaCreditPayAfterUseCreditBizOrderFinishResponse {
  /// Credit biz order id.
  #[serde(default)]
  pub credit_biz_order_id: Option<String>,
  /// Order status.
  #[serde(default)]
  pub order_status: Option<String>,
  /// Out request no.
  #[serde(default)]
  pub out_request_no: Option<String>,
}

// ============================================================================
// Third-party app auth & AES (v3 ISV 应用授权 / AES) models
// ============================================================================

/// One token entry returned by `alipay.open.auth.token.app`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppAuthToken {
  /// App auth token.
  #[serde(default)]
  pub app_auth_token: String,
  /// App refresh token.
  #[serde(default)]
  pub app_refresh_token: String,
  /// Auth app id.
  #[serde(default)]
  pub auth_app_id: String,
  /// Expires in.
  #[serde(default)]
  pub expires_in: String,
  /// Re-expires in.
  #[serde(default)]
  pub re_expires_in: String,
  /// User id.
  #[serde(default)]
  pub user_id: String,
}

/// Response of `POST /v3/alipay/open/auth/token/app`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAuthTokenAppResponse {
  /// App auth token.
  #[serde(default)]
  pub app_auth_token: Option<String>,
  /// App refresh token.
  #[serde(default)]
  pub app_refresh_token: Option<String>,
  /// Auth app id.
  #[serde(default)]
  pub auth_app_id: Option<String>,
  /// Expires in.
  #[serde(default)]
  pub expires_in: Option<String>,
  /// Re-expires in.
  #[serde(default)]
  pub re_expires_in: Option<String>,
  /// Tokens.
  #[serde(default)]
  pub tokens: Vec<AppAuthToken>,
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
}

/// Response of `GET /v3/alipay/open/auth/token/app/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAuthTokenAppQueryResponse {
  /// Auth app id.
  #[serde(default)]
  pub auth_app_id: Option<String>,
  /// Auth end.
  #[serde(default)]
  pub auth_end: Option<String>,
  /// Auth methods.
  #[serde(default)]
  pub auth_methods: Vec<String>,
  /// Auth start.
  #[serde(default)]
  pub auth_start: Option<String>,
  /// Expires in.
  #[serde(default)]
  pub expires_in: Option<i64>,
  /// Whether by app auth.
  #[serde(default)]
  pub is_by_app_auth: bool,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
  /// User id.
  #[serde(default)]
  pub user_id: Option<String>,
}

/// Response of `GET /v3/alipay/open/auth/app/aes/get`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAuthAppAesGetResponse {
  /// AES key.
  #[serde(default)]
  pub aes_key: Option<String>,
}

/// Response of `POST /v3/alipay/open/auth/app/aes/set`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenAuthAppAesSetResponse {
  /// AES key.
  #[serde(default)]
  pub aes_key: Option<String>,
}

// ============================================================================
// Mini app qrcode / baseinfo / tips / category (v3 小程序二维码 / 基础信息 / 收藏引导) models
// ============================================================================

/// Response of `POST /v3/alipay/open/mini/qrcode/bind`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniQrcodeBindResponse {
  /// Route group.
  #[serde(default)]
  pub route_group: Option<String>,
}

/// One QR code route group.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QrCodeRouteGroup {
  /// Mode.
  #[serde(default)]
  pub mode: String,
  /// Route group.
  #[serde(default)]
  pub route_group: String,
  /// Route URL.
  #[serde(default)]
  pub route_url: String,
}

/// Response of `GET /v3/alipay/open/mini/qrcode/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniQrcodeQueryResponse {
  /// QR code route groups.
  #[serde(default)]
  pub qr_code_route_groups: Vec<QrCodeRouteGroup>,
  /// Total items.
  #[serde(default)]
  pub total_items: i64,
}

/// Response of `POST /v3/alipay/open/mini/qrcode/unbind`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniQrcodeUnbindResponse {}

/// Response of `GET /v3/alipay/open/mini/baseinfo/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniBaseinfoQueryResponse {
  /// App description.
  #[serde(default)]
  pub app_desc: Option<String>,
  /// App english name.
  #[serde(default)]
  pub app_english_name: Option<String>,
  /// App logo.
  #[serde(default)]
  pub app_logo: Option<String>,
  /// App name.
  #[serde(default)]
  pub app_name: Option<String>,
  /// App slogan.
  #[serde(default)]
  pub app_slogan: Option<String>,
  /// Category names.
  #[serde(default)]
  pub category_names: Option<String>,
  /// Package names.
  #[serde(default)]
  pub package_names: Vec<String>,
  /// Registration limit release.
  #[serde(default)]
  pub registration_limit_release: bool,
  /// Safe domains.
  #[serde(default)]
  pub safe_domains: Vec<String>,
  /// Service email.
  #[serde(default)]
  pub service_email: Option<String>,
  /// Service phone.
  #[serde(default)]
  pub service_phone: Option<String>,
}

/// Response of `POST /v3/alipay/open/mini/baseinfo/modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniBaseinfoModifyResponse {}

/// Response of `GET /v3/alipay/open/mini/baseinfo/name/check`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniBaseinfoNameCheckResponse {
  /// Check code.
  #[serde(default)]
  pub check_code: Option<String>,
  /// Check memo.
  #[serde(default)]
  pub check_memo: Option<String>,
}

/// One mini app category.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct MiniAppCategory {
  /// Category id.
  #[serde(default)]
  pub category_id: String,
  /// Category name.
  #[serde(default)]
  pub category_name: String,
  /// Has child.
  #[serde(default)]
  pub has_child: bool,
  /// Need license.
  #[serde(default)]
  pub need_license: bool,
  /// Need outdoor picture.
  #[serde(default)]
  pub need_out_door_pic: bool,
  /// Need special license.
  #[serde(default)]
  pub need_special_license: bool,
  /// Parent category id.
  #[serde(default)]
  pub parent_category_id: String,
}

/// Response of `GET /v3/alipay/open/mini/category/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniCategoryQueryResponse {
  /// Category list.
  #[serde(default)]
  pub category_list: Vec<MiniAppCategory>,
  /// Mini category list.
  #[serde(default)]
  pub mini_category_list: Vec<MiniAppCategory>,
}

/// Response of `POST /v3/alipay/open/mini/tips/delivery/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniTipsDeliveryCreateResponse {
  /// Delivery id.
  #[serde(default)]
  pub delivery_id: Option<String>,
}

/// Response of `POST /v3/alipay/open/mini/tips/delivery/modify`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniTipsDeliveryModifyResponse {}

/// One tips delivery entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TipsDelivery {
  /// Delivery content.
  #[serde(default)]
  pub delivery_content: String,
  /// Delivery id.
  #[serde(default)]
  pub delivery_id: String,
  /// Delivery name.
  #[serde(default)]
  pub delivery_name: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
  /// Fail reason.
  #[serde(default)]
  pub fail_reason: String,
  /// Match type.
  #[serde(default)]
  pub match_type: String,
  /// Match URL.
  #[serde(default)]
  pub match_url: String,
  /// Start time.
  #[serde(default)]
  pub start_time: String,
  /// Status.
  #[serde(default)]
  pub status: String,
}

/// Response of `GET /v3/alipay/open/mini/tips/delivery/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniTipsDeliveryQueryResponse {
  /// Delivery content.
  #[serde(default)]
  pub delivery_content: Option<String>,
  /// Delivery id.
  #[serde(default)]
  pub delivery_id: Option<String>,
  /// Delivery name.
  #[serde(default)]
  pub delivery_name: Option<String>,
  /// End time.
  #[serde(default)]
  pub end_time: Option<String>,
  /// Fail reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Match type.
  #[serde(default)]
  pub match_type: Option<String>,
  /// Match URL.
  #[serde(default)]
  pub match_url: Option<String>,
  /// Start time.
  #[serde(default)]
  pub start_time: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
}

/// Response of `POST /v3/alipay/open/mini/tips/delivery/batchquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniTipsDeliveryBatchqueryResponse {
  /// Tips delivery list.
  #[serde(default)]
  pub tips_delivery_list: Vec<TipsDelivery>,
  /// Total pages.
  #[serde(default)]
  pub total_pages: i64,
  /// Total size.
  #[serde(default)]
  pub total_size: i64,
}

/// Response of `GET /v3/alipay/open/mini/tips/statistic/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenMiniTipsStatisticQueryResponse {
  /// App collect count.
  #[serde(default)]
  pub app_collect_cnt: i64,
  /// App UV.
  #[serde(default)]
  pub app_uv: i64,
  /// Delivery content.
  #[serde(default)]
  pub delivery_content: Option<String>,
  /// Delivery id.
  #[serde(default)]
  pub delivery_id: Option<String>,
  /// Tips collect rate.
  #[serde(default)]
  pub tips_collect_rate: Option<String>,
  /// Tips collect UV.
  #[serde(default)]
  pub tips_collect_uv: i64,
  /// Tips exposure UV.
  #[serde(default)]
  pub tips_expo_uv: i64,
  /// Total app collect count.
  #[serde(default)]
  pub total_app_collect_cnt: i64,
  /// Total app UV.
  #[serde(default)]
  pub total_app_uv: i64,
  /// Total tips collect rate.
  #[serde(default)]
  pub total_tips_collect_rate: Option<String>,
  /// Total tips collect UV.
  #[serde(default)]
  pub total_tips_collect_uv: i64,
  /// Total tips exposure UV.
  #[serde(default)]
  pub total_tips_expo_uv: i64,
}

// ============================================================================
// Fund trans pay / toaccount / order query / payee bind & account book (v3 资金转账 / 记账本) models
// ============================================================================

/// Response of `POST /v3/alipay/fund/trans/pay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransPayResponse {
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Pay fund order id.
  #[serde(default)]
  pub pay_fund_order_id: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
  /// Trans pay time.
  #[serde(default)]
  pub trans_pay_time: Option<String>,
}

/// Response of `POST /v3/alipay/fund/trans/toaccount/transfer`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransToaccountTransferResponse {
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Pay date.
  #[serde(default)]
  pub pay_date: Option<String>,
}

/// Response of `GET /v3/alipay/fund/trans/order/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransOrderQueryResponse {
  /// Arrival time end.
  #[serde(default)]
  pub arrival_time_end: Option<String>,
  /// Error code.
  #[serde(default)]
  pub error_code: Option<String>,
  /// Fail reason.
  #[serde(default)]
  pub fail_reason: Option<String>,
  /// Order fee.
  #[serde(default)]
  pub order_fee: Option<String>,
  /// Order id.
  #[serde(default)]
  pub order_id: Option<String>,
  /// Out biz no.
  #[serde(default)]
  pub out_biz_no: Option<String>,
  /// Pay date.
  #[serde(default)]
  pub pay_date: Option<String>,
  /// Status.
  #[serde(default)]
  pub status: Option<String>,
}

/// Response of `GET /v3/alipay/fund/trans/payee/bind/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundTransPayeeBindQueryResponse {
  /// Bind flag.
  #[serde(default)]
  pub bind: Option<String>,
}

/// Response of `POST /v3/alipay/fund/accountbook/create`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAccountbookCreateResponse {
  /// Account book id.
  #[serde(default)]
  pub account_book_id: Option<String>,
  /// Ext card info (raw JSON).
  #[serde(default)]
  pub ext_card_info: Option<Value>,
}

/// Response of `GET /v3/alipay/fund/accountbook/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAccountbookQueryResponse {
  /// Account book id.
  #[serde(default)]
  pub account_book_id: Option<String>,
  /// Auth info (raw JSON).
  #[serde(default)]
  pub auth_info: Option<Value>,
  /// Available amount.
  #[serde(default)]
  pub available_amount: Option<String>,
  /// Ext card info (raw JSON).
  #[serde(default)]
  pub ext_card_info: Option<Value>,
}

/// Response of `POST /v3/alipay/fund/accountbook/notify/subscribe`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAccountbookNotifySubscribeResponse {}

/// Response of `POST /v3/alipay/fund/accountbook/notify/unsubscribe`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAccountbookNotifyUnsubscribeResponse {}

/// Response of `GET /v3/alipay/fund/accountbook/notify/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FundAccountbookNotifyQueryResponse {
  /// Account book id.
  #[serde(default)]
  pub account_book_id: Option<String>,
  /// Code.
  #[serde(default)]
  pub code: Option<String>,
  /// Message.
  #[serde(default)]
  pub msg: Option<String>,
  /// Subscribe status.
  #[serde(default)]
  pub subscribe_status: Option<String>,
}

/// Response of the Alipay AES-CBC mobile phone number decryption helper.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MobilePhoneNumberDecryptionResponse {
  /// Response code (`10000` on success).
  #[serde(default)]
  pub code: String,
  /// Response message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default, rename = "subCode")]
  pub sub_code: String,
  /// Sub message.
  #[serde(default, rename = "subMsg")]
  pub sub_msg: String,
  /// Decrypted mobile phone number.
  #[serde(default)]
  pub mobile: String,
}
