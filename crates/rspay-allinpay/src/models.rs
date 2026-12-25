//! Wire models for Allinpay (通联支付) APIs.

use serde::{Deserialize, Serialize};

/// Common response envelope.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ErrorCode {
  /// Business code (`SUCCESS` on success).
  #[serde(default)]
  pub retcode: String,
  /// Business message.
  #[serde(default)]
  pub retmsg: String,
  /// Response signature.
  #[serde(default)]
  pub sign: String,
  /// Merchant id.
  #[serde(default)]
  pub cusid: String,
  /// App id.
  #[serde(default)]
  pub appid: String,
}

/// Unified pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Allinpay transaction id.
  #[serde(default)]
  pub trxid: String,
  /// Channel transaction id.
  #[serde(default)]
  pub chnltrxid: String,
  /// Merchant order number.
  #[serde(default)]
  pub reqsn: String,
  /// Random string.
  #[serde(default)]
  pub randomstr: String,
  /// Transaction status.
  #[serde(default)]
  pub trxstatus: String,
  /// Finish time.
  #[serde(default)]
  pub fintime: String,
  /// Error message.
  #[serde(default)]
  pub errmsg: String,
  /// Pay info (QR code / SDK params).
  #[serde(default)]
  pub payinfo: String,
}

/// Scan pay / query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScanPayRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Allinpay transaction id.
  #[serde(default)]
  pub trxid: String,
  /// Channel transaction id.
  #[serde(default)]
  pub chnltrxid: String,
  /// Merchant order number.
  #[serde(default)]
  pub reqsn: String,
  /// Transaction status.
  #[serde(default)]
  pub trxstatus: String,
  /// Payer account.
  #[serde(default)]
  pub acct: String,
  /// Transaction type.
  #[serde(default)]
  pub trxcode: String,
  /// Finish time.
  #[serde(default)]
  pub fintime: String,
  /// Error message.
  #[serde(default)]
  pub errmsg: String,
  /// Random string.
  #[serde(default)]
  pub randomstr: String,
  /// Initial amount.
  #[serde(default)]
  pub initamt: String,
  /// Transaction amount.
  #[serde(default)]
  pub trxamt: String,
  /// Fee.
  #[serde(default)]
  pub fee: String,
  /// Channel merchant id.
  #[serde(default)]
  pub cmid: String,
  /// Channel id.
  #[serde(default)]
  pub chnlid: String,
  /// Channel data.
  #[serde(default)]
  pub chnldata: String,
  /// Account type.
  #[serde(default)]
  pub accttype: String,
}

/// Native pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NativePayRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Merchant order number.
  #[serde(default)]
  pub reqsn: String,
  /// Transaction status.
  #[serde(default)]
  pub trxstatus: String,
  /// Error message.
  #[serde(default)]
  pub errmsg: String,
  /// QR code content.
  #[serde(default)]
  pub payinfo: String,
  /// Random string.
  #[serde(default)]
  pub randomstr: String,
}

/// Native close response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NativeCloseRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Transaction status.
  #[serde(default)]
  pub trxstatus: String,
  /// Error message.
  #[serde(default)]
  pub errmsg: String,
  /// Random string.
  #[serde(default)]
  pub randomstr: String,
}

/// Refund / cancel response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Allinpay transaction id.
  #[serde(default)]
  pub trxid: String,
  /// Merchant order number.
  #[serde(default)]
  pub reqsn: String,
  /// Transaction status.
  #[serde(default)]
  pub trxstatus: String,
  /// Finish time.
  #[serde(default)]
  pub fintime: String,
  /// Error message.
  #[serde(default)]
  pub errmsg: String,
  /// Fee.
  #[serde(default)]
  pub fee: String,
  /// Transaction type.
  #[serde(default, rename = "trxCode")]
  pub trx_code: String,
  /// Random string.
  #[serde(default)]
  pub randomstr: String,
  /// Channel transaction id.
  #[serde(default)]
  pub chnltrxid: String,
}

/// Close response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CloseRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Transaction status.
  #[serde(default)]
  pub trxstatus: String,
}

/// Query confirm response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryConfirmRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: ErrorCode,
  /// Platform transaction id.
  #[serde(default)]
  pub trxid: String,
  /// Channel transaction id.
  #[serde(default)]
  pub chnltrxid: String,
  /// Merchant order number.
  #[serde(default)]
  pub reqsn: String,
  /// Transaction status.
  #[serde(default)]
  pub trxstatus: String,
  /// Payer account.
  #[serde(default)]
  pub acct: String,
  /// Transaction type.
  #[serde(default)]
  pub trxcode: String,
  /// Finish time.
  #[serde(default)]
  pub fintime: String,
  /// Error message.
  #[serde(default)]
  pub errmsg: String,
  /// Random string.
  #[serde(default)]
  pub randomstr: String,
  /// Transaction amount.
  #[serde(default)]
  pub trxamt: String,
  /// Channel merchant id.
  #[serde(default)]
  pub cmid: String,
  /// Channel id.
  #[serde(default)]
  pub chnlid: String,
  /// Initial amount.
  #[serde(default)]
  pub initamt: String,
  /// Fee.
  #[serde(default)]
  pub fee: String,
  /// Channel data.
  #[serde(default)]
  pub chnldata: String,
  /// Account type.
  #[serde(default)]
  pub accttype: String,
}

/// Typed Allinpay asynchronous notification payload (form-urlencoded fields).
///
/// Unknown or extension fields remain available in `fields`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AllinpayNotify {
  /// Platform transaction id (`trxid`).
  #[serde(default)]
  pub trxid: String,
  /// Channel transaction id (`chnltrxid`).
  #[serde(default)]
  pub chnltrxid: String,
  /// Merchant order number (`reqsn`).
  #[serde(default)]
  pub reqsn: String,
  /// Transaction status (`trxstatus`).
  #[serde(default)]
  pub trxstatus: String,
  /// Transaction amount in cents (`trxamt`).
  #[serde(default)]
  pub trxamt: String,
  /// Transaction type (`trxcode`).
  #[serde(default)]
  pub trxcode: String,
  /// Finish time (`fintime`).
  #[serde(default)]
  pub fintime: String,
  /// Payer account (`acct`).
  #[serde(default)]
  pub acct: String,
  /// Error message (`errmsg`).
  #[serde(default)]
  pub errmsg: String,
  /// Merchant reserved field (`trxreserve`).
  #[serde(default)]
  pub trxreserve: String,
  /// Signature.
  #[serde(default)]
  pub sign: String,
  /// All url-decoded notification fields.
  #[serde(skip)]
  pub fields: std::collections::BTreeMap<String, String>,
}
