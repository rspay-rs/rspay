//! Stripe client configuration.

use std::time::Duration;

use rspay_core::{Error, Result};

/// Stripe production REST API base URL.
pub const PROD_BASE_URL: &str = "https://api.stripe.com";
/// Stripe production file upload / download host.
pub const FILES_BASE_URL: &str = "https://files.stripe.com";
/// Stripe default API version pinned via the `Stripe-Version` header.
///
/// Mirrors the OpenAPI spec shipped with `stripe/openapi` (`2026-09-30.endive`).
pub const STRIPE_API_VERSION: &str = "2026-09-30.endive";

/// Configuration for [`crate::StripeClient`].
#[derive(Clone)]
pub struct StripeConfig {
  pub(crate) secret_key: String,
  pub(crate) publishable_key: Option<String>,
  pub(crate) webhook_secret: Option<String>,
  pub(crate) api_version: String,
  pub(crate) base_url: String,
  pub(crate) files_base_url: String,
  pub(crate) notify_url: Option<String>,
  pub(crate) default_currency: String,
  pub(crate) timeout: Duration,
  pub(crate) max_network_retries: u32,
}

impl std::fmt::Debug for StripeConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("StripeConfig")
      .field("publishable_key", &self.publishable_key)
      .field("has_webhook_secret", &self.webhook_secret.is_some())
      .field("api_version", &self.api_version)
      .field("base_url", &self.base_url)
      .field("files_base_url", &self.files_base_url)
      .field("notify_url", &self.notify_url)
      .field("default_currency", &self.default_currency)
      .field("max_network_retries", &self.max_network_retries)
      .finish_non_exhaustive()
  }
}

impl StripeConfig {
  /// Create a production configuration with a secret API key (`sk_live_...` or
  /// `sk_test_...`).
  pub fn new(secret_key: impl Into<String>) -> Result<Self> {
    let secret_key = secret_key.into();
    if secret_key.trim().is_empty() {
      return Err(Error::config("Stripe secret_key must not be empty"));
    }
    Ok(Self {
      secret_key,
      publishable_key: None,
      webhook_secret: None,
      api_version: STRIPE_API_VERSION.to_string(),
      base_url: PROD_BASE_URL.to_string(),
      files_base_url: FILES_BASE_URL.to_string(),
      notify_url: None,
      default_currency: "usd".to_string(),
      timeout: Duration::from_secs(30),
      max_network_retries: 0,
    })
  }

  /// Optional publishable key (`pk_...`), exposed for client-side integrations.
  #[must_use]
  pub fn publishable_key(mut self, key: impl Into<String>) -> Self {
    self.publishable_key = Some(key.into());
    self
  }

  /// Webhook signing secret (`whsec_...`) used by
  /// [`crate::StripeClient::parse_webhook`].
  #[must_use]
  pub fn webhook_secret(mut self, secret: impl Into<String>) -> Self {
    self.webhook_secret = Some(secret.into());
    self
  }

  /// Override the `Stripe-Version` header sent with every API request.
  #[must_use]
  pub fn api_version(mut self, version: impl Into<String>) -> Self {
    self.api_version = version.into();
    self
  }

  /// Override the API base URL (e.g. a mock server in tests).
  #[must_use]
  pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
    self.base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Override the files host used to download report / bill files (defaults to
  /// `https://files.stripe.com`; tests point this at a mock server).
  #[must_use]
  pub fn files_base_url(mut self, base_url: impl Into<String>) -> Self {
    self.files_base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Default notification URL stored in PaymentIntent / Checkout Session
  /// metadata when the request does not carry one.
  #[must_use]
  pub fn notify_url(mut self, url: impl Into<String>) -> Self {
    self.notify_url = Some(url.into());
    self
  }

  /// Default currency (lower-case ISO 4217, e.g. `usd`) used when a request
  /// does not specify one.
  #[must_use]
  pub fn default_currency(mut self, currency: impl Into<String>) -> Self {
    self.default_currency = currency.into().to_ascii_lowercase();
    self
  }

  /// Per-request HTTP timeout (defaults to 30 seconds).
  #[must_use]
  pub fn timeout(mut self, timeout: Duration) -> Self {
    self.timeout = timeout;
    self
  }

  /// Number of automatic retries on network errors / 5xx / 429 responses.
  ///
  /// Stripe recommends retrying with exponential backoff; the client waits
  /// `500ms * 2^attempt` between attempts (capped at 8 seconds).
  #[must_use]
  pub fn max_network_retries(mut self, retries: u32) -> Self {
    self.max_network_retries = retries.min(10);
    self
  }

  /// Secret API key.
  pub fn secret_key(&self) -> &str {
    &self.secret_key
  }

  /// Publishable key, if configured.
  pub fn publishable_key_value(&self) -> Option<&str> {
    self.publishable_key.as_deref()
  }

  /// Webhook signing secret, if configured.
  pub fn webhook_secret_value(&self) -> Option<&str> {
    self.webhook_secret.as_deref()
  }

  /// API version sent in the `Stripe-Version` header.
  pub fn api_version_value(&self) -> &str {
    &self.api_version
  }

  /// Base URL currently configured.
  pub fn base_url_value(&self) -> &str {
    &self.base_url
  }

  /// Default currency.
  pub fn default_currency_value(&self) -> &str {
    &self.default_currency
  }

  /// Files host currently configured.
  pub fn files_base_url_value(&self) -> &str {
    &self.files_base_url
  }

  /// Default notification URL, if configured.
  pub fn notify_url_value(&self) -> Option<&str> {
    self.notify_url.as_deref()
  }
}
