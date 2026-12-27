# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- **Stripe (`rspay-stripe`)**
  - Billing module (`billing`): Subscriptions (`create_subscription` /
    `retrieve_subscription` / `update_subscription` / `cancel_subscription` /
    `cancel_subscription_at_period_end` / `pause_subscription` / `resume_subscription` /
    `delete_subscription_discount` / `list_subscriptions` / `search_subscriptions` /
    `list_subscription_items`) and Invoices (`create_invoice` / `retrieve_invoice` /
    `update_invoice` / `delete_invoice` / `finalize_invoice` / `pay_invoice` /
    `void_invoice` / `send_invoice` / `mark_invoice_uncollectible` / `list_invoices` /
    `search_invoices` / `list_invoice_lines`), with typed `Subscription`,
    `SubscriptionItem`, `SubscriptionItemList`, `SubscriptionCancellationDetails`,
    `Invoice`, `InvoiceLineItem`, `InvoiceLineList`, `InvoiceLinePeriod` models and
    `invoice_amount` helper
  - Billing webhook events mapped in `verify_notify` (`invoice.paid` /
    `invoice.payment_succeeded` -> Paid, `invoice.payment_failed` / `invoice.voided` /
    `invoice.marked_uncollectible` / `customer.subscription.deleted` -> Closed, invoice
    lifecycle and subscription events -> Pending) with invoice amount extraction
  - 8 mock-server billing integration tests (`tests/stripe_billing.rs`)
  - Connect module (`connect`): connected accounts (`create_account` / `retrieve_account` /
    `update_account` / `delete_account` / `list_accounts` / `reject_account`), onboarding
    links (`create_account_link`, `create_login_link`), transfers (`create_transfer` /
    `retrieve_transfer` / `update_transfer` / `list_transfers`), transfer reversals
    (`create_transfer_reversal` / `retrieve_transfer_reversal` / `update_transfer_reversal` /
    `list_transfer_reversals`) and application fees (`retrieve_application_fee` /
    `list_application_fees` / `create_application_fee_refund` /
    `retrieve_application_fee_refund` / `update_application_fee_refund` /
    `list_application_fee_refunds` / `refund_application_fee`) with typed `Account`,
    `AccountLink`, `LoginLink`, `Transfer`, `TransferReversal`, `ApplicationFee` and
    `FeeRefund` models; 4 mock-server integration tests (`tests/stripe_connect.rs`)
  - Payment Links (`payment_links`): `create_payment_link` / `retrieve_payment_link` /
    `update_payment_link` / `list_payment_links` / `list_payment_link_line_items` with
    `PaymentLink` and `PaymentLinkLineItem` models
  - Payment Methods (`payment_methods`): `create_payment_method` / `retrieve_payment_method` /
    `update_payment_method` / `list_payment_methods` / `attach_payment_method` /
    `detach_payment_method` with `PaymentMethod`, `PaymentMethodBillingDetails` and
    `PaymentMethodCard` models
  - Billing Portal (`billing_portal`): `create_billing_portal_session`,
    `create_billing_portal_configuration` / `retrieve_billing_portal_configuration` /
    `update_billing_portal_configuration` / `list_billing_portal_configurations` with
    `BillingPortalSession` and `BillingPortalConfiguration` models
  - 4 mock-server integration tests (`tests/stripe_links_portal.rs`)
  - Charges (`charges`): `create_charge` / `retrieve_charge` / `update_charge` / `capture_charge` /
    `list_charges` / `search_charges` / `create_charge_refund` / `list_charge_refunds` /
    `retrieve_charge_refund` / `update_charge_refund` with the `Charge` model
  - Disputes (`disputes`): `retrieve_dispute` / `list_disputes` / `update_dispute` /
    `close_dispute` / `retrieve_charge_dispute` / `update_charge_dispute` / `close_charge_dispute`
    with `Dispute`, `DisputeEvidence` and `DisputeEvidenceDetails` models
  - Files (`files`): `create_file` (multipart upload to the files host), `retrieve_file`,
    `list_files`; the client now supports raw bodies with explicit content types
  - 5 mock-server integration tests (`tests/stripe_charges_disputes_files.rs`)
  - Tax (`tax`): `create_tax_calculation` / `retrieve_tax_calculation` /
    `list_tax_calculation_line_items`, `create_tax_transaction_from_calculation` /
    `create_tax_transaction_reversal` / `retrieve_tax_transaction` /
    `list_tax_transaction_line_items`, `create_tax_rate` / `retrieve_tax_rate` /
    `update_tax_rate` / `list_tax_rates`, `retrieve_tax_settings` / `update_tax_settings`,
    `create_tax_registration` / `retrieve_tax_registration` / `update_tax_registration` /
    `list_tax_registrations` with `TaxCalculation`, `TaxCalculationLineItem`,
    `TaxTransaction`, `TaxTransactionLineItem`, `TaxRate`, `TaxSettings` and
    `TaxRegistration` models; 4 mock-server integration tests (`tests/stripe_tax.rs`)
  - Credit Notes (`credit_notes`): `create_credit_note` / `retrieve_credit_note` /
    `update_credit_note` / `void_credit_note` / `list_credit_notes` / `list_credit_note_lines` /
    `preview_credit_note` / `preview_credit_note_lines` with `CreditNote` and
    `CreditNoteLineItem` models
  - Quotes (`quotes`): `create_quote` / `retrieve_quote` / `update_quote` / `list_quotes` /
    `finalize_quote` / `accept_quote` / `cancel_quote` / `quote_pdf` (PDF bytes) /
    `list_quote_line_items` / `list_quote_computed_upfront_line_items` with `Quote` and
    `QuoteLineItem` models
  - 4 mock-server integration tests (`tests/stripe_credit_notes_quotes.rs`)
  - Radar (`radar`): `retrieve_early_fraud_warning` / `list_early_fraud_warnings`,
    `create_value_list` / `retrieve_value_list` / `update_value_list` / `delete_value_list` /
    `list_value_lists`, `create_value_list_item` / `retrieve_value_list_item` /
    `delete_value_list_item` / `list_value_list_items` with `EarlyFraudWarning`, `ValueList`
    and `ValueListItem` models
  - Mandates (`mandates`): `retrieve_mandate` with the `Mandate` model
  - Payment Method Configurations (`payment_method_configurations`):
    `create_payment_method_configuration` / `retrieve_payment_method_configuration` /
    `update_payment_method_configuration` / `list_payment_method_configurations` with
    `PaymentMethodConfiguration` (payment method entries preserved in `methods`)
  - 4 mock-server integration tests (`tests/stripe_radar_mandates_pmc.rs`)
  - Terminal (`terminal`): locations (`create_terminal_location` / `retrieve_terminal_location` /
    `update_terminal_location` / `delete_terminal_location` / `list_terminal_locations`),
    configurations (`create_terminal_configuration` / `retrieve_terminal_configuration` /
    `update_terminal_configuration` / `delete_terminal_configuration` /
    `list_terminal_configurations`), `create_terminal_connection_token`,
    `create_terminal_onboarding_link`, readers (`create_terminal_reader` /
    `retrieve_terminal_reader` / `update_terminal_reader` / `delete_terminal_reader` /
    `list_terminal_readers`) and reader actions (`cancel_terminal_reader_action` /
    `collect_terminal_reader_inputs` / `collect_terminal_reader_payment_method` /
    `confirm_terminal_reader_payment_intent` / `process_terminal_reader_payment_intent` /
    `process_terminal_reader_setup_intent` / `refund_terminal_reader_payment` /
    `set_terminal_reader_display`) with `TerminalLocation`, `TerminalReader`,
    `TerminalConfiguration`, `ConnectionToken` and `OnboardingLink` models; 5 mock-server
    integration tests (`tests/stripe_terminal.rs`)
  - Billing meters and alerts (`meters`): `create_billing_meter` / `retrieve_billing_meter` /
    `update_billing_meter` / `list_billing_meters` / `deactivate_billing_meter` /
    `reactivate_billing_meter` / `list_billing_meter_event_summaries`,
    `create_billing_meter_event`, `create_billing_meter_event_adjustment` and
    `create_billing_alert` / `retrieve_billing_alert` / `list_billing_alerts` /
    `activate_billing_alert` / `deactivate_billing_alert` / `archive_billing_alert` with
    `Meter`, `MeterEventSummary`, `MeterEvent`, `MeterEventAdjustment` and `BillingAlert`
    models
  - Credit grants (`credit_grants`): `create_credit_grant` / `retrieve_credit_grant` /
    `update_credit_grant` / `list_credit_grants` / `expire_credit_grant` / `void_credit_grant`,
    `retrieve_credit_balance_summary`, `list_credit_balance_transactions` /
    `retrieve_credit_balance_transaction` with `CreditGrant`, `CreditBalanceSummary` and
    `CreditBalanceTransaction` models
  - 5 mock-server integration tests (`tests/stripe_meters_credit_grants.rs`)
  - Issuing (`issuing`): authorizations (`list_issuing_authorizations` /
    `retrieve_issuing_authorization` / `update_issuing_authorization` /
    `approve_issuing_authorization` / `decline_issuing_authorization`), cardholders
    (`create_issuing_cardholder` / `retrieve_issuing_cardholder` / `update_issuing_cardholder` /
    `list_issuing_cardholders`), cards (`create_issuing_card` / `retrieve_issuing_card` /
    `update_issuing_card` / `list_issuing_cards`), disputes (`create_issuing_dispute` /
    `retrieve_issuing_dispute` / `update_issuing_dispute` / `list_issuing_disputes` /
    `submit_issuing_dispute`), transactions (`retrieve_issuing_transaction` /
    `update_issuing_transaction` / `list_issuing_transactions`) and network tokens
    (`retrieve_issuing_token` / `update_issuing_token` / `list_issuing_tokens`) with
    `IssuingAuthorization`, `IssuingCardholder`, `IssuingCard`, `IssuingDispute`,
    `IssuingTransaction` and `IssuingToken` models
  - Treasury (`treasury`): financial accounts (`create_treasury_financial_account` /
    `retrieve_treasury_financial_account` / `update_treasury_financial_account` /
    `list_treasury_financial_accounts` / `close_treasury_financial_account` /
    `retrieve_treasury_financial_account_features` /
    `update_treasury_financial_account_features`), transactions and entries
    (`retrieve_treasury_transaction` / `list_treasury_transactions` /
    `retrieve_treasury_transaction_entry` / `list_treasury_transaction_entries`), outbound
    payments (`create_treasury_outbound_payment` / `retrieve_treasury_outbound_payment` /
    `cancel_treasury_outbound_payment` / `list_treasury_outbound_payments`), outbound
    transfers (`create_treasury_outbound_transfer` / `retrieve_treasury_outbound_transfer` /
    `cancel_treasury_outbound_transfer` / `list_treasury_outbound_transfers`), inbound
    transfers (`create_treasury_inbound_transfer` / `retrieve_treasury_inbound_transfer` /
    `cancel_treasury_inbound_transfer` / `list_treasury_inbound_transfers`), received
    credits / debits (`retrieve_treasury_received_credit` /
    `list_treasury_received_credits` / `retrieve_treasury_received_debit` /
    `list_treasury_received_debits`) and credit / debit reversals
    (`create_treasury_credit_reversal` / `retrieve_treasury_credit_reversal` /
    `list_treasury_credit_reversals` / `create_treasury_debit_reversal` /
    `retrieve_treasury_debit_reversal` / `list_treasury_debit_reversals`) with
    `TreasuryFinancialAccount`, `TreasuryTransaction`, `TreasuryTransactionEntry`,
    `TreasuryOutboundPayment`, `TreasuryOutboundTransfer`, `TreasuryInboundTransfer`,
    `TreasuryReceivedCredit`, `TreasuryReceivedDebit`, `TreasuryCreditReversal` and
    `TreasuryDebitReversal` models
  - 5 mock-server integration tests (`tests/stripe_issuing_treasury.rs`)

## [0.2.0] - 2026-12-26

### Added

- **Stripe (`rspay-stripe`)** — new Stripe REST API channel crate
  - Form-encoded API with HTTP Basic secret-key authentication and the `Stripe-Version` header;
    bracketed form encoding (`metadata[order_id]`, `line_items[0][price_data][unit_amount]`)
    with `extra` merging and `Idempotency-Key` support
  - PaymentIntents (create / retrieve / confirm / capture / cancel / search / list),
    Checkout Sessions (create / retrieve / expire / list / line items), Refunds (create /
    retrieve / list / cancel), SetupIntents, Customers, Events and Webhook Endpoints
  - Payouts, Balance, Balance Transactions, Products and Prices
  - Reporting report runs and authenticated file downloads (`files.stripe.com`)
  - Webhook signature verification (`Stripe-Signature`, HMAC-SHA256 over `{timestamp}.{raw_body}`,
    5-minute tolerance, multiple `v1` signatures for secret rotation) and typed
    `StripeClient::parse_webhook` / `parse_webhook_with_tolerance`
  - `PaymentChannel` implementation (Checkout Sessions for Native / Page / H5, PaymentIntents
    with `client_secret` SDK params for App / Jsapi, query by PaymentIntent id or metadata search,
    close via cancel, refund / refund query, webhook `verify_notify` with `OK` / `FAIL` acks)
  - `BillChannel` implementation (report runs for `balance_change_from_activity.itemized.7` /
    `payouts.itemized.5` / custom report types, polling and authenticated download)
  - Optional retries on 429 / 5xx / transport errors with exponential backoff
  - Mock-server integration tests, webhook reference vector tests, umbrella-crate and
    `rspay-notify` dispatch coverage, `stripe` feature flag and CI feature-matrix entry
- **CI**
  - New `msrv` job checking the whole workspace on Rust 1.88.0 (`cargo check --workspace
    --all-targets`), matching `rust-version` in the workspace manifest
  - `stripe` added to the umbrella feature-matrix check
- **Umbrella crate (`rspay`)**
  - Integration test constructing every channel client through the `rspay` re-exports and checking
    `PaymentChannel` / `SettlementChannel` / `BillChannel` coverage and `NotifyRouter` registration
- **WeChat Pay v3 (`rspay-wechat`)**
  - Typed direct-merchant transactions and refunds: `native_prepay`, `jsapi_prepay`,
    `app_prepay`, `h5_prepay` (raw JSON bodies with `appid`/`mchid` defaults),
    `query_order_by_transaction_id` / `query_order_by_out_trade_no` -> `QueryOrderResponse`,
    `close_order`, `refund_order` / `refund_query` -> `RefundOrderResponse` with typed
    `RefundAmount` (`RefundFrom` funding breakdown) and `RefundPromotionDetail` /
    `RefundGoodsDetail`
  - Pay-score signing aliases `pay_sign_of_app_score` / `pay_sign_of_jsapi_score` /
    `pay_sign_of_applet_score` and `score_pay_params_for(mch_id, package)`
  - Standalone `encrypt_text` / `decrypt_text` RSA-OAEP helpers (gopay `V3EncryptText` /
    `V3DecryptText` parity)
- **PayPal (`rspay-paypal`)**
  - `PaypalClient::verify_webhook_notify` verifies a webhook and returns the decoded typed
    `WebhookEvent` (reused by `PaymentChannel::verify_notify_async`)
- **Apple App Store Server API (`rspay-apple`)**
  - `NotificationV2Request`, `NotificationV2Payload::decode_transaction_info` /
    `decode_renewal_info` / `is_purchase_or_renewal` / `is_refund_or_revoke`, and
    `notification_types` / `notification_subtypes` constants (gopay `DecodeTransactionInfo` /
    `DecodeRenewalInfo` parity)
  - Test vector decoded from a real Apple-signed notification V2 payload
- **Allinpay (`rspay-allinpay`) & Saobei (`rspay-saobei`)**
  - Typed notification parsing: `AllinpayNotify` / `SaobeiNotify` models and
    `parse_notify_data` on `AllinpayClient` / `SaobeiClient` (verifies the signature and keeps
    all url-decoded / JSON fields in `fields`)
- **Notification dispatch (`rspay-notify`)**
  - End-to-end tests for Allinpay, Saobei, JD Pay and Meituan notifications (dispatch/ack,
    tamper rejection, `handle_any` routing and typed handlers via `parse_notify_data`) plus
    PayPal webhook dispatch through `verify_notify_async` (success `OK` ack, failure `FAIL`
    400 ack, `dispatch` signature error)
  - `handle_any` now applies the configured idempotency store and retry policy and returns the
    verifying channel's failure ack when its handler fails instead of falling through to other
    channels; desirable catch-all endpoints `notify_any_router` / `notify_any_handler`
  - Handler retry support: `RetryPolicy` (max attempts, exponential backoff + jitter, custom
    retry predicate), `NotifyRouter::with_retry` / `set_retry` / `clear_retry` / `has_retry`;
    transient handler failures are retried, verification errors and `InvalidParam` / `Config`
    errors are not
  - Idempotency support: `IdempotencyStore` trait, built-in `MemoryIdempotencyStore`
    (TTL + size bound), `idempotency_key`, `NotifyRouter::with_idempotency` /
    `set_idempotency` / `idempotency_ttl` / `clear_idempotency` / `has_idempotency`;
    duplicates skip the handler and still return the channel success ack, handler failures
    release the claim for provider retries
  - `NotifyRouter::register_typed` / `with_typed_channel` register a handler that receives
    both the verified `NotifyEvent` and the original `NotifyRequest`, enabling
    channel-specific typed payloads (`WechatClient::parse_notify` + `decrypt_notify_*`,
    `DouyinClient::parse_notify`, `AlipayClient::parse_notify`,
    `CmbpayClient::parse_notify_data`); typed handlers take precedence over plain handlers
  - `notify_server` example uses typed handlers for WeChat v3, Douyin, Alipay and CMB
  - End-to-end tests cover typed handlers across channels and through the desirable router
- **Alipay (`rspay-alipay`)**
  - Typed notification parsing: `AlipayNotify`, `NotifyFundBill`, `NotifyVoucherDetail`,
    `NotifyContributeDetail`; `AlipayClient::parse_notify` and `AlipayV3Client::parse_notify`
    verify the signature, expand `fund_bill_list` / `voucher_detail_list` JSON strings and
    keep every url-decoded parameter in `raw` (gopay `ParseNotifyResult` parity)
- **WeChat Pay v3 (`rspay-wechat`)**
  - Typed notification decryption: `WechatNotify` envelope, `WechatNotify::decrypt_to<T>` and
    `decrypt_notify_resource_to<T>`, plus payload models `DecryptPayResult`,
    `DecryptPartnerPayResult`, `DecryptRefundResult`, `DecryptPartnerRefundResult`,
    `DecryptCombineResult`, `DecryptScoreResult`, `DecryptScorePermissionResult`,
    `DecryptProfitShareResult`, `DecryptBusifavorResult`, `DecryptParkingInResult`,
    `DecryptParkingPayResult`, `DecryptCouponResult`, `DecryptInvoiceTitleResult`,
    `DecryptInvoiceResult`, `DecryptViolationResult`, `DecryptTransferBatchResult`,
    `DecryptTransferBillsResult`, `DecryptComplaintResult` and nested models
    (`NotifyPayer`, `NotifySceneInfo`, `NotifyPromotionDetail`, `NotifyGoodsDetail`,
    `NotifyRefundAmount`, `NotifyProfitReceiver`, `NotifyBusifavorAttachInfo`,
    `NotifySingleitemDiscountOff`, `NotifyDiscountTo`, `NotifyNormalCouponInformation`,
    `NotifyCouponGoodsDetail`, `NotifyConsumeInformation`, `NotifyFapiaoInformation`)
  - `WechatClient::parse_notify` plus `decrypt_notify_pay`, `decrypt_notify_partner_pay`,
    `decrypt_notify_refund`, `decrypt_notify_partner_refund`, `decrypt_notify_combine`,
    `decrypt_notify_score`, `decrypt_notify_score_permission`, `decrypt_notify_profit_share`,
    `decrypt_notify_busifavor`, `decrypt_notify_parking_in`, `decrypt_notify_parking_pay`,
    `decrypt_notify_coupon_use`, `decrypt_notify_invoice_title`, `decrypt_notify_invoice`,
    `decrypt_notify_violation`, `decrypt_notify_transfer_batch`,
    `decrypt_notify_transfer_bills`, `decrypt_notify_complaint` (gopay `V3ParseNotify` /
    `Decrypt*CipherText` parity)
- **Douyin (`rspay-douyin`)**
  - Typed notification decryption: `DouyinNotify`, `DecryptPayResult`, `DecryptRefundResult`,
    `DecryptProfitResult`, `DecryptProfitDynamic`, `DecryptTransferResult` and supporting
    models (`SceneInfo`, `StoreInfo`, `PromotionDetail`, `GoodsDetail`, `RefundNotifyAmount`,
    `RefundPromotionDetail`, `RefundGoodsDetail`)
  - `DouyinClient::parse_notify` plus `decrypt_notify_pay`, `decrypt_notify_refund`,
    `decrypt_notify_profit_result`, `decrypt_notify_profit_dynamic`, `decrypt_notify_transfer`
    and the generic `decrypt_notify_resource_to<T>` helper
  - Standalone `encrypt_text` / `decrypt_text` RSA PKCS#1 v1.5 helpers (gopay
    `EncryptText` / `DecryptText` parity)
- **CMB (`rspay-cmbpay`)**
  - `PubResp::is_comm_fail` / `PubResp::is_system_error` and free function
    `is_system_error(&Error)` to detect `SYSTERM_ERROR` (result unknown, query the order)
  - `CmbpayClient::parse_notify_data` returning typed `NotifyData` with `raw` fields
    populated (gopay `ParseNotify` parity)

- **PayPal (`rspay-paypal`)**
  - Catalog Products v1: `create_product`, `list_products`, `product_detail`, `update_product`
  - Billing plans: `create_billing_plan`, `list_billing_plans`, `billing_plan_detail`,
    `update_billing_plan`, `activate_billing_plan`, `deactivate_billing_plan`,
    `update_billing_plan_pricing`
  - Subscriptions: `create_subscription`, `subscription_detail`, `update_subscription`,
    `revise_subscription`, `suspend_subscription`, `cancel_subscription`,
    `activate_subscription`, `capture_subscription`, `subscription_transactions`
  - Payment Tokens v3 (vault): `create_setup_token`, `setup_token_detail`,
    `create_payment_token`, `list_payment_tokens`, `payment_token_detail`,
    `delete_payment_token`
  - Orders v2 tracking: `add_tracking_number`, `update_tracker`
  - Invoicing v2: `generate_invoice_number`, `list_invoices`, `create_invoice`,
    `invoice_detail`, `update_invoice`, `delete_invoice`, `cancel_invoice`,
    `generate_invoice_qr_code`, `send_invoice`, `remind_invoice`, `search_invoices`,
    `record_invoice_payment`, `delete_invoice_payment`, `record_invoice_refund`,
    `delete_invoice_refund`, `list_invoice_templates`, `create_invoice_template`,
    `invoice_template_detail`, `update_invoice_template`, `delete_invoice_template`
  - Wire models for all of the above, re-exported from the crate root
- **WeChat Pay v2 (`rspay-wechat::v2`)**
  - Customs declaration: `customs_declare_order`, `customs_declare_query`,
    `customs_redeclare_order`
  - Papay (代扣): `entrust_public_url`, `entrust_app_pre`, `entrust_h5`,
    `entrust_paying`, `entrust_apply_pay`, `entrust_delete`, `entrust_query`
  - Open Platform OAuth2: `WechatOauth2Client` (`access_token`, `refresh_token`,
    `check_access_token`, `user_info`)
  - Wire models and request/response types for customs, papay and OAuth2
- **WeChat Pay v3 (`rspay-wechat`)**
  - Combine transactions: `combine_native`, `combine_jsapi`, `combine_app`,
    `combine_h5`, `combine_query`, `combine_close`
  - Partner (service-provider) transactions: `partner_native`, `partner_jsapi`,
    `partner_app`, `partner_h5`, `partner_query_by_transaction_id`,
    `partner_query_by_out_trade_no`, `partner_close`
  - Papay scheduled deduction: `papay_pre_sign_mini_program`,
    `papay_pre_sign_jsapi`, `papay_pre_sign_app`, `papay_pre_sign_h5`,
    `papay_contract_query`, `papay_contract_terminate`, `papay_schedule`,
    `papay_schedule_query`, `papay_apply`
  - Models for combine, partner and papay APIs, re-exported from the crate root
- **Alipay (`rspay-alipay`)**
  - Barcode payment: `trade_pay`, `trade_order_pay`, `trade_order_info_sync`
  - Customs declaration: `trade_customs_declare`
  - Fund APIs: `fund_account_query`, `fund_trans_order_query`, `fund_trans_refund`,
    `fund_trans_payee_bind_query`
  - Fund authorization (预授权): `fund_auth_order_freeze`,
    `fund_auth_order_voucher_create`, `fund_auth_order_unfreeze`,
    `fund_auth_operation_detail_query`, `fund_auth_operation_cancel`
  - Voucher activities (支付券 / 商家券): `marketing_material_image_upload`
    (multipart), `marketing_activity_voucher_create` / `publish` / `query` /
    `modify` / `append` / `stop`, `marketing_activity_order_voucher_create` /
    `code_deposit` / `modify` / `stop` / `append` / `use` / `refund` / `query` /
    `code_count`
  - Activity queries and delivery: `marketing_activity_batch_query`,
    `marketing_activity_consult`, `marketing_activity_query`,
    `marketing_activity_query_merchant_batch_query`,
    `marketing_activity_query_app_batch_query`,
    `marketing_activity_query_shop_batch_query`,
    `marketing_activity_query_goods_batch_query`,
    `marketing_activity_query_user_batch_query_voucher`,
    `marketing_activity_query_user_query_voucher`,
    `marketing_activity_delivery_create` / `query` / `stop` / `changed`
  - Legacy MAPI customs: `acquire_customs`, `acquire_customs_query` (RSA/SHA-1
    form signing, configurable `mapi_gateway`)
  - Subscriptions / Nexus Pay: `trade_product_create` / `modify` / `query`,
    `trade_price_create` / `query`, `trade_customer_create`,
    `trade_subscription_create` / `modify` / `query`
  - Industry invoice (支付开票): `industry_invoice_apply_create` / `query` /
    `apply_retry`, `industry_invoice_company_query`
  - Marketing: `open_app_qrcode_create`, `marketing_campaign_cash_create` /
    `trigger` / `status_modify` / `list_query` / `detail_query`,
    `marketing_campaign_order_voucher_consult`,
    `marketing_card_template_create` / `modify` / `query`,
    `marketing_card_update` / `query` / `delete`
  - OpenAPI v3 marketing: `marketing_activity_order_voucher_create` /
    `code_deposit` / `modify` / `stop` / `append` / `use` / `refund` / `query` /
    `code_count`, `marketing_activity_consult` / `batch_query` / `query` /
    `query_user_batch_query_voucher` / `query_user_query_voucher` /
    `query_app_batch_query` / `query_shop_batch_query` /
    `query_goods_batch_query`, `marketing_activity_delivery_create` / `query` /
    `stop`, `marketing_material_image_upload` (v3 multipart),
    `offline_material_image_upload`, `merchant_item_file_upload`,
    `marketing_campaign_cash_create` / `trigger` / `status_modify` /
    `list_query` / `detail_query`,
    `marketing_campaign_order_voucher_consult`,
    `marketing_card_template_create` / `query` / `modify`,
    `marketing_card_form_template_set`, `marketing_card_query` / `update` /
    `delete` / `message_notify`
  - OpenAPI v3 member / fund / face / ZmGo / ad / ant / mini-app / qipan:
    `system_oauth_token`, `user_certify_open_initialize` / `query`,
    `user_info_share`, `user_auth_relationship_query`,
    `user_del_oauth_detail_query`, `user_agreement_query` / `unsign`,
    `trade_relation_bind` / `unbind` / `batch_query`,
    `trade_royalty_rate_query`, `trade_order_onsettle_query`,
    `trade_order_info_sync`, `fund_auth_operation_detail_query` /
    `fund_auth_order_freeze` / `fund_auth_order_unfreeze` /
    `fund_auth_order_voucher_create`, `fund_account_query`, `fund_quota_query`,
    `fund_trans_multistep_transfer` / `query`, `fund_trans_refund`,
    `face_verification_initialize` / `query`, `face_certify_initialize` /
    `verify` / `query`, `face_source_certify`, `face_check_initialize` /
    `query`, `id_card_two_meta_check`, `bank_card_check`,
    `mobile_three_meta_simple_check` / `detail_check`, `ocr_server_detect`,
    `ocr_mobile_initialize`, `zmgo_preorder_create` / `cumulate_sync` /
    `cumulate_query` / `settle_apply` / `settle_refund` / `agreement_query` /
    `agreement_unsign` / `template_create` / `template_query`,
    `ad_conversion_upload` / `reportdata_query` / `promotepage_batchquery` /
    `promotepage_download` / `consumehistory_query` / `agentreportdata_query`,
    `xlight_task_query`, `product_landinginfo_create_or_modify` / `query`,
    `ant_merchant_shop_create` / `query` / `modify` / `close`,
    `ant_merchant_order_query`, `ant_merchant_shop_page_query`,
    `ant_merchant_expand_indirect_image_upload`,
    `ant_merchant_expand_mcc_query`,
    `ant_merchant_expand_shop_receipt_account_save`,
    `open_mini_version_audited_cancel` / `gray_online` / `gray_cancel` /
    `online` / `offline` / `rollback` / `delete` / `audit_apply` / `upload` /
    `build_query` / `detail_query` / `list_query`,
    `open_mini_template_usage_query`, `open_mini_experience_create` / `query` /
    `cancel`, `merchant_qipan_crowd_create` / `crowd_user_add` /
    `crowd_user_delete` / `crowd_spread` / `grey_black_crowd_create` /
    `grey_black_crowd_user_add` / `grey_black_crowd_user_delete`,
    `marketing_qipan_tag_base_batch_query` / `tag_query` /
    `crowd_batch_query` / `crowd_query` / `crowd_modify`
  - Member / user: `system_oauth_token`, `user_auth_relationship_query`,
    `user_del_oauth_detail_query`, `user_info_share`, `user_info_auth`,
    `user_certify_open_init` / `certify` / `query`, `user_agreement_page_sign` /
    `page_sign_qrcode` / `page_unsign` / `query` / `executionplan_modify` /
    `transfer`, `user_twostage_common_use`, `user_auth_zhimaorg_identity_apply`,
    `user_charity_recordexist_query`, `user_alipaypoint_send` /
    `budgetlib_query`, `member_data_isv_create`, `user_family_archive_query` /
    `initialize`, `user_family_share_zmgo_initialize`,
    `user_certdoc_certverify_preconsult` / `consult`,
    `user_dtbank_qrcodedata_query`
  - Zhima credit: `zhima_credit_score_get`, `zhima_credit_ep_scene_*`,
    `zhima_credit_pe_zmgo_*`, `zhima_merchant_zmgo_*`,
    `zhima_credit_pay_after_use_*`, `zhima_customer_jobworth_*`
  - ISV / royalty / risk: `open_auth_token_app` / `query` / `invite_create`,
    `public_cert_download`, `trade_relation_bind` / `unbind` / `batch_query`,
    `trade_settle_confirm`, `trade_order_onsettle_query`,
    `trade_royalty_rate_query`, `security_customer_risk_send`,
    `pay_app_marketing_consult`, `merchant_item_file_upload`
  - Face / OCR / smilepay: `face_verification_initialize` / `query`,
    `face_certify_initialize` / `verify` / `query`, `face_source_certify`,
    `face_check_initialize` / `query`, `ocr_server_detect`,
    `ocr_mobile_initialize`, `ocr_common_detect`,
    `zoloz_authentication_smilepay_initialize`,
    `zoloz_authentication_customer_ftoken_query`
  - Data & ad: `data_bill_balance_query`, `data_bill_account_log_query`,
    `data_bill_ereceipt_apply` / `query`, `data_service_ad_conversion_upload`,
    `data_service_ad_reportdata_query`,
    `data_service_ad_promotepage_batchquery` / `download`,
    `data_service_xlight_task_query`, `open_fee_adjust_apply` (multipart)
  - Risk: `security_risk_complaint_process_finish` / `file_upload` / `info_query`
    / `info_batchquery`, `security_risk_marketing_awarding_query` /
    `marketing_purchase_query`, `security_risk_industry_scalper_query` /
    `farming_query` / `nsf_query`, `security_risk_content_sync_detect`
  - Commerce / ant merchant / koubei / qipan: `commerce_transport_nfccard_send`,
    `commerce_air_callcenter_trade_apply`, `commerce_benefit_apply` / `verify`,
    `ant_merchant_shop_modify` / `create` / `consult` / `query` / `page_query` /
    `close`, `ant_merchant_order_query`,
    `ant_merchant_expand_indirect_image_upload`, `ant_merchant_expand_mcc_query`,
    `ant_merchant_expand_shop_receipt_account_save`,
    `koubei_trade_order_aggregate_consult` / `precreate` / `consult`,
    `koubei_trade_itemorder_buy` / `refund` / `query`,
    `koubei_trade_ticket_ticketcode_send` / `delay` / `query` / `cancel`,
    `merchant_qipan_crowd_create` / `crowd_user_add` / `crowd_user_delete`,
    `marketing_qipan_tag_base_batch_query` / `tag_query` /
    `crowd_operation_create` / `crowd_tag_query` / `crowd_with_tag_create` /
    `crowd_with_tag_query` / `crowd_batch_query` / `crowd_query` /
    `crowd_modify` / `board_query` / `insight_query` / `behavior_query` /
    `trend_query` / `insight_city_query`
  - Third-party app dev / card extras / fund batch / trade extras:
    `open_app_api_query` / `open_app_api_field_apply` / `open_app_api_scene_query` /
    `open_app_api_field_query`, `open_app_info_modify` / `query`,
    `marketing_card_form_template_set` / `marketing_card_message_notify`,
    `offline_material_image_upload` (multipart), `fund_batch_create` / `close` /
    `detail_query`, `fund_trans_app_pay`, `fund_trans_page_pay`,
    `fund_auth_order_app_freeze`, `trade_advance_consult`,
    `pcredit_huabei_auth_settle_apply`, `data_dataservice_ad_data_query`,
    `payment_trade_order_create`, `trade_repaybill_query`
  - OpenAPI v3 remaining: `data_bill_ereceipt_apply` / `query`,
    `zoloz_authentication_smilepay_initialize` / `customer_ftoken_query`,
    `zhima_credit_pay_after_use_agreement_query` / `agreement_transfer` /
    `credit_biz_order` / `credit_biz_order_query` / `credit_biz_order_finish`,
    `open_auth_token_app` / `query`, `open_auth_app_aes_get` / `set`,
    `open_mini_qrcode_bind` / `query` / `unbind`,
    `open_mini_baseinfo_query` / `modify` / `name_check`,
    `open_mini_category_query`, `open_mini_tips_delivery_create` / `modify` /
    `query` / `batch_query`, `open_mini_tips_statistic_query`,
    `fund_trans_pay` / `toaccount_transfer` / `order_query` / `payee_bind_query`,
    `fund_accountbook_create` / `query` / `notify_subscribe` /
    `notify_unsubscribe` / `notify_query`
  - Request/response models for all of the above
- **WeChat Pay v3 ecommerce (`rspay-wechat`)**
  - Sub-merchant applyment: `ecommerce_apply`, `ecommerce_apply_status_by_id`,
    `ecommerce_apply_status_by_out_request_no`
  - Profit sharing: `ecommerce_profit_share`, `ecommerce_profit_share_query`,
    `ecommerce_profit_share_return`, `ecommerce_profit_share_return_query`,
    `ecommerce_profit_share_finish`, `ecommerce_unsplit_amount`,
    `ecommerce_receiver_add`, `ecommerce_receiver_delete`
  - Subsidies: `ecommerce_subsidies`, `ecommerce_subsidies_return`,
    `ecommerce_subsidies_cancel`
  - Refunds: `ecommerce_refund`, `ecommerce_refund_query_by_id`,
    `ecommerce_refund_query_by_out_refund_no`, `ecommerce_refund_advance`,
    `ecommerce_refund_advance_query`
  - Balance and income records: `ecommerce_balance`, `ecommerce_day_balance`,
    `merchant_balance`, `merchant_day_balance`, `ecommerce_income_records`
  - Withdraw: `ecommerce_balance_withdraw`,
    `ecommerce_balance_withdraw_query_by_id`,
    `ecommerce_balance_withdraw_query_by_out_request_no`,
    `ecommerce_platform_withdraw`, `ecommerce_platform_withdraw_query_by_id`,
    `ecommerce_platform_withdraw_query_by_out_request_no`
  - Ecommerce models re-exported from the crate root
- **WeChat Pay v3 pay score (`rspay-wechat`)**
  - Pre-authorization: `score_permission`, `score_permission_query`,
    `score_permission_terminate`, `score_permission_openid_query`,
    `score_permission_openid_terminate`
  - Service orders: `score_order_create`, `score_direct_complete`,
    `score_order_query`, `score_order_query_by_query_id`, `score_order_cancel`,
    `score_order_modify`, `score_order_complete`, `score_order_pay`,
    `score_order_sync`
  - Pay-score models re-exported from the crate root
- **WeChat Pay v3 consumer complaints (`rspay-wechat`)**
  - Notification callback URL: `complaint_notify_url_create`,
    `complaint_notify_url_query`, `complaint_notify_url_update`,
    `complaint_notify_url_delete`
  - Complaints: `complaint_list`, `complaint_detail`,
    `complaint_negotiation_history`, `complaint_response`,
    `complaint_complete`, `complaint_update_refund_progress`,
    `complaint_response_immediate_service`
  - Images: `complaint_upload_image`, `complaint_image`
  - Complaint models re-exported from the crate root
- **WeChat Pay v3 marketing (`rspay-wechat`)**
  - Favor coupons (代金券): `favor_batch_create`, `favor_batch_start`,
    `favor_batch_grant`, `favor_batch_pause`, `favor_batch_restart`,
    `favor_batch_list`, `favor_batch_detail`, `favor_detail`, `favor_merchants`,
    `favor_items`, `favor_user_coupons`, `favor_use_flow`, `favor_refund_flow`,
    `favor_callback_url`, `favor_callback_url_set`
  - Busi-favor coupons (商家券): `busi_favor_batch_create`,
    `busi_favor_batch_detail`, `busi_favor_use`, `busi_favor_user_coupons`,
    `busi_favor_user_coupon_detail`, `busi_favor_code_upload`,
    `busi_favor_callback_url_set`, `busi_favor_callback_url`,
    `busi_favor_associate`, `busi_favor_disassociate`,
    `busi_favor_batch_update`, `busi_favor_info_update`, `busi_favor_send`,
    `busi_favor_return`, `busi_favor_deactivate`, `busi_favor_subsidy_pay`,
    `busi_favor_subsidy_pay_detail`
  - Pay-gift activity (支付有礼): `pay_gift_activity_create`,
    `pay_gift_activity_list`, `pay_gift_activity_detail`,
    `pay_gift_activity_goods`, `pay_gift_activity_terminate`,
    `pay_gift_activity_merchants`, `pay_gift_activity_merchant_add`,
    `pay_gift_activity_merchant_delete`
  - Gold plan (点金计划): `gold_plan_manage`, `gold_plan_bill_manage`,
    `gold_plan_filter_manage`, `gold_plan_open_ad_show`,
    `gold_plan_close_ad_show`
  - Marketing models re-exported from the crate root
- **WeChat Pay v3 fapiao (`rspay-wechat`)**
  - `invoice_card_template_create`, `invoice_merchant_dev_config`,
    `invoice_merchant_dev_config_query`, `invoice_query`,
    `invoice_user_title_url`, `invoice_user_title`,
    `invoice_merchant_base_info`, `invoice_merchant_tax_codes`,
    `invoice_create`, `invoice_reverse`, `invoice_file_url`,
    `invoice_upload_file`, `invoice_insert_card`
  - Fapiao models re-exported from the crate root
- **WeChat Pay v3 merchant applyment and transfer authorization (`rspay-wechat`)**
  - Applyment: `apply4_sub_submit`, `apply4_sub_query_by_business_code`,
    `apply4_sub_query_by_apply_id`, `apply4_sub_modify_settlement`,
    `apply4_sub_query_settlement`,
    `apply4_sub_query_settlement_application`
  - Transfer user confirmation authorization:
    `transfer_pre_transfer_with_auth`, `transfer_user_confirm_auth`,
    `transfer_user_confirm_auth_query`, `transfer_user_confirm_auth_close`
  - Models re-exported from the crate root
- **WeChat Pay v3 extended services (`rspay-wechat`)**
  - Payment extras: `code_pay`, `code_pay_reverse`, `partner_code_pay`,
    `partner_code_pay_reverse`, `abnormal_refund`
  - Pay score partner mode: `score_order_partner_create` / `query` / `cancel` /
    `complete`, `score_pay_params` (HMAC-SHA256 confirmation params)
  - Discount card: `discount_card_apply`, `discount_card_add_user`,
    `discount_card_query`
  - Smart guide: `smart_guide_reg`, `smart_guide_assign`, `smart_guide_query`,
    `smart_guide_update`
  - Business circle: `business_points_sync`, `business_auth_points_query`,
    `business_points_status_query`, `business_parking_sync`
  - Vehicle parking: `vehicle_parking_query`, `vehicle_parking_in`,
    `vehicle_parking_fee`, `vehicle_parking_order`
  - Partnerships: `partnerships_build`, `partnerships_terminate`,
    `partnerships_list`
  - Risk management: `violation_notify_url_create` / `query` / `update` /
    `delete`, `merchant_limitations`
  - Media: `media_upload_image`, `media_upload_video`, `media_download_image`,
    `favor_media_upload_image`
  - Bank search: `bank_search_bank`, `bank_search_personal_list`,
    `bank_search_corporate_list`, `bank_search_province_list`,
    `bank_search_city_list`, `bank_search_branch_list`
  - Palm service: `palm_service_pre_authorize`, `palm_service_openid_query`
  - Medical insurance: `med_ins_order`, `med_ins_order_query_by_mix_no`,
    `med_ins_order_query_by_out_no`
  - Profit sharing extras: `profit_sharing_unsplit_amount`,
    `profit_sharing_merchant_configs`
  - Bills and income: `ecommerce_fund_flow_bill`,
    `sub_merchant_fund_flow_bill`, `merchant_income_records`,
    `withdraw_download_err_bill`, `entrust_pay_notify`,
    `decrypt_ecommerce_bill_detail_key`
  - Partner transfers: `partner_transfer`, `partner_transfer_query`,
    `partner_transfer_query_by_out_no`, `partner_transfer_detail`,
    `partner_transfer_detail_by_out_no`
  - `verify_signature_bytes` for binary response verification, `post_with_headers`
    for `Idempotency-Key` requests, and models for all of the above
- **CMB (`rspay-cmbpay`)**
  - Endpoint constants module (`endpoints`) with all `/polypay/v1.0/mchorders/*`
    paths, bill check hosts, response codes and trade/pay-type/e-CNY constants
  - `Encryptor` (SM4 key holder), `sm2_encrypt_der_base64` / `sm2_decrypt_der_base64`
    ASN.1 DER SM2 envelope helpers, `execute_encrypted` and `*_encrypted` variants
  - Typed methods: `cancel`, `serv_pay`, `zfb_native`, `statement_url`,
    `order_qr_code_apply`, `mini_app_order`, `cloud_pay`, `ecny_unified_order`,
    `ecny_contract_unified_order`, `ecny_unified_payment`, `ecny_subwallet_pay`,
    `ecny_contract_subwallet_pay`, `pap_query`, `zfb_app`, `zfb_wap`,
    `open_id_query`, `qr_code_apply_encrypted`, `pay_encrypted`,
    `serv_pay_encrypted`, `zfb_native_encrypted`, `order_qr_code_apply_encrypted`,
    `mini_app_order_encrypted`, `zfb_app_encrypted`, `zfb_wap_encrypted`
  - Bill record (对账文件) protocol: `bill_record` with dedicated `bill_check_host`
    configuration, SM2 base64 `sign` + hex `apisign` headers, response code helpers
    (`is_bill_ready` / `is_bill_not_generated` / `is_no_bill` / `is_bill_empty`,
    `settle_status_desc`), `download_bill` and `BillChannel` implementation
  - Extended models: service window, Alipay native/APP/WAP, order QR, mini program,
    cloud pay, e-CNY order/payment/sub-wallet, PAP query, OpenID query, statement
    URL, cancel, bill record; richer order query / refund / notify / pay fields
- **Lakala (`rspay-lakala`)**
  - Endpoint templates module (`endpoints`)
  - Jump pages: `qrcode_pay`, `h5_pay`, `h5_alipay_plus_pay`, `jsapi_wechat_pay`,
    `jsapi_alipay_pay`, `jsapi_alipay_plus_pay`
  - Additional order types: `create_native_jsapi_order`, `create_retail_order`,
    `create_retail_qrcode_order`, `create_web_gateway_order`,
    `create_sdk_payment_order`
  - Customs reports: `create_report_single`, `create_report_separate`,
    `report_status`, `report_sub_status`, `modify_report_single`,
    `modify_report_separate`, `resend_report_single`, `resend_report_separate`
  - `RetailPayRsp`, `ReportRsp` / `ReportSub` models
- **Channel parity extras (`rspay-wechat`, `rspay-douyin`, `rspay-qq`, `rspay-alipay`)**
  - WeChat v3: new-version transfer electronic receipts (`transfer_elecsign_merchant` /
    `transfer_elecsign_merchant_query` / `transfer_elecsign` / `transfer_elecsign_query` /
    `transfer_elecsign_download`), QQ mini-program H5 pay (`qq_transaction_h5`,
    `combine_qq_transaction_h5`), client pay-sign helpers (`pay_sign_of_jsapi`,
    `pay_sign_of_app`, `pay_sign_of_applet`), `WechatConfig::qq_base_url`
  - WeChat v2: `report` (交易保障) and `ReportRequest` / `ReportResponse`
  - Douyin: `pay_sign_of_app`, `pay_sign_of_jsapi` client helpers
  - QQ: `statement_down` / `acc_roll` request validation matching gopay
  - Alipay v2: `page_execute`, `user_agreement_page_sign_in_app`,
    `data_bill_download_url_query` alias
  - Alipay v3: `trade_fast_pay_refund_query` / `data_bill_download_url_query` aliases,
    `mobile_phone_number_decryption` (AES-CBC, `AlipayConfig::aes_key`)
- **Cross-channel notification and bill coverage**
  - `rspay-notify` integration tests wiring Alipay v2/v3, WeChat v3, WeChat v2, Douyin,
    CMB (signed acknowledgement verified with the merchant key), Lakala and QQ through
    the same `NotifyRouter`, including `handle_any`, `channel_from_path` and the desirable
    router forwarding signed headers
  - `BillChannel` tests for Lakala (`Trade` / `FundFlow` / `ProfitShare` data URLs) and
    QQ (`Trade` / `FundFlow` CSV statements), alongside existing Alipay, WeChat, Douyin
    and CMB coverage
  - `notify_server` example (desirable HTTP service registering all channels from the
    environment) and `unified_channel` example extended with `BillChannel`

## [0.1.0] - 2026-12-25

First public release of the rspay workspace.

### Added

- **Core (`rspay-core`)**
  - Unified types: `Amount` (integer cents, exact decimal parsing), `PaymentScene`,
    `TradeState`, `RefundState`, `NotifyEvent`, `NotifyAck`, `ChannelError`, `Error`
  - `PaymentChannel`, `SettlementChannel` and `BillChannel` traits with per-channel
    `notify_ack()` / `notify_failure_ack()`
  - Cryptography: RSA (PKCS#1 v1.5, raw PKCS#1 v1.5, OAEP), AES-256-GCM (standard and
    arbitrary nonce), X.509 certificate parsing and Alipay-compatible certificate serial numbers
  - `HttpClient` built on `reqwest` (rustls) with environment-only proxy configuration
  - Bill helpers: GZIP decompression and SHA1/SHA256/MD5 hash verification
- **Alipay (`rspay-alipay`)**
  - openapi v2: RSA2 signing, public-key and certificate modes, precreate / create / app /
    wap / page pay, query / close / cancel / refund / page refund / refund query,
    settlement, transfer and bill download URL APIs
  - OpenAPI v3 (`v3::AlipayV3Client`): `ALIPAY-SHA256withRSA` Authorization header signing,
    response header verification, `/v3/alipay/trade/*` and settlement / transfer / bill endpoints
- **WeChat Pay (`rspay-wechat`)**
  - API v3: `WECHATPAY2-SHA256-RSA2048` signing, JSAPI / Native / H5 / App payments,
    query / close / refund / refund query, profit sharing, transfers, bills, platform
    certificate auto-download and refresh, AES-256-GCM notify decryption, RSA-OAEP
  - API v2 XML (`v2::WechatV2Client`): MD5 / HMAC-SHA256 signing, unified order, micropay,
    query, close, reverse, refund, refund query, transfers, bank payouts, profit sharing,
    red packets, bills, AES-256-ECB refund notify decryption, paySign, sandbox mode
- **Douyin Pay (`rspay-douyin`)**
  - `DouyinPay-RSA` signing, App / JSAPI / Native / H5 payments, query / close / refund,
    notify decryption, bills, profit sharing, transfers, RSA PKCS#1 v1.5 field encryption
- **QQ Pay (`rspay-qq`)**
  - XML protocol with MD5 / HMAC-SHA256 signing, micropay / unified order / query / close /
    reverse / refund / refund query, bills, red packets, optional client certificate
- **Apple App Store Server API (`rspay-apple`)**
  - ES256 JWT tokens, transaction / subscription / refund / consumption APIs, notification v2
    JWS verification, legacy `verifyReceipt`
- **PayPal (`rspay-paypal`)**
  - OAuth2 token with auto refresh, Orders v2, Payments v2, Payouts, Webhooks and
    `verify-webhook-signature`
- **Lakala (`rspay-lakala`)**
  - SHA-256 signing, QR / Native / H5 / JSAPI / mini program orders, query / close / refund,
    exchange rate, encryption key, order and transaction lists, settlements, coupons
- **Allinpay (`rspay-allinpay`)**
  - RSA-SHA1 signing, unified / scan / native pay, query, query confirm, refund, cancel, close
- **Saobei (`rspay-saobei`)**
  - MD5 signing with `access_token`, mini program / barcode pay, query, refund, refund query
- **CMB (`rspay-cmbpay`)**
  - SM2/SM3/SM4 signing and encryption, QR code apply, online pay, barcode pay, query, refund,
    close, signed notification acknowledgement
- **JD Pay (`rspay-jdpay`)**
  - V2.0 XML envelope with 3DES-ECB field encryption and raw RSA PKCS#1 v1.5 SHA-256 signing,
    unified order, barcode pay, query, refund, revoke, refund query, user relation,
    PC / H5 `saveOrder` forms, APP `signData`, notification decryption and verification
- **Meituan Pay (`rspay-meituan`)**
  - SHA-256 JSON API signing, precreate for Native / JSAPI / App / H5, barcode pay, query,
    refund, refund query, cancel, close, JSAPI cashier URL, form / JSON notify verification
- **Notification dispatch (`rspay-notify`)**
  - `NotifyRouter` with named channels, async `NotifyEvent` handlers, `dispatch` / `handle` /
    `handle_any`, built-in desirable integration (`notify_router`, `notify_handler`)
- **Umbrella crate (`rspay`)**
  - Feature flags for every channel and `notify`, all enabled by default
- **Workspace**
  - Edition 2024, MSRV 1.88, GitHub Actions CI (fmt, clippy, tests, docs, per-feature matrix)

[0.1.0]: https://github.com/rspay-rs/rspay/releases/tag/v0.1.0
[0.2.0]: https://github.com/rspay-rs/rspay/releases/tag/v0.2.0
