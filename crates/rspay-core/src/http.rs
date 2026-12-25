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
  /// Returns a [`reqwest::ClientBuilder`] preconfigured with rspay defaults:
  /// request timeout, connect timeout, user agent and environment-only proxy
  /// configuration.
  ///
  /// Proxy settings are read from the standard `HTTP_PROXY`, `HTTPS_PROXY`,
  /// `ALL_PROXY` and `NO_PROXY` environment variables (matching Go's
  /// `net/http`), never from OS-level proxy settings. This keeps behavior
  /// predictable regardless of which optional dependencies are compiled into
  /// the final binary.
  pub fn builder(timeout: Duration) -> reqwest::ClientBuilder {
    let builder = reqwest::Client::builder()
      .timeout(timeout)
      .connect_timeout(Duration::from_secs(10))
      .user_agent(concat!("rspay/", env!("CARGO_PKG_VERSION")));
    configure_env_proxy(builder)
  }

  /// Build a client with the given timeout.
  pub fn new(timeout: Duration) -> Result<Self> {
    let inner = Self::builder(timeout).build().map_err(Error::Http)?;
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

/// Read the first non-empty environment variable from `names`.
fn env_var(names: &[&str]) -> Option<String> {
  names.iter().find_map(|name| {
    std::env::var(name)
      .ok()
      .map(|value| value.trim().to_string())
      .filter(|value| !value.is_empty())
  })
}

/// Configure environment-only proxy settings on `builder`.
///
/// Disables reqwest's automatic OS proxy detection so behavior only depends on
/// `HTTP_PROXY` / `HTTPS_PROXY` / `ALL_PROXY` / `NO_PROXY` (matching Go's
/// `net/http`).
fn configure_env_proxy(builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
  let mut builder = builder.no_proxy();
  let no_proxy = reqwest::NoProxy::from_env();
  let normalize = |value: String| -> String {
    if value.contains("://") {
      value
    } else {
      format!("http://{value}")
    }
  };
  let all = env_var(&["ALL_PROXY", "all_proxy"]).map(normalize);
  let http = env_var(&["HTTP_PROXY", "http_proxy"])
    .map(normalize)
    .or_else(|| all.clone());
  let https = env_var(&["HTTPS_PROXY", "https_proxy"]).map(normalize).or(all);
  if let Some(http) = http
    && let Ok(proxy) = reqwest::Proxy::http(http)
  {
    builder = builder.proxy(proxy.no_proxy(no_proxy.clone()));
  }
  if let Some(https) = https
    && let Ok(proxy) = reqwest::Proxy::https(https)
  {
    builder = builder.proxy(proxy.no_proxy(no_proxy));
  }
  builder
}
