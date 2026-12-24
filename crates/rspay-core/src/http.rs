//! Thin async HTTP layer built on top of `reqwest`.

use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

use crate::error::{Error, Result};

/// Default per-request timeout.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// An HTTP request to be executed by [`HttpClient`].
#[derive(Debug, Clone)]
pub struct HttpRequest {
  /// HTTP method (`GET`, `POST`, ...).
  pub method: reqwest::Method,
  /// Absolute URL.
  pub url: String,
  /// Request headers.
  pub headers: Vec<(String, String)>,
  /// Request body bytes.
  pub body: Option<Vec<u8>>,
}

impl HttpRequest {
  /// Create a POST request.
  pub fn post(url: impl Into<String>) -> Self {
    Self {
      method: reqwest::Method::POST,
      url: url.into(),
      headers: Vec::new(),
      body: None,
    }
  }

  /// Create a GET request.
  pub fn get(url: impl Into<String>) -> Self {
    Self {
      method: reqwest::Method::GET,
      url: url.into(),
      headers: Vec::new(),
      body: None,
    }
  }

  /// Add a header.
  #[must_use]
  pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
    self.headers.push((name.into(), value.into()));
    self
  }

  /// Set the body bytes.
  #[must_use]
  pub fn body(mut self, body: impl Into<Vec<u8>>) -> Self {
    self.body = Some(body.into());
    self
  }
}

/// An HTTP response returned by [`HttpClient`].
#[derive(Debug, Clone)]
pub struct HttpResponse {
  /// Numeric HTTP status code.
  pub status: u16,
  /// Response headers.
  pub headers: HeaderMap,
  /// Response body bytes.
  pub body: Vec<u8>,
}

impl HttpResponse {
  /// Returns true for 2xx status codes.
  pub fn is_success(&self) -> bool {
    (200..300).contains(&self.status)
  }

  /// Interpret the body as UTF-8 text (lossy).
  pub fn text(&self) -> String {
    String::from_utf8_lossy(&self.body).into_owned()
  }

  /// Look up a response header by case-insensitive name.
  pub fn header(&self, name: &str) -> Option<&str> {
    self.headers.get(name).and_then(|v| v.to_str().ok())
  }
}

/// A small wrapper around [`reqwest::Client`] with sensible payment defaults.
#[derive(Debug, Clone)]
pub struct HttpClient {
  inner: reqwest::Client,
}

impl HttpClient {
  /// Build a client with the given timeout.
  pub fn new(timeout: Duration) -> Result<Self> {
    let inner = reqwest::Client::builder()
      .timeout(timeout)
      .connect_timeout(Duration::from_secs(10))
      .user_agent(concat!("rspay/", env!("CARGO_PKG_VERSION")))
      .build()
      .map_err(Error::Http)?;
    Ok(Self { inner })
  }

  /// Wrap an existing [`reqwest::Client`].
  pub fn from_client(inner: reqwest::Client) -> Self {
    Self { inner }
  }

  /// Access the underlying [`reqwest::Client`].
  pub fn inner(&self) -> &reqwest::Client {
    &self.inner
  }

  /// Execute an [`HttpRequest`].
  pub async fn send(&self, request: HttpRequest) -> Result<HttpResponse> {
    let mut builder = self.inner.request(request.method, &request.url);
    let mut headers = HeaderMap::new();
    for (name, value) in &request.headers {
      let header_name = HeaderName::from_bytes(name.as_bytes())
        .map_err(|e| Error::invalid_param(format!("invalid header name {name:?}: {e}")))?;
      let header_value = HeaderValue::from_str(value)
        .map_err(|e| Error::invalid_param(format!("invalid header value for {name:?}: {e}")))?;
      headers.insert(header_name, header_value);
    }
    builder = builder.headers(headers);
    if let Some(body) = request.body {
      builder = builder.body(body);
    }
    let response = builder.send().await.map_err(Error::Http)?;
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    let body = response.bytes().await.map_err(Error::Http)?.to_vec();
    Ok(HttpResponse {
      status,
      headers,
      body,
    })
  }
}

impl Default for HttpClient {
  fn default() -> Self {
    Self::new(DEFAULT_TIMEOUT).expect("failed to build default HTTP client")
  }
}
