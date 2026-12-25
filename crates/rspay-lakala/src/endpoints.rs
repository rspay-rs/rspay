//! Lakala (拉卡拉) endpoint path templates.
//!
//! Templates use `{}` placeholders in the same order as the corresponding
//! client method arguments (`partner_code`, `order_id`, ...).

/// Create a QR code order (`PUT`). `{}` = partner_code, order_id.
pub const NEW_QRCODE_ORDER: &str = "/api/v1.0/gateway/partners/{}/orders/{}";
/// Create a native QR code order (`PUT`). `{}` = partner_code, order_id.
pub const NEW_NATIVE_QRCODE_ORDER: &str = "/api/v1.0/gateway/partners/{}/native_orders/{}";
/// QR code payment jump page (`GET`). `{}` = partner_code, order_id.
pub const QRCODE_PAY: &str = "/api/v1.0/gateway/partners/{}/orders/{}/pay";

/// Create a JSAPI order (`PUT`). `{}` = partner_code, order_id.
pub const NEW_JSAPI_ORDER: &str = "/api/v1.0/jsapi_gateway/partners/{}/orders/{}";
/// Create a native JSAPI (offline) order (`PUT`). `{}` = partner_code, order_id.
pub const NEW_NATIVE_JSAPI_ORDER: &str = "/api/v1.0/gateway/partners/{}/native_jsapi/{}";
/// WeChat JSAPI payment jump page (`GET`). `{}` = partner_code, order_id.
pub const WECHAT_JSAPI_PAY: &str = "/api/v1.0/wechat_jsapi_gateway/partners/{}_order_{}";
/// Alipay JSAPI payment jump page (`GET`). `{}` = partner_code, order_id.
pub const ALIPAY_JSAPI_PAY: &str = "/api/v1.0/gateway/alipay/partners/{}/orders/{}/app_pay";
/// Alipay+ JSAPI payment jump page (`GET`). `{}` = partner_code, order_id.
pub const ALIPAY_PLUS_JSAPI_PAY: &str = "/api/v1.0/alipay_connect/partners/{}/orders/{}/web_pay";

/// Create an H5 payment order (`PUT`). `{}` = partner_code, order_id.
pub const NEW_H5_ORDER: &str = "/api/v1.0/h5_payment/partners/{}/orders/{}";
/// H5 payment jump page (`GET`). `{}` = partner_code, order_id.
pub const H5_PAY: &str = "/api/v1.0/h5_payment/partners/{}/orders/{}/pay";
/// Alipay+ H5 payment jump page (`GET`). `{}` = partner_code, order_id.
pub const ALIPAY_PLUS_H5_PAY: &str = "/api/v1.0/alipay_connect/partners/{}/orders/{}/web_pay";

/// Create a mini program order (`PUT`). `{}` = partner_code, order_id.
pub const NEW_MINI_PROGRAM_ORDER: &str = "/api/v1.0/gateway/partners/{}/microapp_orders/{}";

/// Create a retail (offline) order (`PUT`). `{}` = partner_code, order_id.
pub const NEW_RETAIL_ORDER: &str = "/api/v1.0/micropay/partners/{}/orders/{}";
/// Create a retail QR code order (`PUT`). `{}` = partner_code, order_id.
pub const NEW_RETAIL_QRCODE_ORDER: &str = "/api/v1.0/retail_qrcode/partners/{}/orders/{}";

/// Create a channel web gateway order (`PUT`). `{}` = partner_code, order_id.
pub const NEW_WEB_GATEWAY_ORDER: &str = "/api/v1.0/web_gateway/partners/{}/orders/{}";

/// Create an SDK payment order (`PUT`). `{}` = partner_code, order_id.
pub const NEW_SDK_PAYMENT_ORDER: &str = "/api/v1.0/gateway/partners/{}/app_orders/{}";

/// Create a customs report (non-separate, `PUT`). `{}` = partner_code, partner_report_id.
pub const CREATE_REPORT_SINGLE: &str = "/api/v1.0/customs/partners/{}/customs_declare/reports/{}";
/// Create a customs report (separate, `PUT`). `{}` = partner_code, partner_report_id,
/// partner_sub_report_id.
pub const CREATE_REPORT_SEPARATE: &str =
  "/api/v1.0/customs/partners/{}/customs_declare/reports/{}/sub_reports/{}";
/// Query customs report status (`GET`). `{}` = partner_code, partner_report_id.
pub const QUERY_REPORT_STATUS: &str = "/api/v1.0/customs/partners/{}/customs_declare/reports/{}";
/// Query customs sub-report status (`GET`). `{}` = partner_code, partner_report_id,
/// partner_sub_report_id.
pub const QUERY_REPORT_SUB_STATUS: &str =
  "/api/v1.0/customs/partners/{}/customs_declare/reports/{}/sub_reports/{}";
/// Modify customs report (non-separate, `PUT`). `{}` = partner_code, partner_report_id.
pub const MODIFY_REPORT_SINGLE: &str = "/api/v1.0/customs/partners/{}/customs_declare_modify/reports/{}";
/// Modify customs report (separate, `PUT`). `{}` = partner_code, partner_report_id,
/// partner_sub_report_id.
pub const MODIFY_REPORT_SEPARATE: &str =
  "/api/v1.0/customs/partners/{}/customs_declare_modify/reports/{}/sub_reports/{}";
/// Resend customs report (non-separate, `PUT`). `{}` = partner_code, partner_report_id.
pub const RESEND_REPORT_SINGLE: &str = "/api/v1.0/customs/partners/{}/customs_redeclare/reports/{}";
/// Resend customs sub-report (`PUT`). `{}` = partner_code, partner_report_id,
/// partner_sub_report_id.
pub const RESEND_REPORT_SEPARATE: &str =
  "/api/v1.0/customs/partners/{}/customs_redeclare/reports/{}/sub_reports/{}";

/// Get current exchange rates (`GET`). `{}` = partner_code.
pub const GET_EXCHANGE_RATE: &str = "/api/v1.0/gateway/partners/{}/channel_exchange_rate";
/// Get encryption key (`GET`). `{}` = partner_code.
pub const GET_ENCRYPT: &str = "/api/v1.0/gateway/partners/{}/encrypt";
/// Close order (`PUT`). `{}` = partner_code, order_id.
pub const CLOSE_ORDER: &str = "/api/v1.0/gateway/partners/{}/orders/{}/cancel";
/// Query order status (`GET`). `{}` = partner_code, order_id.
pub const GET_ORDER_STATUS: &str = "/api/v1.0/gateway/partners/{}/orders/{}";
/// Apply refund (`PUT`). `{}` = partner_code, order_id, refund_id.
pub const APPLY_REFUND: &str = "/api/v1.0/gateway/partners/{}/orders/{}/refunds/{}";
/// Query refund status (`GET`). `{}` = partner_code, order_id, refund_id.
pub const GET_REFUND_STATUS: &str = "/api/v1.0/gateway/partners/{}/orders/{}/refunds/{}";
/// Query order list (`GET`). `{}` = partner_code.
pub const QUERY_ORDER_LIST: &str = "/api/v1.0/gateway/partners/{}/orders";
/// Query transaction list (`GET`). `{}` = partner_code.
pub const QUERY_TRANSACTION_LIST: &str = "/api/v1.0/gateway/partners/{}/transactions";
/// Query settlements (`GET`). `{}` = partner_code.
pub const QUERY_SETTLEMENTS: &str = "/api/v1.0/gateway/partners/{}/settlements";
/// Consult available payment wallets (`POST`). `{}` = partner_code.
pub const QUERY_CONSULT_PAYMENT: &str = "/api/v1.0/gateway/partners/{}/consult_payment";
/// Get coupon information (`GET`). `{}` = partner_code, coupon_id.
pub const GET_COUPON: &str = "/api/v1.0/{}/coupon/{}";
