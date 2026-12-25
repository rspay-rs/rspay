//! Wire models for Lakala (拉卡拉) APIs.

use serde::{Deserialize, Serialize};

/// Common response fields.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ErrorCode {
  /// `return_code`.
  #[serde(default)]
  pub return_code: String,
  /// `result_code` (`SUCCESS` on success).
  #[serde(default)]
  pub result_code: String,
  /// `return_msg`.
  #[serde(default)]
  pub return_msg: String,
}

impl ErrorCode {
  /// Returns true when `result_code == "SUCCESS"`.
  pub fn is_success(&self) -> bool {
    self.result_code.eq_ignore_ascii_case("SUCCESS")
  }
}

/// Payment response (`CreateQRCodeOrder` / `CreateH5PayOrder` / `CreateJSAPIOrder` etc.).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentRsp {
  /// Common response fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Payment channel: `Alipay`, `Alipay+`, `Wechat`, `UnionPay`.
  #[serde(default)]
  pub channel: String,
  /// Merchant code.
  #[serde(default)]
  pub partner_code: String,
  /// Merchant full name.
  #[serde(default)]
  pub full_name: String,
  /// Merchant name.
  #[serde(default)]
  pub partner_name: String,
  /// Lakala order id.
  #[serde(default)]
  pub order_id: String,
  /// Merchant order id.
  #[serde(default)]
  pub partner_order_id: String,
  /// Payment code URL (for QR code generation).
  #[serde(default)]
  pub code_url: String,
  /// Base64 QR code image.
  #[serde(default)]
  pub qrcode_img: String,
  /// Redirect URL.
  #[serde(default)]
  pub pay_url: String,
  /// SDK params JSON string (NativeJsapi / mini program).
  #[serde(default)]
  pub sdk_params: String,
}

/// Order status response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrdersRsp {
  /// Common response fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Lakala order id.
  #[serde(default)]
  pub order_id: String,
  /// Merchant order id.
  #[serde(default)]
  pub partner_order_id: String,
  /// Channel order id.
  #[serde(default)]
  pub channel_order_id: String,
  /// Order total fee in minor units.
  #[serde(default)]
  pub total_fee: i64,
  /// Real paid fee.
  #[serde(default)]
  pub real_fee: i64,
  /// Exchange rate.
  #[serde(default)]
  pub rate: f64,
  /// Customer id.
  #[serde(default)]
  pub customer_id: String,
  /// Pay time.
  #[serde(default)]
  pub pay_time: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Currency, usually JPY.
  #[serde(default)]
  pub currency: String,
  /// Payment channel.
  #[serde(default)]
  pub channel: String,
  /// Wallet type.
  #[serde(default)]
  pub pay_type: String,
  /// Order description.
  #[serde(default)]
  pub order_description: String,
  /// Channel error code.
  #[serde(default)]
  pub channel_error_code: String,
  /// Channel error message.
  #[serde(default)]
  pub channel_error_message: String,
  /// Order status.
  #[serde(default)]
  pub status: String,
}

/// Refund response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundRsp {
  /// Common response fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Lakala refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Merchant refund id.
  #[serde(default)]
  pub partner_refund_id: String,
  /// Refund amount in minor units.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
}

/// Exchange rate response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExchangeRateRsp {
  /// Common response fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// WeChat rate.
  #[serde(default)]
  pub wechat_rate: f64,
  /// Alipay offline rate.
  #[serde(default)]
  pub alipay_retail_rate: f64,
  /// Alipay online rate.
  #[serde(default)]
  pub alipay_online_rate: f64,
}

/// Encryption key response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EncryptRsp {
  /// Common response fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Public key.
  #[serde(default)]
  pub public_key: String,
  /// Encryption type (`RSA`).
  #[serde(default)]
  pub encrypt_type: String,
  /// Key id.
  #[serde(default)]
  pub key_id: String,
  /// Expiry (13-digit ms timestamp).
  #[serde(default)]
  pub expire: i64,
}

/// Order list entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderData {
  /// Lakala order id.
  #[serde(default)]
  pub order_id: String,
  /// Merchant order id.
  #[serde(default)]
  pub partner_order_id: String,
  /// Total fee.
  #[serde(default)]
  pub total_fee: i64,
  /// Real fee.
  #[serde(default)]
  pub real_fee: i64,
  /// Channel.
  #[serde(default)]
  pub channel: String,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Pay time.
  #[serde(default)]
  pub pay_time: String,
  /// Create time.
  #[serde(default)]
  pub create_time: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Order title.
  #[serde(default)]
  pub order_body: String,
  /// Gateway.
  #[serde(default)]
  pub gateway: String,
  /// Merchant code.
  #[serde(default)]
  pub partner_code: String,
  /// Merchant name.
  #[serde(default)]
  pub partner_name: String,
  /// Refunded fee.
  #[serde(default)]
  pub refund_fee: String,
}

/// Pagination info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Pagination {
  /// Current page.
  #[serde(default)]
  pub page: i64,
  /// Page size.
  #[serde(default)]
  pub limit: i64,
  /// Total count.
  #[serde(default)]
  pub total_count: i64,
  /// Total pages.
  #[serde(default)]
  pub total_pages: i64,
}

/// Order list summary.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Analysis {
  /// Successful order count.
  #[serde(default)]
  pub order_count: i64,
  /// Total fee.
  #[serde(default)]
  pub total_fee: i64,
  /// Real fee.
  #[serde(default)]
  pub real_fee: i64,
}

/// Order list response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderListRsp {
  /// Common response fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Order data.
  #[serde(default)]
  pub data: Vec<OrderData>,
  /// Pagination.
  #[serde(default)]
  pub pagination: Pagination,
  /// Analysis.
  #[serde(default)]
  pub analysis: Analysis,
}

/// One transaction in a bill.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Transaction {
  /// Transaction time (`yyyyMMddHHmmss`).
  #[serde(default)]
  pub transaction_time: String,
  /// Lakala order id.
  #[serde(default)]
  pub order_id: String,
  /// Merchant order id.
  #[serde(default)]
  pub partner_order_id: String,
  /// Channel order id.
  #[serde(default)]
  pub channel_order_id: String,
  /// Lakala refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Merchant refund id.
  #[serde(default)]
  pub partner_refund_id: String,
  /// Gateway.
  #[serde(default)]
  pub gateway: String,
  /// Channel.
  #[serde(default)]
  pub channel: String,
  /// Transaction type.
  #[serde(default, rename = "type")]
  pub transaction_type: String,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Total amount.
  #[serde(default)]
  pub total_amount: i64,
  /// Input amount.
  #[serde(default)]
  pub input_amount: i64,
  /// Customer payment amount.
  #[serde(default)]
  pub customer_payment_amount: i64,
  /// Settle amount.
  #[serde(default)]
  pub settle_amount: i64,
  /// Surcharge rate.
  #[serde(default)]
  pub surcharge_rate: String,
  /// Surcharge.
  #[serde(default)]
  pub surcharge: i64,
  /// Transfer amount.
  #[serde(default)]
  pub transfer_amount: i64,
  /// Exchange rate.
  #[serde(default)]
  pub exchange_rate: f64,
  /// Remark.
  #[serde(default)]
  pub remark: String,
}

/// Transaction list response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransactionListRsp {
  /// Common response fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Transaction count.
  #[serde(default)]
  pub transaction_count: i64,
  /// Order count.
  #[serde(default)]
  pub order_count: i64,
  /// Refund count.
  #[serde(default)]
  pub refund_count: i64,
  /// Transactions.
  #[serde(default)]
  pub transactions: Vec<Transaction>,
}

/// Settlements response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SettlementsRsp {
  /// Common response fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Settle from.
  #[serde(default)]
  pub settle_from: String,
  /// Settle to.
  #[serde(default)]
  pub settle_to: String,
  /// Settle days.
  #[serde(default)]
  pub settle_days: String,
  /// Transaction count.
  #[serde(default)]
  pub transaction_count: i64,
  /// Order count.
  #[serde(default)]
  pub order_count: i64,
  /// Refund count.
  #[serde(default)]
  pub refund_count: i64,
  /// Total credit.
  #[serde(default)]
  pub total_credit: i64,
  /// Total debit.
  #[serde(default)]
  pub total_debit: i64,
  /// Total surcharge.
  #[serde(default)]
  pub total_surcharge: i64,
  /// Total transfer.
  #[serde(default)]
  pub total_transfer: i64,
  /// Transactions.
  #[serde(default)]
  pub transactions: Vec<Transaction>,
}

/// Sub channel entry for `consult_payment`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubChannel {
  /// Sub channel code.
  #[serde(default)]
  pub sub_channel: String,
  /// Sub channel name.
  #[serde(default)]
  pub sub_channel_name: String,
  /// Logo URL.
  #[serde(default)]
  pub logo: String,
}

/// Consult payment response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConsultPaymentRsp {
  /// Common response fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Available sub channels.
  #[serde(default)]
  pub sub_channels: Vec<SubChannel>,
}

/// Coupon info response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetCouponRsp {
  /// Result.
  #[serde(default)]
  pub res: String,
  /// Available time.
  #[serde(default)]
  pub available_time: String,
  /// Voucher number.
  #[serde(default)]
  pub voucher_num: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
  /// Discount.
  #[serde(default)]
  pub discount: String,
  /// Title.
  #[serde(default)]
  pub title: String,
  /// State.
  #[serde(default)]
  pub state: String,
  /// Type.
  #[serde(default, rename = "type")]
  pub coupon_type: String,
  /// Whether valid now.
  #[serde(default)]
  pub is_valid_now: String,
  /// Available week days.
  #[serde(default)]
  pub available_week: String,
  /// Begin amount.
  #[serde(default)]
  pub begin_amount: String,
}

/// Payment notification payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyRequest {
  /// UTC timestamp string.
  #[serde(default)]
  pub time: String,
  /// Random nonce.
  #[serde(default)]
  pub nonce_str: String,
  /// Signature.
  #[serde(default)]
  pub sign: String,
  /// Merchant order id.
  #[serde(default)]
  pub partner_order_id: String,
  /// Lakala order id.
  #[serde(default)]
  pub order_id: String,
  /// Channel order id.
  #[serde(default)]
  pub channel_order_id: String,
  /// Total fee in minor units.
  #[serde(default)]
  pub total_fee: i64,
  /// Real paid fee.
  #[serde(default)]
  pub real_fee: i64,
  /// Exchange rate.
  #[serde(default)]
  pub rate: f64,
  /// Customer id.
  #[serde(default)]
  pub customer_id: String,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Channel.
  #[serde(default)]
  pub channel: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Payment time.
  #[serde(default)]
  pub pay_time: String,
  /// System.
  #[serde(default)]
  pub system: String,
  /// Payment id.
  #[serde(default)]
  pub payment_id: String,
  /// Pay type.
  #[serde(default)]
  pub pay_type: String,
}

/// Retail (offline) payment response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RetailPayRsp {
  /// Common response fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Lakala order id.
  #[serde(default)]
  pub order_id: String,
  /// Merchant order id.
  #[serde(default)]
  pub partner_order_id: String,
  /// Order total fee in minor units.
  #[serde(default)]
  pub total_fee: i64,
  /// Real paid fee.
  #[serde(default)]
  pub real_fee: i64,
  /// Pay time.
  #[serde(default)]
  pub pay_time: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Currency (`JPY` / `CNY`).
  #[serde(default)]
  pub currency: String,
  /// Payment channel.
  #[serde(default)]
  pub channel: String,
  /// Order description.
  #[serde(default)]
  pub order_description: String,
  /// Channel error code.
  #[serde(default)]
  pub channel_error_code: String,
  /// Channel error message.
  #[serde(default)]
  pub channel_error_message: String,
}

/// Customs report entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReportSub {
  /// Lakala customs report id.
  #[serde(default)]
  pub report_id: String,
  /// Merchant report id.
  #[serde(default)]
  pub partner_report_id: String,
  /// Report status.
  #[serde(default)]
  pub status: String,
  /// Channel.
  #[serde(default)]
  pub channel: String,
  /// Channel report id.
  #[serde(default)]
  pub channel_report_id: String,
  /// Merchant sub-report id.
  #[serde(default)]
  pub partner_sub_report_id: String,
  /// Channel sub-report id.
  #[serde(default)]
  pub channel_sub_report_id: String,
  /// Customs code.
  #[serde(default)]
  pub customs: String,
  /// Merchant customs number.
  #[serde(default)]
  pub mch_customs_no: String,
  /// Merchant customs name.
  #[serde(default)]
  pub mch_customs_name: String,
  /// Order id.
  #[serde(default)]
  pub order_id: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Order currency.
  #[serde(default)]
  pub order_currency: String,
  /// Order amount.
  #[serde(default)]
  pub order_amount: i64,
  /// Sub order fee.
  #[serde(default)]
  pub sub_order_fee: i64,
  /// Sub product fee.
  #[serde(default)]
  pub sub_product_fee: i64,
  /// Sub transport fee.
  #[serde(default)]
  pub sub_transport_fee: i64,
  /// Creation date.
  #[serde(default)]
  pub creation_date: String,
  /// Last update date.
  #[serde(default)]
  pub last_update_date: String,
  /// Verify department.
  #[serde(default)]
  pub verify_department: String,
  /// Verify department trade id.
  #[serde(default)]
  pub verify_department_trade_id: String,
  /// Error code.
  #[serde(default)]
  pub error_code: String,
  /// Error message.
  #[serde(default)]
  pub error_msg: String,
}

/// Customs report response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReportRsp {
  /// Common response fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Report entries.
  #[serde(default)]
  pub reports: Vec<ReportSub>,
}
