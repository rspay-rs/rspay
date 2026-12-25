//! # rspay-alipay
//!
//! Alipay (支付宝) channel for rspay, covering openapi v2 and OpenAPI v3:
//!
//! - RSA2 / RSA request signing (public-key mode and public-key certificate mode)
//! - Asynchronous notification verification and typed parsing (`parse_notify` -> `AlipayNotify`)
//! - `alipay.trade.precreate`, `alipay.trade.create`, `alipay.trade.app.pay`,
//!   `alipay.trade.wap.pay`, `alipay.trade.page.pay`
//! - `alipay.trade.pay` (条码支付), `alipay.trade.order.pay`, `alipay.trade.orderinfo.sync`
//! - `alipay.trade.customs.declare` (报关)
//! - `alipay.trade.query`, `alipay.trade.close`, `alipay.trade.cancel`,
//!   `alipay.trade.refund`, `alipay.trade.page.refund`, `alipay.trade.fastpay.refund.query`
//! - `alipay.trade.order.settle`, `alipay.trade.order.settle.query` (分账)
//! - `alipay.fund.trans.uni.transfer`, `alipay.fund.trans.common.query`,
//!   `alipay.fund.trans.order.query`, `alipay.fund.trans.refund` (转账)
//! - `alipay.trade.product.create` / `modify` / `query`, `alipay.trade.price.create` /
//!   `query`, `alipay.trade.customer.create`, `alipay.trade.subscription.create` /
//!   `modify` / `query` (订阅)
//! - `alipay.commerce.ec.industryinvoice.invoiceapply.create` / `query` / `retry`,
//!   `alipay.commerce.ec.industryinvoice.company.query` (支付开票)
//! - `alipay.marketing.campaign.cash.create` / `trigger` / `status.modify` /
//!   `list.query` / `detail.query`, `alipay.marketing.card.template.*` /
//!   `alipay.marketing.card.update` / `query` / `delete`,
//!   `alipay.open.app.qrcode.create`, `alipay.marketing.campaign.order.voucher.consult` (营销)
//! - `alipay.system.oauth.token`, `alipay.user.info.share`, `alipay.user.info.auth`,
//!   `alipay.open.auth.userauth.relationship.query`, `alipay.user.deloauth.detail.query`,
//!   `alipay.user.certify.open.*`, `alipay.user.agreement.*`, `alipay.user.alipaypoint.*`,
//!   `alipay.user.charity.recordexist.query`, `alipay.user.family.*`, `koubei.member.data.isv.create` (会员 / 用户)
//! - `zhima.credit.score.get`, `zhima.credit.ep.scene.*`, `zhima.merchant.zmgo.*`,
//!   `zhima.credit.pe.zmgo.*`, `zhima.credit.payafteruse.*`, `zhima.customer.jobworth.*` (芝麻信用)
//! - `alipay.open.auth.token.app` / `query`, `alipay.open.auth.appauth.invite.create`,
//!   `alipay.open.app.alipaycert.download`, `alipay.trade.royalty.relation.*`,
//!   `alipay.trade.settle.confirm`, `alipay.trade.order.onsettle.query`,
//!   `alipay.trade.royalty.rate.query`, `alipay.security.risk.customerrisk.send`,
//!   `alipay.pay.app.marketing.consult`, `alipay.merchant.item.file.upload` (ISV 应用授权 / 分账关系 / 风控)
//! - `alipay.marketing.material.image.upload` (multipart 营销图片上传),
//!   `alipay.marketing.activity.voucher.*` / `alipay.marketing.activity.ordervoucher.*` (支付券 / 商家券活动),
//!   `alipay.marketing.activity.batchquery` / `consult` / `query` / `merchant.batchquery` /
//!   `app.batchquery` / `shop.batchquery` / `goods.batchquery` / `user.batchqueryvoucher` /
//!   `user.queryvoucher`, `alipay.marketing.activity.delivery.create` / `query` / `stop` /
//!   `changed` (活动查询与推广计划)
//! - `alipay.acquire.customs`, `alipay.overseas.acquire.customs.query` (旧版 MAPI 报关 / 报关查询)
//! - `datadigital.fincloud.generalsaas.face.*` (人脸核身初始化 / 查询 / H5 认证 / 纯服务端核身 / 活体检测),
//!   `datadigital.fincloud.generalsaas.ocr.*` (服务端 / App / 通用 OCR),
//!   `zoloz.authentication.smilepay.initialize`, `zoloz.authentication.customer.ftoken.query` (刷脸支付)
//! - `alipay.data.bill.balance.query` / `accountlog.query` / `ereceipt.apply` / `ereceipt.query` (余额 / 账务明细 / 电子回单),
//!   `alipay.data.dataservice.ad.conversion.upload` / `reportdata.query` / `promotepage.batchquery` /
//!   `promotepage.download`, `alipay.data.dataservice.xlight.task.query` (广告投放 / 推广页 / 任务广告),
//!   `alipay.open.fee.adjust.apply` (特殊费率申请, multipart)
//! - `alipay.security.risk.complaint.process.finish` / `file.upload` / `info.query` / `info.batchquery`
//!   (消费者投诉), `alipay.security.risk.marketing.awarding.query` / `marketing.purchase.query` /
//!   `industry.scalper.query` / `industry.farming.query` / `industry.nsf.query` / `content.sync.detect` (风险识别)
//! - `alipay.commerce.transport.nfccard.send`, `alipay.commerce.air.callcenter.trade.apply`,
//!   `alipay.commerce.operation.gamemarketing.benefit.apply` / `verify` (commerce),
//!   `ant.merchant.expand.shop.create` / `modify` / `consult` / `query` / `page.query` / `close`,
//!   `ant.merchant.expand.order.query`, `ant.merchant.expand.indirect.image.upload`,
//!   `ant.merchant.expand.mcc.query`, `ant.merchant.expand.shop.receiptaccount.save` (蚂蚁店铺),
//!   `koubei.trade.order.*` / `itemorder.*` / `ticket.ticketcode.*` (口碑),
//!   `alipay.merchant.qipan.*` / `alipay.marketing.qipan.*` (棋盘密云人群 / 标签 / 分析)
//! - `alipay.fund.account.query` (账户查询), `alipay.fund.trans.payee.bind.query`
//! - `alipay.fund.auth.order.freeze` / `voucher.create` / `unfreeze`,
//!   `alipay.fund.auth.operation.detail.query` / `cancel`, `alipay.fund.auth.order.app.freeze` (资金授权 / 预授权)
//! - `alipay.fund.batch.create` / `close` / `detail.query`, `alipay.fund.trans.app.pay` / `page.pay` (批量转账 / 现金红包)
//! - `alipay.open.app.api.query` / `field.apply` / `scene.query` / `field.query`,
//!   `alipay.open.appinfo.modify` / `query` (第三方应用开发)
//! - `alipay.marketing.card.formtemplate.set` / `message.notify`, `alipay.offline.material.image.upload`
//! - `alipay.trade.advance.consult`, `alipay.pcredit.huabei.auth.settle.apply`,
//!   `alipay.data.dataservice.ad.data.query`, `mybank.payment.trade.order.create`, `alipay.trade.repaybill.query`
//! - `alipay.data.dataservice.bill.downloadurl.query` (对账单下载)
//! - Synchronous response signature verification (raw JSON node extraction)
//! - Asynchronous notification verification and parsing
//! - Alipay-compatible `app_cert_sn` / `alipay_root_cert_sn` computation
//! - **OpenAPI v3** ([`v3::AlipayV3Client`]): `ALIPAY-SHA256withRSA` Authorization
//!   header signing, `alipay-timestamp` / `alipay-nonce` / `alipay-signature`
//!   response verification, `/v3/alipay/trade/*`, settlement, transfer and bill
//!   endpoints (App / H5 / Page payments reuse the v2 signed URL format)
//! - **OpenAPI v3 marketing**: `/v3/alipay/marketing/ordervoucher/activity*`
//!   (商家券活动创建 / 改码 / 发券数量 / 核销 / 退券 / 查询 / 统计 / 可用小程序、门店、商品),
//!   `/v3/alipay/marketing/activity/*` (咨询 / 批量查询 / 详情 / 用户券查询),
//!   `/v3/alipay/marketing/delivery*` (推广计划创建 / 查询 / 停止),
//!   `/v3/alipay/marketing/material/image`、`/v3/alipay/offline/material/image/upload`、
//!   `/v3/alipay/merchant/item/file/upload` (multipart 上传),
//!   `/v3/alipay/marketing/campaign/cash/*`、`order/voucher/consult` (现金红包 / 订单券咨询),
//!   `/v3/alipay/marketing/card/*` (会员卡模板 / 开卡表单 / 查询 / 更新 / 删卡 / 消息通知)
//! - **OpenAPI v3 member / fund / face / ZmGo / ad / ant / mini-app / qipan**:
//!   `/v3/alipay/system/oauth/token`, `/v3/alipay/user/*` (身份认证 / 会员授权信息 / 解除授权明细 /
//!   代扣协议查询与解约), `/v3/alipay/open/auth/userauth/relationship/query`,
//!   `/v3/alipay/trade/royalty/*` / `order/onsettle/query` / `orderinfo/sync`,
//!   `/v3/alipay/fund/auth/*`, `/v3/alipay/fund/account/query`, `/v3/alipay/fund/quota/query`,
//!   `/v3/alipay/fund/trans/multistep/*` / `refund`,
//!   `/v3/datadigital/fincloud/generalsaas/*` (人脸核身 / 活体检测 / 二要素 / 银行卡 / 手机号三要素 / OCR),
//!   `/v3/zhima/*` (芝麻 GO 预创单 / 累计 / 结算 / 协议 / 模板),
//!   `/v3/alipay/data/dataservice/ad/*` / `xlight/task/query` / `product/landinginfo/*`,
//!   `/v3/ant/merchant/*` (蚂蚁店铺创建 / 查询 / 修改 / 关店 / 分页 / 图片 / MCC / 收单账号),
//!   `/v3/alipay/open/mini/*` (小程序版本上传 / 审核 / 上下架 / 灰度 / 回滚 / 删除 / 体验版 / 模板查询,
//!   普通二维码绑定 / 解绑 / 查询, 基础信息查询 / 修改 / 名称检查, 类目查询, 收藏引导投放创建 / 修改 / 查询 / 批量 / 统计),
//!   `/v3/alipay/merchant/qipan/*` / `/v3/alipay/marketing/qipan/*` (棋盘密云人群 / 标签 / 扩展 / 灰黑产),
//!   `/v3/alipay/data/bill/ereceipt/*` (电子回单), `/v3/zoloz/authentication/*` (刷脸支付),
//!   `/v3/zhima/credit/payafteruse/*` (芝麻先享后付协议 / 信用订单),
//!   `/v3/alipay/open/auth/token/app*` / `app/aes/*` (ISV 应用授权 / AES),
//!   `/v3/alipay/fund/trans/pay` / `toaccount/transfer` / `order/query` / `payee/bind/query`,
//!   `/v3/alipay/fund/accountbook/*` (记账本创建 / 查询 / 通知订阅 / 退订 / 查询)
//!
//! ## Example
//!
//! ```no_run
//! use rspay_alipay::{AlipayClient, AlipayConfig};
//! use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
//!
//! # async fn demo() -> rspay_core::Result<()> {
//! let config = AlipayConfig::new(
//!   "2021000000000000",
//!   std::fs::read_to_string("app_private_key.pem").unwrap(),
//!   std::fs::read_to_string("alipay_public_key.pem").unwrap(),
//! )?;
//! let client = AlipayClient::new(config)?;
//!
//! let resp = client
//!   .create_payment(
//!     &CreatePaymentRequest::new(
//!       "ORDER_0001",
//!       Amount::from_yuan_str("0.01")?,
//!       "Demo order",
//!       PaymentScene::Native,
//!     )
//!     .with_notify_url("https://example.com/alipay/notify"),
//!   )
//!   .await?;
//! println!("{resp:?}");
//! # Ok(())
//! # }
//! ```

#![doc(html_root_url = "https://docs.rs/rspay-alipay/0.2.0")]

mod client;
/// Client configuration and certificate mode helpers.
pub mod config;
/// Wire models for the supported Alipay endpoints.
pub mod models;
/// Canonical signing and URL encoding helpers.
pub mod sign;
/// Alipay OpenAPI v3 client, models and signing.
pub mod v3;

pub use client::AlipayClient;
pub use config::{AlipayConfig, PROD_GATEWAY, PROD_V3_BASE_URL, SANDBOX_GATEWAY, SANDBOX_V3_BASE_URL};
pub use models::*;
pub use sign::{SignType, canonicalize, encode_url_params, sign_params, verify_params};
pub use v3::AlipayV3Client;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
