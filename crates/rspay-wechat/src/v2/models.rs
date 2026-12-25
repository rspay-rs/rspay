//! Wire models for the WeChat Pay v2 (XML) endpoints used by this crate.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Common response envelope shared by every WeChat Pay v2 XML response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WxResponse {
  /// Communication status: `SUCCESS` / `FAIL`.
  #[serde(default)]
  pub return_code: String,
  /// Communication error message.
  #[serde(default)]
  pub return_msg: String,
  /// Business result: `SUCCESS` / `FAIL`.
  #[serde(default)]
  pub result_code: String,
  /// Business error code.
  #[serde(default)]
  pub err_code: String,
  /// Business error description.
  #[serde(default)]
  pub err_code_des: String,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Sub app id (service-provider mode).
  #[serde(default)]
  pub sub_appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
  /// Sub merchant id (service-provider mode).
  #[serde(default)]
  pub sub_mch_id: String,
  /// Random string.
  #[serde(default)]
  pub nonce_str: String,
  /// Response signature.
  #[serde(default)]
  pub sign: String,
  /// Signature type.
  #[serde(default)]
  pub sign_type: String,
}

impl WxResponse {
  /// Returns true when `return_code == "SUCCESS"`.
  pub fn is_return_success(&self) -> bool {
    self.return_code.eq_ignore_ascii_case("SUCCESS")
  }

  /// Returns true when the business call succeeded (`result_code == "SUCCESS"`).
  pub fn is_business_success(&self) -> bool {
    self.result_code.eq_ignore_ascii_case("SUCCESS")
  }
}

/// Response of `POST /pay/unifiedorder`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UnifiedOrderResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Device info.
  #[serde(default)]
  pub device_info: String,
  /// Trade type (`JSAPI`, `NATIVE`, `APP`, `MWEB`).
  #[serde(default)]
  pub trade_type: String,
  /// Prepay id (JSAPI / APP).
  #[serde(default)]
  pub prepay_id: String,
  /// QR code URL (NATIVE).
  #[serde(default)]
  pub code_url: String,
  /// H5 payment URL (MWEB).
  #[serde(default)]
  pub mweb_url: String,
}

/// Response of `POST /pay/micropay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MicropayResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Device info.
  #[serde(default)]
  pub device_info: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Whether the user is subscribed.
  #[serde(default)]
  pub is_subscribe: String,
  /// Sub user openid.
  #[serde(default)]
  pub sub_openid: String,
  /// Trade type.
  #[serde(default)]
  pub trade_type: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Fee type.
  #[serde(default)]
  pub fee_type: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Settlement total fee in cents.
  #[serde(default)]
  pub settlement_total_fee: String,
  /// Coupon fee in cents.
  #[serde(default)]
  pub coupon_fee: String,
  /// Cash fee type.
  #[serde(default)]
  pub cash_fee_type: String,
  /// Cash fee in cents.
  #[serde(default)]
  pub cash_fee: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Payment end time.
  #[serde(default)]
  pub time_end: String,
  /// Promotion detail (JSON string).
  #[serde(default)]
  pub promotion_detail: String,
}

/// Response of `POST /pay/orderquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderQueryResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Device info.
  #[serde(default)]
  pub device_info: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Whether the user is subscribed.
  #[serde(default)]
  pub is_subscribe: String,
  /// Sub user openid.
  #[serde(default)]
  pub sub_openid: String,
  /// Trade type.
  #[serde(default)]
  pub trade_type: String,
  /// Trade state: `SUCCESS`, `REFUND`, `NOTPAY`, `CLOSED`, `REVOKED`, `USERPAYING`, `PAYERROR`.
  #[serde(default)]
  pub trade_state: String,
  /// Trade state description.
  #[serde(default)]
  pub trade_state_desc: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Settlement total fee in cents.
  #[serde(default)]
  pub settlement_total_fee: String,
  /// Fee type.
  #[serde(default)]
  pub fee_type: String,
  /// Cash fee in cents.
  #[serde(default)]
  pub cash_fee: String,
  /// Cash fee type.
  #[serde(default)]
  pub cash_fee_type: String,
  /// Coupon fee in cents.
  #[serde(default)]
  pub coupon_fee: String,
  /// Coupon count.
  #[serde(default)]
  pub coupon_count: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Payment end time.
  #[serde(default)]
  pub time_end: String,
}

/// Response of `POST /pay/closeorder`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CloseOrderResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Device info.
  #[serde(default)]
  pub device_info: String,
}

/// Response of `POST /secapi/pay/reverse`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReverseResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Whether a re-call is needed (`Y` / `N`).
  #[serde(default)]
  pub recall: String,
}

/// Response of `POST /secapi/pay/refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Merchant refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// WeChat refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Refund fee in cents.
  #[serde(default)]
  pub refund_fee: String,
  /// Settlement refund fee in cents.
  #[serde(default)]
  pub settlement_refund_fee: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Settlement total fee in cents.
  #[serde(default)]
  pub settlement_total_fee: String,
  /// Fee type.
  #[serde(default)]
  pub fee_type: String,
  /// Cash fee in cents.
  #[serde(default)]
  pub cash_fee: String,
  /// Cash fee type.
  #[serde(default)]
  pub cash_fee_type: String,
  /// Cash refund fee in cents.
  #[serde(default)]
  pub cash_refund_fee: String,
  /// Coupon refund fee in cents.
  #[serde(default)]
  pub coupon_refund_fee: String,
  /// Coupon refund count.
  #[serde(default)]
  pub coupon_refund_count: String,
}

/// One refund entry extracted from a `QueryRefundResponse`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundQueryItem {
  /// Merchant refund number (`out_refund_no_{n}`).
  #[serde(default)]
  pub out_refund_no: String,
  /// WeChat refund id (`refund_id_{n}`).
  #[serde(default)]
  pub refund_id: String,
  /// Refund channel (`refund_channel_{n}`).
  #[serde(default)]
  pub refund_channel: String,
  /// Refund fee in cents (`refund_fee_{n}`).
  #[serde(default)]
  pub refund_fee: String,
  /// Settlement refund fee in cents (`settlement_refund_fee_{n}`).
  #[serde(default)]
  pub settlement_refund_fee: String,
  /// Refund status (`refund_status_{n}`): `SUCCESS`, `REFUNDCLOSE`, `PROCESSING`, `CHANGE`.
  #[serde(default)]
  pub refund_status: String,
  /// Refund account (`refund_account_{n}`).
  #[serde(default)]
  pub refund_account: String,
  /// Refund receiving account (`refund_recv_accout_{n}`).
  #[serde(default)]
  pub refund_recv_accout: String,
  /// Refund success time (`refund_success_time_{n}`).
  #[serde(default)]
  pub refund_success_time: String,
}

/// Response of `POST /pay/refundquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryRefundResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Total refund count.
  #[serde(default)]
  pub total_refund_count: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Settlement total fee in cents.
  #[serde(default)]
  pub settlement_total_fee: String,
  /// Fee type.
  #[serde(default)]
  pub fee_type: String,
  /// Cash fee in cents.
  #[serde(default)]
  pub cash_fee: String,
  /// Refund count.
  #[serde(default)]
  pub refund_count: String,
  /// Total refund fee in cents.
  #[serde(default)]
  pub refund_fee: String,
  /// Flattened per-refund details parsed from the indexed fields.
  #[serde(default)]
  pub refunds: Vec<RefundQueryItem>,
}

impl QueryRefundResponse {
  /// Extract the first refund matching `out_refund_no`, if any.
  pub fn find_refund(&self, out_refund_no: &str) -> Option<&RefundQueryItem> {
    self
      .refunds
      .iter()
      .find(|item| item.out_refund_no == out_refund_no)
  }

  /// Extract the first refund entry, if any.
  pub fn first_refund(&self) -> Option<&RefundQueryItem> {
    self.refunds.first()
  }
}

/// Response of `POST /tools/authcodetoopenid`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuthCodeToOpenIdResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// User openid.
  #[serde(default)]
  pub openid: String,
}

/// Response of `POST /mmpaymkttransfers/promotion/transfers`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransfersResponse {
  /// Communication status.
  #[serde(default)]
  pub return_code: String,
  /// Communication message.
  #[serde(default)]
  pub return_msg: String,
  /// App id (`mch_appid`).
  #[serde(default)]
  pub mch_appid: String,
  /// Merchant id (`mchid`).
  #[serde(default)]
  pub mchid: String,
  /// Device info.
  #[serde(default)]
  pub device_info: String,
  /// Random string.
  #[serde(default)]
  pub nonce_str: String,
  /// Business result.
  #[serde(default)]
  pub result_code: String,
  /// Business error code.
  #[serde(default)]
  pub err_code: String,
  /// Business error description.
  #[serde(default)]
  pub err_code_des: String,
  /// Merchant transfer order number.
  #[serde(default)]
  pub partner_trade_no: String,
  /// WeChat payment order id.
  #[serde(default)]
  pub payment_no: String,
  /// Payment time.
  #[serde(default)]
  pub payment_time: String,
}

impl TransfersResponse {
  /// Returns true when the business call succeeded.
  pub fn is_success(&self) -> bool {
    self.return_code.eq_ignore_ascii_case("SUCCESS") && self.result_code.eq_ignore_ascii_case("SUCCESS")
  }
}

/// Response of `POST /mmpaymkttransfers/gettransferinfo`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransfersInfoResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Merchant transfer order number.
  #[serde(default)]
  pub partner_trade_no: String,
  /// WeChat transfer order id.
  #[serde(default)]
  pub detail_id: String,
  /// Transfer status: `SUCCESS`, `FAILED`, `PROCESSING`.
  #[serde(default)]
  pub status: String,
  /// Failure reason.
  #[serde(default)]
  pub reason: String,
  /// Receiver openid.
  #[serde(default)]
  pub openid: String,
  /// Receiver name.
  #[serde(default)]
  pub transfer_name: String,
  /// Transfer amount in cents.
  #[serde(default)]
  pub payment_amount: String,
  /// Transfer time.
  #[serde(default)]
  pub transfer_time: String,
  /// Payment time.
  #[serde(default)]
  pub payment_time: String,
  /// Description.
  #[serde(default)]
  pub desc: String,
}

/// Response of `POST /mmpaysptrans/pay_bank`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayBankResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Merchant transfer order number.
  #[serde(default)]
  pub partner_trade_no: String,
  /// Transfer amount in cents.
  #[serde(default)]
  pub amount: String,
  /// WeChat payment order id.
  #[serde(default)]
  pub payment_no: String,
  /// Fee in cents.
  #[serde(default)]
  pub cmms_amt: String,
}

/// Response of `POST /mmpaysptrans/query_bank`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryBankResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Merchant transfer order number.
  #[serde(default)]
  pub partner_trade_no: String,
  /// WeChat payment order id.
  #[serde(default)]
  pub payment_no: String,
  /// MD5 of the bank card number.
  #[serde(default)]
  pub bank_no_md5: String,
  /// MD5 of the true name.
  #[serde(default)]
  pub true_name_md5: String,
  /// Transfer amount in cents.
  #[serde(default)]
  pub amount: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Fee in cents.
  #[serde(default)]
  pub cmms_amt: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Success time.
  #[serde(default)]
  pub pay_succ_time: String,
  /// Failure reason.
  #[serde(default)]
  pub reason: String,
}

/// Response of `POST /risk/getpublickey`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RsaPublicKeyResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// RSA public key (PEM without headers).
  #[serde(default)]
  pub pub_key: String,
}

/// Response of `POST /secapi/pay/profitsharing` and `/secapi/pay/multiprofitsharing`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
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

/// Response of `POST /pay/profitsharingquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingQueryResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant profit-sharing order number.
  #[serde(default)]
  pub out_order_no: String,
  /// WeChat profit-sharing order id.
  #[serde(default)]
  pub order_id: String,
  /// Status: `ACCEPTED`, `PROCESSING`, `FINISHED`, `CLOSED`.
  #[serde(default)]
  pub status: String,
  /// Close reason.
  #[serde(default)]
  pub close_reason: String,
  /// Receivers JSON string.
  #[serde(default)]
  pub receivers: String,
}

/// Response of `POST /pay/profitsharingaddreceiver` and `/pay/profitsharingremovereceiver`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingReceiverResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Receiver JSON string.
  #[serde(default)]
  pub receiver: String,
}

/// Response of `POST /secapi/pay/profitsharingreturn` and `/pay/profitsharingreturnquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingReturnResponse {
  /// Communication status.
  #[serde(default)]
  pub return_code: String,
  /// Communication message.
  #[serde(default)]
  pub return_msg: String,
  /// Business result.
  #[serde(default)]
  pub result_code: String,
  /// Error code.
  #[serde(default)]
  pub err_code: String,
  /// Error message.
  #[serde(default)]
  pub error_msg: String,
  /// Error description.
  #[serde(default)]
  pub err_code_des: String,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Sub app id.
  #[serde(default)]
  pub sub_appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
  /// Sub merchant id.
  #[serde(default)]
  pub sub_mch_id: String,
  /// Random string.
  #[serde(default)]
  pub nonce_str: String,
  /// Response signature.
  #[serde(default)]
  pub sign: String,
  /// WeChat profit-sharing order id.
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
  pub return_no: String,
  /// Return account type.
  #[serde(default)]
  pub return_account_type: String,
  /// Return account.
  #[serde(default)]
  pub return_account: String,
  /// Return amount in cents.
  #[serde(default)]
  pub return_amount: String,
  /// Description.
  #[serde(default)]
  pub description: String,
  /// Return result: `SUCCESS` / `FAIL`.
  #[serde(default)]
  pub result: String,
  /// Failure reason.
  #[serde(default)]
  pub fail_reason: String,
  /// Finish time.
  #[serde(default)]
  pub finish_time: String,
}

impl ProfitSharingReturnResponse {
  /// Returns true when the business call succeeded.
  pub fn is_success(&self) -> bool {
    self.return_code.eq_ignore_ascii_case("SUCCESS") && self.result_code.eq_ignore_ascii_case("SUCCESS")
  }
}

/// Response of `POST /pay/profitsharingorderamountquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingOrderAmountQueryResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Remaining unsplit amount in cents.
  #[serde(default)]
  pub unsplit_amount: String,
}

/// Response of `POST /pay/profitsharingmerchantratioquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingMerchantRatioResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Sub merchant id.
  #[serde(default)]
  pub sub_mch_id: String,
  /// Brand merchant id.
  #[serde(default)]
  pub brand_mch_id: String,
  /// Max ratio in ten-thousandths.
  #[serde(default)]
  pub max_ratio: String,
}

/// Response of the red-packet send APIs (`sendredpack`, `sendgroupredpack`, `sendminiprogramhb`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SendRedPacketResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Merchant bill number.
  #[serde(default)]
  pub mch_billno: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
  /// App id (`wxappid`).
  #[serde(default)]
  pub wxappid: String,
  /// Receiver openid.
  #[serde(default)]
  pub re_openid: String,
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: String,
  /// WeChat red packet order id.
  #[serde(default)]
  pub send_listid: String,
  /// Mini program package (only for `sendminiprogramhb`).
  #[serde(default)]
  pub package: String,
}

/// Response of `POST /mmpaymkttransfers/gethbinfo`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryRedRecordResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Merchant bill number.
  #[serde(default)]
  pub mch_billno: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
  /// WeChat detail id.
  #[serde(default)]
  pub detail_id: String,
  /// Status.
  #[serde(default)]
  pub status: String,
  /// Send type.
  #[serde(default)]
  pub send_type: String,
  /// Red packet type.
  #[serde(default)]
  pub hb_type: String,
  /// Total count.
  #[serde(default)]
  pub total_num: String,
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: String,
  /// Reason.
  #[serde(default)]
  pub reason: String,
  /// Send time.
  #[serde(default)]
  pub send_time: String,
  /// Refund time.
  #[serde(default)]
  pub refund_time: String,
  /// Refund amount.
  #[serde(default)]
  pub refund_amount: String,
  /// Wishing.
  #[serde(default)]
  pub wishing: String,
  /// Remark.
  #[serde(default)]
  pub remark: String,
  /// Activity name.
  #[serde(default)]
  pub act_name: String,
  /// Raw map for the nested `hblist` element.
  #[serde(default)]
  pub hblist: Option<serde_json::Value>,
}

/// Incoming payment notification (`POST` XML body).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyRequest {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Device info.
  #[serde(default)]
  pub device_info: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Whether the user is subscribed.
  #[serde(default)]
  pub is_subscribe: String,
  /// Sub user openid.
  #[serde(default)]
  pub sub_openid: String,
  /// Trade type.
  #[serde(default)]
  pub trade_type: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Settlement total fee in cents.
  #[serde(default)]
  pub settlement_total_fee: String,
  /// Fee type.
  #[serde(default)]
  pub fee_type: String,
  /// Cash fee in cents.
  #[serde(default)]
  pub cash_fee: String,
  /// Cash fee type.
  #[serde(default)]
  pub cash_fee_type: String,
  /// Coupon fee in cents.
  #[serde(default)]
  pub coupon_fee: String,
  /// Coupon count.
  #[serde(default)]
  pub coupon_count: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Payment end time.
  #[serde(default)]
  pub time_end: String,
}

/// Incoming refund notification (`POST` XML body with encrypted `req_info`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundNotifyRequest {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Base64 AES-256-ECB encrypted XML payload.
  #[serde(default)]
  pub req_info: String,
}

/// Decrypted refund notification payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundNotify {
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// WeChat refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Merchant refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Settlement total fee in cents.
  #[serde(default)]
  pub settlement_total_fee: String,
  /// Refund fee in cents.
  #[serde(default)]
  pub refund_fee: String,
  /// Settlement refund fee in cents.
  #[serde(default)]
  pub settlement_refund_fee: String,
  /// Refund status: `SUCCESS`, `REFUNDCLOSE`, `CHANGE`.
  #[serde(default)]
  pub refund_status: String,
  /// Success time.
  #[serde(default)]
  pub success_time: String,
  /// Refund receiving account.
  #[serde(default)]
  pub refund_recv_accout: String,
  /// Refund account.
  #[serde(default)]
  pub refund_account: String,
  /// Refund request source.
  #[serde(default)]
  pub refund_request_source: String,
}

/// Response XML returned to WeChat after processing a notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyResponse {
  /// `SUCCESS` / `FAIL`.
  pub return_code: String,
  /// Message.
  pub return_msg: String,
}

impl NotifyResponse {
  /// Build a success acknowledgement.
  pub fn success() -> Self {
    Self {
      return_code: "SUCCESS".to_string(),
      return_msg: "OK".to_string(),
    }
  }

  /// Build a failure acknowledgement.
  pub fn fail(message: impl Into<String>) -> Self {
    Self {
      return_code: "FAIL".to_string(),
      return_msg: message.into(),
    }
  }

  /// Serialize to XML.
  pub fn to_xml(&self) -> String {
    let mut fields = BTreeMap::new();
    fields.insert("return_code".to_string(), self.return_code.clone());
    fields.insert("return_msg".to_string(), self.return_msg.clone());
    crate::v2::xml::to_xml(&fields)
  }
}

// ============================================================================
// Request models
// ============================================================================

/// Request body of `POST /pay/unifiedorder`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UnifiedOrderRequest {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Order description shown to the buyer.
  pub body: String,
  /// Total fee in cents.
  pub total_fee: i64,
  /// Client IP address.
  pub spbill_create_ip: String,
  /// Asynchronous notification URL.
  pub notify_url: String,
  /// Trade type: `JSAPI`, `NATIVE`, `APP` or `MWEB`.
  pub trade_type: String,
  /// Device info.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub device_info: Option<String>,
  /// Order detail (JSON string).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub detail: Option<String>,
  /// Attached data returned in notifications.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
  /// Fee type, defaults to `CNY`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub fee_type: Option<String>,
  /// Order start time, `yyyyMMddHHmmss`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub time_start: Option<String>,
  /// Order expiry time, `yyyyMMddHHmmss`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub time_expire: Option<String>,
  /// Goods tag.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub goods_tag: Option<String>,
  /// Product id for `NATIVE` payments.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub product_id: Option<String>,
  /// Buyer openid for `JSAPI` payments.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub openid: Option<String>,
  /// Sub-merchant buyer openid (service-provider mode).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sub_openid: Option<String>,
  /// H5 scene info (serialized as a JSON string).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub scene_info: Option<serde_json::Value>,
  /// Signature type (`MD5` / `HMAC-SHA256`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sign_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /pay/micropay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MicropayRequest {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Order description.
  pub body: String,
  /// Total fee in cents.
  pub total_fee: i64,
  /// Client IP address.
  pub spbill_create_ip: String,
  /// Buyer's payment barcode.
  pub auth_code: String,
  /// Device info.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub device_info: Option<String>,
  /// Order detail (JSON string).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub detail: Option<String>,
  /// Attached data.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
  /// Fee type.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub fee_type: Option<String>,
  /// Goods tag.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub goods_tag: Option<String>,
  /// Payment limit (`no_credit`, ...).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub limit_pay: Option<String>,
  /// Signature type.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sign_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /pay/orderquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderQueryRequest {
  /// Merchant order number (one of `out_trade_no` / `transaction_id` is required).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// WeChat transaction id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub transaction_id: Option<String>,
  /// Device info.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub device_info: Option<String>,
  /// Signature type.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sign_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /pay/closeorder`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CloseOrderRequest {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Signature type.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sign_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /secapi/pay/reverse`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReverseRequest {
  /// Merchant order number (one of `out_trade_no` / `transaction_id` is required).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// WeChat transaction id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub transaction_id: Option<String>,
  /// Signature type.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sign_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /secapi/pay/refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundOrderRequest {
  /// Merchant order number (one of `out_trade_no` / `transaction_id` is required).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// WeChat transaction id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub transaction_id: Option<String>,
  /// Merchant refund number.
  pub out_refund_no: String,
  /// Original order total fee in cents.
  pub total_fee: i64,
  /// Refund fee in cents.
  pub refund_fee: i64,
  /// Refund reason.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub refund_desc: Option<String>,
  /// Refund source (`REFUND_SOURCE_RECHARGE_FUNDS` / `REFUND_SOURCE_UNSETTLED_FUNDS`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub refund_account: Option<String>,
  /// Refund asynchronous notification URL.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// Signature type.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sign_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /pay/refundquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryRefundRequest {
  /// Merchant order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// WeChat transaction id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub transaction_id: Option<String>,
  /// Merchant refund number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_refund_no: Option<String>,
  /// WeChat refund id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub refund_id: Option<String>,
  /// Offset for paginated results.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub offset: Option<i64>,
  /// Signature type.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sign_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /mmpaymkttransfers/promotion/transfers`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferRequest {
  /// Merchant transfer order number.
  pub partner_trade_no: String,
  /// Receiver openid.
  pub openid: String,
  /// Name check mode: `NO_CHECK` or `FORCE_CHECK`.
  pub check_name: String,
  /// Receiver real name (required when `check_name = FORCE_CHECK`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub re_user_name: Option<String>,
  /// Transfer amount in cents.
  pub amount: i64,
  /// Transfer description.
  pub desc: String,
  /// Client IP address.
  pub spbill_create_ip: String,
  /// Device info.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub device_info: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /mmpaymkttransfers/gettransferinfo`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferInfoRequest {
  /// Merchant transfer order number.
  pub partner_trade_no: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /mmpaysptrans/pay_bank`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayBankRequest {
  /// Merchant transfer order number.
  pub partner_trade_no: String,
  /// RSA-encrypted bank card number.
  pub enc_bank_no: String,
  /// RSA-encrypted card holder name.
  pub enc_true_name: String,
  /// Bank code.
  pub bank_code: String,
  /// Transfer amount in cents.
  pub amount: i64,
  /// Transfer description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub desc: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /mmpaysptrans/query_bank`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryBankRequest {
  /// Merchant transfer order number.
  pub partner_trade_no: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// A profit-sharing receiver.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingReceiver {
  /// Receiver type: `MERCHANT_ID` or `PERSONAL_OPENID`.
  #[serde(rename = "type")]
  pub receiver_type: String,
  /// Receiver account.
  pub account: String,
  /// Sharing amount in cents (required when sharing).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub amount: Option<i64>,
  /// Sharing description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,
  /// Receiver full name (when adding a receiver).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<String>,
  /// Relation type (when adding a receiver), e.g. `STORE_OWNER`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub relation_type: Option<String>,
}

/// Request body of `POST /secapi/pay/profitsharing` and `/secapi/pay/multiprofitsharing`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingRequest {
  /// WeChat transaction id.
  pub transaction_id: String,
  /// Merchant profit-sharing order number.
  pub out_order_no: String,
  /// Receivers.
  pub receivers: Vec<ProfitSharingReceiver>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /pay/profitsharingquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingQueryRequest {
  /// WeChat transaction id.
  pub transaction_id: String,
  /// Merchant profit-sharing order number.
  pub out_order_no: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /pay/profitsharingaddreceiver` and `/pay/profitsharingremovereceiver`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingReceiverRequest {
  /// Receiver to add or remove.
  pub receiver: ProfitSharingReceiver,
}

/// Request body of `POST /secapi/pay/profitsharingfinish`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingFinishRequest {
  /// WeChat transaction id.
  pub transaction_id: String,
  /// Merchant profit-sharing order number.
  pub out_order_no: String,
  /// Finish description.
  pub description: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /secapi/pay/profitsharingreturn`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingReturnRequest {
  /// WeChat profit-sharing order id (one of `order_id` / `out_order_no` is required).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub order_id: Option<String>,
  /// Merchant profit-sharing order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_order_no: Option<String>,
  /// Merchant return order number.
  pub out_return_no: String,
  /// Return account type.
  pub return_account_type: String,
  /// Return account.
  pub return_account: String,
  /// Return amount in cents.
  pub return_amount: i64,
  /// Return description.
  pub description: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /pay/profitsharingreturnquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingReturnQueryRequest {
  /// WeChat profit-sharing order id (one of `order_id` / `out_order_no` is required).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub order_id: Option<String>,
  /// Merchant profit-sharing order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_order_no: Option<String>,
  /// Merchant return order number.
  pub out_return_no: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /pay/profitsharingorderamountquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingOrderAmountQueryRequest {
  /// WeChat transaction id.
  pub transaction_id: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /pay/profitsharingmerchantratioquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfitSharingMerchantRatioQueryRequest {
  /// Sub merchant id (one of `sub_mch_id` / `brand_mch_id` is required).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sub_mch_id: Option<String>,
  /// Brand merchant id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub brand_mch_id: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of the red-packet send APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RedPacketRequest {
  /// Merchant bill number.
  pub mch_billno: String,
  /// App id (`wxappid`); defaults to the configured app id when empty.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub wxappid: Option<String>,
  /// Sender name shown in the red packet.
  pub send_name: String,
  /// Receiver openid.
  pub re_openid: String,
  /// Total amount in cents.
  pub total_amount: i64,
  /// Total count (1 for cash / mini program red packets).
  pub total_num: i64,
  /// Wishing message.
  pub wishing: String,
  /// Client IP (required for cash / group red packets).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub client_ip: Option<String>,
  /// Activity name.
  pub act_name: String,
  /// Remark.
  pub remark: String,
  /// Scene id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub scene_id: Option<String>,
  /// Risk info (JSON string).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub risk_info: Option<String>,
  /// Consume merchant id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub consume_mch_id: Option<String>,
  /// Amount type for group red packets (`ALL_RAND`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub amt_type: Option<String>,
  /// Notification way for mini program red packets (`MINI_PROGRAM_JSAPI`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub notify_way: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /mmpaymkttransfers/gethbinfo`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryRedRecordRequest {
  /// Merchant bill number.
  pub mch_billno: String,
  /// App id; defaults to the configured app id when empty.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub appid: Option<String>,
  /// Bill type, defaults to `MCHT`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub bill_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /pay/downloadbill`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DownloadBillRequest {
  /// Bill date in `yyyyMMdd` format.
  pub bill_date: String,
  /// Bill type: `ALL`, `SUCCESS`, `REFUND`, `RECHARGE_REFUND`.
  pub bill_type: String,
  /// Optional compression type (`GZIP`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub tar_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /pay/downloadfundflow`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DownloadFundFlowRequest {
  /// Bill date in `yyyyMMdd` format.
  pub bill_date: String,
  /// Account type: `Basic`, `Operation` or `Fees`.
  pub account_type: String,
  /// Optional compression type (`GZIP`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub tar_type: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /billcommentsp/batchquerycomment`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BatchQueryCommentRequest {
  /// Begin time, `yyyyMMddHHmmss`.
  pub begin_time: String,
  /// End time, `yyyyMMddHHmmss`.
  pub end_time: String,
  /// Offset (0-based).
  pub offset: i64,
  /// Page size (max 10000, optional).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub limit: Option<i64>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request body of `POST /payitil/report` (交易保障).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReportRequest {
  /// Interface URL that was called.
  pub interface_url: String,
  /// Execution time in milliseconds.
  pub execute_time: i64,
  /// Return code of the reported call.
  pub return_code: String,
  /// Return message of the reported call.
  pub return_msg: String,
  /// Result code of the reported call.
  pub result_code: String,
  /// User client IP.
  pub user_ip: String,
  /// Interface return status.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub interface_return_status: Option<String>,
  /// Out trade no.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /payitil/report`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReportResponse {
  /// Communication status.
  #[serde(default)]
  pub return_code: String,
  /// Communication message.
  #[serde(default)]
  pub return_msg: String,
  /// Business result.
  #[serde(default)]
  pub result_code: String,
}

/// Request body of `POST /tools/authcodetoopenid`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuthCodeToOpenIdRequest {
  /// User payment barcode.
  pub auth_code: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

// ============================================================================
// Customs declaration (海关申报)
// ============================================================================

/// Request body of `POST /cgi-bin/mch/customs/customdeclareorder`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomsDeclareOrderRequest {
  /// Merchant order number.
  pub out_trade_no: String,
  /// WeChat transaction id.
  pub transaction_id: String,
  /// Customs code (e.g. `GUANGZHOU_ZS`).
  pub customs: String,
  /// Merchant customs code.
  pub mch_customs_no: String,
  /// Duty paid by (`USER` / `MERCHANT`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub duty: Option<String>,
  /// Declaration type (`MODIFY` for modifying a split order).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub action_type: Option<String>,
  /// Merchant sub-order number (required when splitting orders).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sub_order_no: Option<String>,
  /// Currency (defaults to `CNY`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub fee_type: Option<String>,
  /// Payable amount in cents (required when splitting orders).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub order_fee: Option<i64>,
  /// Freight in cents.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub transport_fee: Option<i64>,
  /// Goods cost in cents.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub product_fee: Option<i64>,
  /// Buyer certificate type (`IDCARD`, `PASSPORT`, `MILITARY_IDCARD`, ...).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub cert_type: Option<String>,
  /// Buyer certificate id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub cert_id: Option<String>,
  /// Buyer certificate name.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub name: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /cgi-bin/mch/customs/customdeclareorder`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomsDeclareOrderResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Declaration state (`PROCESSING`, `UNDECLARED`, `DECLARE_SUCCESS`, `DECLARE_FAIL`).
  #[serde(default)]
  pub state: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Merchant sub-order number.
  #[serde(default)]
  pub sub_order_no: String,
  /// WeChat sub-order id.
  #[serde(default)]
  pub sub_order_id: String,
  /// Last update time.
  #[serde(default)]
  pub modify_time: String,
  /// Certificate verification result.
  #[serde(default)]
  pub cert_check_result: String,
  /// Verification department.
  #[serde(default)]
  pub verify_department: String,
  /// Verification department trade id.
  #[serde(default)]
  pub verify_department_trade_id: String,
}

/// One sub-order in a customs query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomsSubOrder {
  /// Merchant sub-order number.
  #[serde(default)]
  pub sub_order_no: String,
  /// WeChat sub-order id.
  #[serde(default)]
  pub sub_order_id: String,
  /// Merchant customs code.
  #[serde(default)]
  pub mch_customs_no: String,
  /// Customs code.
  #[serde(default)]
  pub customs: String,
  /// Currency.
  #[serde(default)]
  pub fee_type: String,
  /// Goods amount in cents.
  #[serde(default)]
  pub order_fee: String,
  /// Duty in cents.
  #[serde(default)]
  pub duty: String,
  /// Freight in cents.
  #[serde(default)]
  pub transport_fee: String,
  /// Goods amount in cents.
  #[serde(default)]
  pub product_fee: String,
  /// Declaration state.
  #[serde(default)]
  pub state: String,
  /// State explanation.
  #[serde(default)]
  pub explanation: String,
  /// Last update time.
  #[serde(default)]
  pub modify_time: String,
  /// Certificate verification result.
  #[serde(default)]
  pub cert_check_result: String,
}

/// Request body of `POST /cgi-bin/mch/customs/customdeclarequery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomsDeclareQueryRequest {
  /// Customs code.
  pub customs: String,
  /// Merchant order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// WeChat transaction id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub transaction_id: Option<String>,
  /// Merchant sub-order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sub_order_no: Option<String>,
  /// WeChat sub-order id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sub_order_id: Option<String>,
  /// Merchant customs code.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub mch_customs_no: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /cgi-bin/mch/customs/customdeclarequery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomsDeclareQueryResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Number of sub-orders.
  #[serde(default)]
  pub count: String,
  /// Verification department.
  #[serde(default)]
  pub verify_department: String,
  /// Verification department trade id.
  #[serde(default)]
  pub verify_department_trade_id: String,
  /// Parsed sub-orders (`sub_order_no_0`, `state_0`, ...).
  #[serde(default)]
  pub sub_orders: Vec<CustomsSubOrder>,
}

/// Request body of `POST /cgi-bin/mch/newcustoms/customdeclareredeclare`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomsRedeclareRequest {
  /// Customs code.
  pub customs: String,
  /// Merchant customs code.
  pub mch_customs_no: String,
  /// Merchant order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// WeChat transaction id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub transaction_id: Option<String>,
  /// Merchant sub-order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sub_order_no: Option<String>,
  /// WeChat sub-order id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sub_order_id: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /cgi-bin/mch/newcustoms/customdeclareredeclare`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomsRedeclareResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Declaration state.
  #[serde(default)]
  pub state: String,
  /// WeChat transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Merchant sub-order number.
  #[serde(default)]
  pub sub_order_no: String,
  /// WeChat sub-order id.
  #[serde(default)]
  pub sub_order_id: String,
  /// Last update time.
  #[serde(default)]
  pub modify_time: String,
  /// State explanation.
  #[serde(default)]
  pub explanation: String,
}

// ============================================================================
// Papay (代扣 / 签约)
// ============================================================================

/// Request body of `GET /papay/entrustweb` and `POST /papay/preentrustweb`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntrustRequest {
  /// Template id.
  pub plan_id: String,
  /// Merchant contract code.
  pub contract_code: String,
  /// Merchant request serial number.
  pub request_serial: String,
  /// Contract display account shown to the user.
  pub contract_display_account: String,
  /// Notification URL.
  pub notify_url: String,
  /// Contract version (`1.0`).
  pub version: String,
  /// Unix timestamp in seconds.
  pub timestamp: i64,
  /// Client IP address (required by H5 pure signing).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub clientip: Option<String>,
  /// User openid (optional).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub openid: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /papay/preentrustweb`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntrustAppPreResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Pre-signing id (valid for 10 minutes).
  #[serde(default)]
  pub pre_entrustweb_id: String,
  /// Mini program username.
  #[serde(default)]
  pub miniprogram_username: String,
  /// Mini program path.
  #[serde(default)]
  pub miniprogram_path: String,
}

/// Response of `GET /papay/h5entrustweb`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntrustH5Response {
  /// Communication status.
  #[serde(default)]
  pub return_code: String,
  /// Communication message.
  #[serde(default)]
  pub return_msg: String,
  /// Business result.
  #[serde(default)]
  pub result_code: String,
  /// Business result message.
  #[serde(default)]
  pub result_msg: String,
  /// H5 signing redirect URL.
  #[serde(default)]
  pub redirect_url: String,
}

/// Request body of `POST /pay/contractorder` (contract signing during payment).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntrustPayingRequest {
  /// Contract merchant id.
  pub contract_mchid: String,
  /// Contract app id.
  pub contract_appid: String,
  /// Merchant order number.
  pub out_trade_no: String,
  /// Order description.
  pub body: String,
  /// Total fee in cents.
  pub total_fee: i64,
  /// Client IP address.
  pub spbill_create_ip: String,
  /// Trade type.
  pub trade_type: String,
  /// Template id.
  pub plan_id: String,
  /// Merchant contract code.
  pub contract_code: String,
  /// Merchant request serial number.
  pub request_serial: String,
  /// Contract display account.
  pub contract_display_account: String,
  /// Payment notification URL.
  pub notify_url: String,
  /// Contract notification URL.
  pub contract_notify_url: String,
  /// User openid.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub openid: Option<String>,
  /// Device info.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub device_info: Option<String>,
  /// Attached data.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
  /// Product id for `NATIVE` payments.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub product_id: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /pay/contractorder`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntrustPayingResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Contract result code (`0` success).
  #[serde(default)]
  pub contract_result_code: String,
  /// Contract error code.
  #[serde(default)]
  pub contract_err_code: String,
  /// Contract error description.
  #[serde(default)]
  pub contract_err_code_des: String,
  /// Prepay id.
  #[serde(default)]
  pub prepay_id: String,
  /// Trade type.
  #[serde(default)]
  pub trade_type: String,
  /// QR code URL (NATIVE).
  #[serde(default)]
  pub code_url: String,
  /// Template id.
  #[serde(default)]
  pub plan_id: String,
  /// Request serial number.
  #[serde(default)]
  pub request_serial: String,
  /// Merchant contract code.
  #[serde(default)]
  pub contract_code: String,
  /// Contract display account.
  #[serde(default)]
  pub contract_display_account: String,
  /// H5 payment URL.
  #[serde(default)]
  pub mweb_url: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
}

/// Request body of `POST /pay/pappayapply` (apply a deduction).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntrustApplyPayRequest {
  /// Order description.
  pub body: String,
  /// Merchant order number.
  pub out_trade_no: String,
  /// Total fee in cents.
  pub total_fee: i64,
  /// Payment notification URL.
  pub notify_url: String,
  /// Trade type (`PAP`).
  pub trade_type: String,
  /// Contract id.
  pub contract_id: String,
  /// Fee type (`CNY`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub fee_type: Option<String>,
  /// Attached data.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
  /// Client IP address.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub spbill_create_ip: Option<String>,
  /// Deduction purpose (`NO_PURPOSE` or the custom purpose configured in the plan).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub purpose: Option<String>,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /pay/pappayapply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntrustApplyPayResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
}

/// Request body of `POST /papay/deletecontract`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntrustDeleteRequest {
  /// Contract id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub contract_id: Option<String>,
  /// Merchant contract code.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub contract_code: Option<String>,
  /// Plan id (required when terminating by `contract_code`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub plan_id: Option<String>,
  /// Termination remark.
  pub contract_termination_remark: String,
  /// Contract version (`1.0`).
  pub version: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /papay/deletecontract`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntrustDeleteResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Template id.
  #[serde(default)]
  pub plan_id: String,
  /// Contract id.
  #[serde(default)]
  pub contract_id: String,
  /// Merchant contract code.
  #[serde(default)]
  pub contract_code: String,
}

/// Request body of `POST /papay/querycontract`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntrustQueryRequest {
  /// Contract id.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub contract_id: Option<String>,
  /// Merchant contract code.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub contract_code: Option<String>,
  /// Plan id (required when querying by `contract_code`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub plan_id: Option<String>,
  /// Contract version (`1.0`).
  pub version: String,
  /// Extra fields merged into the request.
  #[serde(flatten)]
  pub extra: BTreeMap<String, serde_json::Value>,
}

/// Response of `POST /papay/querycontract`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntrustQueryResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: WxResponse,
  /// Request serial number.
  #[serde(default)]
  pub request_serial: String,
  /// Template id.
  #[serde(default)]
  pub plan_id: String,
  /// Contract id.
  #[serde(default)]
  pub contract_id: String,
  /// Merchant contract code.
  #[serde(default)]
  pub contract_code: String,
  /// Contract display account.
  #[serde(default)]
  pub contract_display_account: String,
  /// Contract state (`0` unsigned, `1` signed, `2` terminated).
  #[serde(default)]
  pub contract_state: String,
  /// Signing time.
  #[serde(default)]
  pub contract_signed_time: String,
  /// Expiry time.
  #[serde(default)]
  pub contract_expired_time: String,
  /// Termination time.
  #[serde(default)]
  pub contract_terminated_time: String,
  /// Termination mode (`1` merchant, `2` user, `3` API).
  #[serde(default)]
  pub contract_termination_mode: String,
  /// Termination remark.
  #[serde(default)]
  pub contract_termination_remark: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
}

// ============================================================================
// Open Platform OAuth2 (微信开放平台 / 公众平台 OAuth2)
// ============================================================================

/// Response of `GET /sns/oauth2/access_token` and `GET /sns/oauth2/refresh_token`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Oauth2AccessToken {
  /// OAuth2 access token.
  #[serde(default)]
  pub access_token: String,
  /// Lifetime in seconds.
  #[serde(default)]
  pub expires_in: i64,
  /// Refresh token.
  #[serde(default)]
  pub refresh_token: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Granted scopes (comma separated).
  #[serde(default)]
  pub scope: String,
  /// Whether the user is a snapshot user.
  #[serde(default)]
  pub is_snapshotuser: i64,
  /// Union id.
  #[serde(default)]
  pub unionid: String,
  /// Error code (`0` success).
  #[serde(default)]
  pub errcode: i64,
  /// Error message.
  #[serde(default)]
  pub errmsg: String,
}

/// Response of `GET /sns/auth`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Oauth2CheckTokenResponse {
  /// Error code (`0` valid).
  #[serde(default)]
  pub errcode: i64,
  /// Error message.
  #[serde(default)]
  pub errmsg: String,
}

impl Oauth2CheckTokenResponse {
  /// Returns true when the access token is valid.
  pub fn is_valid(&self) -> bool {
    self.errcode == 0
  }
}

/// Response of `GET /sns/userinfo`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Oauth2UserInfo {
  /// User openid.
  #[serde(default)]
  pub openid: String,
  /// Nickname.
  #[serde(default)]
  pub nickname: String,
  /// Gender: `1` male, `2` female, `0` unknown.
  #[serde(default)]
  pub sex: i64,
  /// City.
  #[serde(default)]
  pub city: String,
  /// Province.
  #[serde(default)]
  pub province: String,
  /// Country.
  #[serde(default)]
  pub country: String,
  /// Avatar URL.
  #[serde(default)]
  pub headimgurl: String,
  /// Privileges.
  #[serde(default)]
  pub privilege: Vec<String>,
  /// Union id.
  #[serde(default)]
  pub unionid: String,
  /// Error code.
  #[serde(default)]
  pub errcode: i64,
  /// Error message.
  #[serde(default)]
  pub errmsg: String,
}
