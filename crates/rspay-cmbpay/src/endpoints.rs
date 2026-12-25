//! CMB (招商银行) aggregated payment endpoints and protocol constants.

/// CMB production host.
pub const HOST_PROD: &str = "https://api.cmbchina.com";
/// CMB UAT host.
pub const HOST_UAT: &str = "https://api.cmburl.cn:8065";

/// Communication / business success marker.
pub const RESULT_SUCCESS: &str = "SUCCESS";
/// Communication / business failure marker.
pub const RESULT_FAIL: &str = "FAIL";
/// Platform internal error code: the transaction result is unknown and must be
/// confirmed by querying.
pub const ERR_SYSTEM_ERROR: &str = "SYSTERM_ERROR";

/// Bill check host — integration test environment.
pub const BILL_CHECK_HOST_ST: &str = "https://api.cmburl.cn:8065/bill/chk";
/// Bill check host — UAT environment.
pub const BILL_CHECK_HOST_UAT: &str = "https://api.cmburl.cn:8065/bill/check";
/// Bill check host — production environment.
pub const BILL_CHECK_HOST_PRD: &str = "https://api.cmbchina.com/bill/check";

/// Bill record endpoint path (appended to the bill check host).
pub const PATH_BILL_RECORD: &str = "/adapter";

/// Payment QR code apply (4.1).
pub const PATH_QR_CODE_APPLY: &str = "/polypay/v1.0/mchorders/qrcodeapply";
/// Payment result query (4.2).
pub const PATH_ORDER_QUERY: &str = "/polypay/v1.0/mchorders/orderquery";
/// Refund apply (4.4).
pub const PATH_REFUND: &str = "/polypay/v1.0/mchorders/refund";
/// Refund result query (4.5).
pub const PATH_REFUND_QUERY: &str = "/polypay/v1.0/mchorders/refundquery";
/// Barcode payment (4.8).
pub const PATH_PAY: &str = "/polypay/v1.0/mchorders/pay";
/// WeChat unified order (4.10).
pub const PATH_ONLINE_PAY: &str = "/polypay/v1.0/mchorders/onlinepay";
/// Barcode payment cancel (4.9).
pub const PATH_CANCEL: &str = "/polypay/v1.0/mchorders/cancel";
/// Close order (4.7).
pub const PATH_CLOSE: &str = "/polypay/v1.0/mchorders/close";
/// Service window (服务窗) pay (4.11).
pub const PATH_SERV_PAY: &str = "/polypay/v1.0/mchorders/servpay";
/// Alipay native QR pay (4.12).
pub const PATH_ZFB_QR_CODE: &str = "/polypay/v1.0/mchorders/zfbqrcode";
/// Statement download URL query (4.13).
pub const PATH_STATEMENT_URL: &str = "/polypay/v1.0/mchorders/statementurl";
/// Merchant key set (2.4).
pub const PATH_KEY_SET: &str = "/polypay/v1.0/mchkey/keyset";
/// Order QR code apply (4.14).
pub const PATH_ORDER_QR_CODE_APPLY: &str = "/polypay/v1.0/mchorders/orderqrcodeapply";
/// WeChat mini program order (4.15).
pub const PATH_MINI_APP_ORDER_APPLY: &str = "/polypay/v1.0/mchorders/MiniAppOrderApply";
/// UnionPay cloud quick pass (4.16).
pub const PATH_CLOUD_PAY: &str = "/polypay/v1.0/mchorders/cloudpay";
/// e-CNY unified order (4.17).
pub const PATH_ECNY_UNIFIED_ORDER: &str = "/polypay/v1.0/mchorders/ecny/unifiedOrder";
/// e-CNY unified payment (4.18).
pub const PATH_ECNY_UNIFIED_PAYMENT: &str = "/polypay/v1.0/mchorders/ecny/unifiedPayment";
/// e-CNY sub-wallet payment (4.19).
pub const PATH_ECNY_SUBWALLET_PAY: &str = "/polypay/v1.0/mchorders/ecny/subwalletpay";
/// e-CNY sub-wallet payment with contract (4.20).
pub const PATH_ECNY_CONTRACT_SUBWALLET_PAY: &str = "/polypay/v1.0/mchorders/ecny/contractsubwalletpay";
/// e-CNY unified order with contract (4.21).
pub const PATH_ECNY_CONTRACT_UNIFIED_ORDER: &str = "/polypay/v1.0/mchorders/ecny/contractUnifiedOrder";
/// WeChat PAP (委托代扣) (4.22).
pub const PATH_PAP: &str = "/polypay/v1.0/mchorders/pap";
/// WeChat PAP result query (4.23).
pub const PATH_PAP_ORDER_QUERY: &str = "/polypay/v1.0/mchorders/paporderquery";
/// WeChat PAP with PayScore (4.22).
pub const PATH_PAP2: &str = "/polypay/v1.0/mchorders/pap2";
/// Alipay APP pay (4.24).
pub const PATH_ZFB_APP: &str = "/polypay/v1.0/mchorders/zfbapp";
/// Alipay WAP pay (4.25).
pub const PATH_ZFB_WAP: &str = "/polypay/v1.0/mchorders/zfbwap";
/// WeChat PayScore pre-authorization (4.26).
pub const PATH_PAY_SCORE_PERMISSIONS: &str = "/polypay/v1.0/mchorders/payscore/permissions";
/// WeChat PayScore pre-authorization query (4.27).
pub const PATH_PAY_SCORE_QUERY_PERMISSIONS: &str = "/polypay/v1.0/mchorders/payscore/querypermissions";
/// WeChat PayScore terminate authorization (4.28).
pub const PATH_PAY_SCORE_TERMINATE_PERMISSIONS: &str =
  "/polypay/v1.0/mchorders/payscore/terminatepermissions";
/// WeChat PayScore create order (4.30).
pub const PATH_PAY_SCORE_ORDER: &str = "/polypay/v1.0/mchorders/payscore/order";
/// WeChat PayScore complete order (4.31).
pub const PATH_PAY_SCORE_COMPLETE_ORDER: &str = "/polypay/v1.0/mchorders/payscore/completeorder";
/// WeChat PayScore query order (4.32).
pub const PATH_PAY_SCORE_QUERY_ORDER: &str = "/polypay/v1.0/mchorders/payscore/queryorder";
/// WeChat PayScore cancel order (4.33).
pub const PATH_PAY_SCORE_CANCEL_ORDER: &str = "/polypay/v1.0/mchorders/payscore/cancelorder";
/// WeChat PayScore modify order amount (4.34).
pub const PATH_PAY_SCORE_MODIFY_ORDER: &str = "/polypay/v1.0/mchorders/payscore/modifyorder";
/// Smart contract profit sharing (4.36).
pub const PATH_ECNY_CONTRACT_BENEFIT: &str = "/polypay/v1.0/mchorders/ecny/contractBenefit";
/// WeChat auth code to openid (4.37).
pub const PATH_OPEN_ID_QRY_BY_AC: &str = "/polypay/v1.0/mchorders/openidqrybyac";
/// Alipay pay-after-use unified payment (4.38).
pub const PATH_PAY_AFTER_USER_PAY: &str = "/polypay/v1.0/mchorders/payafteruser/pay";
/// Alipay merchant pre-content consultation.
pub const PATH_ALIPAY_MARKETING_CONSULT: &str = "/polypay/v1.0/mchorders/alipay/marketing/consult";
/// Alipay share token create.
pub const PATH_ALIPAY_SHARE_TOKEN_CREATE: &str = "/polypay/v1.0/mchorders/alipay/sharetoken/create";

/// Bill record response code: bill file is ready.
pub const BILL_RECORD_CODE_SUCCESS: &str = "SUC000000";
/// Bill record response code: bill not generated yet.
pub const BILL_RECORD_CODE_NOT_GENERATED_1: &str = "PMS05V0";
/// Bill record response code: bill not generated yet (alternate).
pub const BILL_RECORD_CODE_NOT_GENERATED_2: &str = "PMS0RV0";
/// Bill record response code: no bill for the day.
pub const BILL_RECORD_CODE_NO_BILL_1: &str = "PMS05V1";
/// Bill record response code: no bill for the day (alternate).
pub const BILL_RECORD_CODE_NO_BILL_2: &str = "PMS0RV1";
/// Bill record response code: bill file is empty.
pub const BILL_RECORD_CODE_BILL_EMPTY: &str = "PMS0RT2";

/// Settlement status: fully settled.
pub const SETTLE_STATUS_ALL: &str = "S";
/// Settlement status: not settled.
pub const SETTLE_STATUS_NONE: &str = "F";
/// Settlement status: partially settled.
pub const SETTLE_STATUS_PARTIAL: &str = "T";
