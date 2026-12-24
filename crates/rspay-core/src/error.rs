use std::fmt;

/// A channel-level business error returned by a payment provider.
///
/// Alipay uses `code` / `msg` / `sub_code` / `sub_msg`; WeChat Pay v3 uses
/// `code` / `message`. Both map cleanly onto this type.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ChannelError {
  /// Provider error code, e.g. `40002` or `PARAM_ERROR`.
  pub code: String,
  /// Human readable error message.
  #[serde(default)]
  pub message: String,
  /// Alipay `sub_code`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_code: Option<String>,
  /// Alipay `sub_msg`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_msg: Option<String>,
}

impl ChannelError {
  /// Create a channel error from a code and message.
  pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
    Self {
      code: code.into(),
      message: message.into(),
      sub_code: None,
      sub_msg: None,
    }
  }

  /// Attach Alipay style `sub_code` / `sub_msg` details.
  #[must_use]
  pub fn with_sub(mut self, sub_code: Option<String>, sub_msg: Option<String>) -> Self {
    self.sub_code = sub_code;
    self.sub_msg = sub_msg;
    self
  }
}

impl fmt::Display for ChannelError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "[{}] {}", self.code, self.message)?;
    if let Some(sub_code) = &self.sub_code {
      write!(f, " (sub_code={sub_code}")?;
      if let Some(sub_msg) = &self.sub_msg {
        write!(f, ", sub_msg={sub_msg}")?;
      }
      write!(f, ")")?;
    } else if let Some(sub_msg) = &self.sub_msg {
      write!(f, " (sub_msg={sub_msg})")?;
    }
    Ok(())
  }
}

impl std::error::Error for ChannelError {}

/// The unified error type used across all rspay crates.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// Invalid or missing client configuration.
  #[error("configuration error: {0}")]
  Config(String),

  /// Invalid request parameter.
  #[error("invalid parameter: {0}")]
  InvalidParam(String),

  /// Cryptographic operation failed (key parsing, encryption, ...).
  #[error("cryptography error: {0}")]
  Crypto(String),

  /// Signature verification failed.
  #[error("signature verification failed: {0}")]
  Signature(String),

  /// Payment provider returned a business error.
  #[error("channel error {0}")]
  Channel(#[from] ChannelError),

  /// Transport level failure.
  #[error("http error: {0}")]
  Http(#[from] reqwest::Error),

  /// JSON (de)serialization failure.
  #[error("json error: {0}")]
  Json(#[from] serde_json::Error),

  /// The provider returned an unexpected payload.
  #[error("unexpected response: {0}")]
  UnexpectedResponse(String),
}

impl Error {
  /// Convenience constructor for [`Error::Config`].
  pub fn config(message: impl Into<String>) -> Self {
    Self::Config(message.into())
  }

  /// Convenience constructor for [`Error::InvalidParam`].
  pub fn invalid_param(message: impl Into<String>) -> Self {
    Self::InvalidParam(message.into())
  }

  /// Convenience constructor for [`Error::Crypto`].
  pub fn crypto(message: impl Into<String>) -> Self {
    Self::Crypto(message.into())
  }

  /// Convenience constructor for [`Error::Signature`].
  pub fn signature(message: impl Into<String>) -> Self {
    Self::Signature(message.into())
  }

  /// Returns the channel error if this is a business error.
  pub fn as_channel_error(&self) -> Option<&ChannelError> {
    match self {
      Self::Channel(err) => Some(err),
      _ => None,
    }
  }
}

/// Convenience result alias.
pub type Result<T> = std::result::Result<T, Error>;
