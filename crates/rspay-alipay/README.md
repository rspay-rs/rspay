# rspay-alipay

[![Crates.io](https://img.shields.io/crates/v/rspay-alipay.svg)](https://crates.io/crates/rspay-alipay)
[![docs.rs](https://img.shields.io/docsrs/rspay-alipay)](https://docs.rs/rspay-alipay)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

Alipay (支付宝) channel for rspay, covering openapi v2 and OpenAPI v3.

## Features

- RSA2 / RSA request signing, PKCS#1 and PKCS#8 keys, bare base64 keys
- Public-key mode and public-key certificate mode (`app_cert_sn`, `alipay_root_cert_sn`)
- Asynchronous notification verification and typed parsing: `parse_notify` -> `AlipayNotify`
  (`fund_bill_list` / `voucher_detail_list` expanded, raw params preserved)
- v2: `alipay.trade.precreate`, `alipay.trade.create`, `alipay.trade.app.pay`,
  `alipay.trade.wap.pay`, `alipay.trade.page.pay`
- v2: `alipay.trade.query`, `alipay.trade.close`, `alipay.trade.cancel`, `alipay.trade.refund`,
  `alipay.trade.page.refund`, `alipay.trade.fastpay.refund.query`
- v2: `alipay.trade.pay` (条码支付), `alipay.trade.order.pay`, `alipay.trade.orderinfo.sync`
- v2: `alipay.trade.customs.declare` (报关)
- v2: 订阅（`alipay.trade.product.*` / `price.*` / `customer.create` / `subscription.*`）
- v2: 支付开票（`alipay.commerce.ec.industryinvoice.invoiceapply.*` / `company.query`）
- v2: 营销（现金红包活动 `alipay.marketing.campaign.cash.*`、营销卡片 `alipay.marketing.card.*`、
  推广二维码 `alipay.open.app.qrcode.create`、订单券咨询 `alipay.marketing.campaign.order.voucher.consult`）
- v2: 支付券 / 商家券活动（`alipay.marketing.activity.voucher.*`、`alipay.marketing.activity.ordervoucher.*`、
  `alipay.marketing.material.image.upload`）、活动查询（`alipay.marketing.activity.batchquery` / `consult` / `query` /
  `merchant.batchquery` / `app.batchquery` / `shop.batchquery` / `goods.batchquery` /
  `user.batchqueryvoucher` / `user.queryvoucher`）、推广计划（`alipay.marketing.activity.delivery.create` /
  `query` / `stop` / `changed`）
- v2: 旧版 MAPI 报关（`alipay.acquire.customs`、`alipay.overseas.acquire.customs.query`，RSA/SHA-1 表单签名）、
  通用跳转签名 `page_execute`、`user_agreement_page_sign_in_app`、`data_bill_download_url_query`
- v2: 会员 / 用户（`alipay.system.oauth.token`、`alipay.user.info.share`、`alipay.open.auth.userauth.relationship.query`、
  `alipay.user.deloauth.detail.query`、`alipay.user.certify.open.*`、`alipay.user.agreement.*`、
  `alipay.user.alipaypoint.*`、`alipay.user.charity.recordexist.query`、`alipay.user.family.*`）
- v2: 芝麻信用（`zhima.credit.score.get`、`zhima.credit.ep.scene.*`、`zhima.merchant.zmgo.*`、
  `zhima.credit.pe.zmgo.*`、`zhima.credit.payafteruse.*`、`zhima.customer.jobworth.*`）
- v2: ISV 应用授权（`alipay.open.auth.token.app`、`alipay.open.auth.token.app.query`、
  `alipay.open.auth.appauth.invite.create`、`alipay.open.app.alipaycert.download`）、
  分账关系与结算（`alipay.trade.royalty.relation.*`、`alipay.trade.settle.confirm`、
  `alipay.trade.order.onsettle.query`、`alipay.trade.royalty.rate.query`）、
  风控与营销咨询（`alipay.security.risk.customerrisk.send`、`alipay.pay.app.marketing.consult`）
- v2: `alipay.trade.order.settle` / `settle.query` (分账), `alipay.fund.trans.uni.transfer` /
  `common.query` / `order.query` / `refund` (转账), `alipay.fund.account.query` (账户查询),
  `alipay.fund.trans.payee.bind.query` (收款账号绑定查询),
  `alipay.fund.auth.order.freeze` / `voucher.create` / `unfreeze`,
  `alipay.fund.auth.operation.detail.query` / `cancel` (资金授权 / 预授权),
  `alipay.data.dataservice.bill.downloadurl.query` (对账单)
- v2: 人脸核身 / 活体检测（`datadigital.fincloud.generalsaas.face.*`）、OCR（`datadigital.fincloud.generalsaas.ocr.*`）、
  刷脸支付（`zoloz.authentication.smilepay.initialize`、`zoloz.authentication.customer.ftoken.query`）
- v2: 数据与广告（`alipay.data.bill.balance.query` / `accountlog.query` / `ereceipt.apply` / `ereceipt.query`、
  `alipay.data.dataservice.ad.*`、`alipay.data.dataservice.xlight.task.query`）、特殊费率申请
  （`alipay.open.fee.adjust.apply`，multipart）
- v2: 风控与投诉（`alipay.security.risk.complaint.*`、`alipay.security.risk.marketing.*` /
  `industry.*` / `content.sync.detect`）、commerce（`alipay.commerce.*`）、蚂蚁店铺（`ant.merchant.expand.*`）、
  口碑（`koubei.trade.*`）、棋盘密云（`alipay.merchant.qipan.*` / `alipay.marketing.qipan.*`）
- v2: 第三方应用开发（`alipay.open.app.api.query` / `field.apply` / `scene.query` / `field.query`、
  `alipay.open.appinfo.modify` / `query`）、会员卡开卡表单 / 消息通知（`alipay.marketing.card.formtemplate.set` /
  `message.notify`）、门店素材上传（`alipay.offline.material.image.upload`，multipart）
- v2: 批量转账（`alipay.fund.batch.create` / `close` / `detail.query`）、现金红包支付
  （`alipay.fund.trans.app.pay` / `page.pay`）、App 预授权冻结（`alipay.fund.auth.order.app.freeze`）、
  订单咨询（`alipay.trade.advance.consult`）、花芝轻会员结算（`alipay.pcredit.huabei.auth.settle.apply`）、
  网商银行订单（`mybank.payment.trade.order.create`）、还款账单（`alipay.trade.repaybill.query`）、
  广告数据查询（`alipay.data.dataservice.ad.data.query`）
- Synchronous response verification over the exact raw JSON response node
- Asynchronous notification verification and parsing
- **OpenAPI v3** (`v3::AlipayV3Client`): `ALIPAY-SHA256withRSA` Authorization header signing,
  AES-CBC 手机号解密（`mobile_phone_number_decryption`、`AlipayConfig::aes_key`）、
  `alipay-timestamp` / `alipay-nonce` / `alipay-signature` response verification,
  `/v3/alipay/trade/*`, settlement, transfer and bill endpoints
- **OpenAPI v3 营销**：商家券活动（`marketing_activity_order_voucher_create` / `code_deposit` / `modify` /
  `stop` / `append` / `use` / `refund` / `query` / `code_count`）、活动咨询与查询
  （`marketing_activity_consult` / `batch_query` / `query` / `query_user_batch_query_voucher` /
  `query_user_query_voucher` / `query_app_batch_query` / `query_shop_batch_query` / `query_goods_batch_query`）、
  推广计划（`marketing_activity_delivery_create` / `query` / `stop`）、
  multipart 上传（`marketing_material_image_upload`、`offline_material_image_upload`、
  `merchant_item_file_upload`）、现金红包与订单券咨询（`marketing_campaign_cash_create` / `trigger` /
  `status_modify` / `list_query` / `detail_query`、`marketing_campaign_order_voucher_consult`）、
  会员卡（`marketing_card_template_create` / `query` / `modify`、`marketing_card_form_template_set`、
  `marketing_card_query` / `update` / `delete` / `message_notify`）
- **OpenAPI v3 会员 / 资金 / 人脸 / 芝麻 GO / 广告 / 蚂蚁店铺 / 小程序 / 棋盘**：
  `system_oauth_token`、`user_certify_open_initialize` / `query`、`user_info_share`、
  `user_auth_relationship_query`、`user_del_oauth_detail_query`、`user_agreement_query` / `unsign`、
  `trade_relation_bind` / `unbind` / `batch_query`、`trade_royalty_rate_query`、
  `trade_order_onsettle_query`、`trade_order_info_sync`、`fund_auth_operation_detail_query` /
  `order_freeze` / `order_unfreeze` / `order_voucher_create`、`fund_account_query`、`fund_quota_query`、
  `fund_trans_multistep_transfer` / `query`、`fund_trans_refund`、`face_*`、`id_card_two_meta_check`、
  `bank_card_check`、`mobile_three_meta_simple_check` / `detail_check`、`ocr_server_detect`、
  `ocr_mobile_initialize`、`zmgo_*`、`ad_*`、`xlight_task_query`、`product_landinginfo_*`、
  `ant_merchant_shop_*`、`ant_merchant_order_query`、`ant_merchant_expand_*`、`open_mini_*`、
  `merchant_qipan_*`、`marketing_qipan_*`
- **OpenAPI v3 补充**：电子回单（`data_bill_ereceipt_apply` / `query`）、刷脸支付
  （`zoloz_authentication_smilepay_initialize` / `customer_ftoken_query`）、芝麻先享后付
  （`zhima_credit_pay_after_use_agreement_query` / `agreement_transfer` / `credit_biz_order` /
  `credit_biz_order_query` / `credit_biz_order_finish`）、ISV 应用授权与 AES（`open_auth_token_app` /
  `query`、`open_auth_app_aes_get` / `set`）、小程序二维码与基础信息 / 类目 / 收藏引导
  （`open_mini_qrcode_bind` / `query` / `unbind`、`open_mini_baseinfo_query` / `modify` / `name_check`、
  `open_mini_category_query`、`open_mini_tips_delivery_create` / `modify` / `query` / `batch_query`、
  `open_mini_tips_statistic_query`）、资金转账与记账本（`fund_trans_pay`、`fund_trans_toaccount_transfer`、
  `fund_trans_order_query`、`fund_trans_payee_bind_query`、`fund_accountbook_create` / `query` /
  `notify_subscribe` / `notify_unsubscribe` / `notify_query`）

## Example

```rust,no_run
use rspay_alipay::{AlipayClient, AlipayConfig};
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

# async fn demo() -> rspay_core::Result<()> {
let config = AlipayConfig::new(
  "2021000000000000",
  std::fs::read_to_string("app_private_key.pem").unwrap(),
  std::fs::read_to_string("alipay_public_key.pem").unwrap(),
)?;
let client = AlipayClient::new(config)?;

let resp = client
  .create_payment(
    &CreatePaymentRequest::new(
      "ORDER_0001",
      Amount::from_yuan_str("0.01")?,
      "Demo order",
      PaymentScene::Native,
    )
    .with_notify_url("https://example.com/alipay/notify"),
  )
  .await?;
println!("{resp:?}");
# Ok(())
# }
```
