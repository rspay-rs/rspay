//! WeChat Open Platform OAuth2 helpers (微信开放平台 / 公众平台 网页授权).
//!
//! These endpoints live on `https://api.weixin.qq.com` and return JSON (not
//! XML). They authenticate with the app id and app secret rather than the
//! merchant API key:
//!
//! - `GET /sns/oauth2/access_token` — exchange a `code` for an access token
//! - `GET /sns/oauth2/refresh_token` — refresh an access token
//! - `GET /sns/auth` — check whether an access token is valid
//! - `GET /sns/userinfo` — fetch the user's profile

use rspay_core::{ChannelError, Error, HttpClient, HttpRequest, Result};

use crate::v2::config::OAUTH2_BASE_URL;
use crate::v2::models::{Oauth2AccessToken, Oauth2CheckTokenResponse, Oauth2UserInfo};

/// Client for WeChat Open Platform OAuth2 endpoints.
#[derive(Clone)]
pub struct WechatOauth2Client {
  app_id: String,
  app_secret: String,
  base_url: String,
  http: HttpClient,
}

impl std::fmt::Debug for WechatOauth2Client {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("WechatOauth2Client")
      .field("app_id", &self.app_id)
      .field("base_url", &self.base_url)
      .finish_non_exhaustive()
  }
}

impl WechatOauth2Client {
  /// Create a client for the production OAuth2 API.
  pub fn new(app_id: impl Into<String>, app_secret: impl Into<String>) -> Result<Self> {
    let app_id = app_id.into();
    let app_secret = app_secret.into();
    if app_id.trim().is_empty() {
      return Err(Error::config("wechat oauth2 app_id must not be empty"));
    }
    if app_secret.trim().is_empty() {
      return Err(Error::config("wechat oauth2 app_secret must not be empty"));
    }
    Ok(Self {
      app_id,
      app_secret,
      base_url: OAUTH2_BASE_URL.to_string(),
      http: HttpClient::default(),
    })
  }

  /// Override the API base URL (e.g. a mock server in tests).
  #[must_use]
  pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
    self.base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Base URL currently configured.
  pub fn base_url_value(&self) -> &str {
    &self.base_url
  }

  /// `GET /sns/oauth2/access_token` — exchange an authorization `code` for an
  /// access token.
  pub async fn access_token(&self, code: &str) -> Result<Oauth2AccessToken> {
    if code.trim().is_empty() {
      return Err(Error::invalid_param("code must not be empty"));
    }
    let response: Oauth2AccessToken = self
      .get_json(
        "/sns/oauth2/access_token",
        &[
          ("appid", self.app_id.as_str()),
          ("secret", self.app_secret.as_str()),
          ("code", code),
          ("grant_type", "authorization_code"),
        ],
      )
      .await?;
    check_errcode(response.errcode, &response.errmsg)?;
    Ok(response)
  }

  /// `GET /sns/oauth2/refresh_token` — refresh an OAuth2 access token.
  pub async fn refresh_token(&self, refresh_token: &str) -> Result<Oauth2AccessToken> {
    if refresh_token.trim().is_empty() {
      return Err(Error::invalid_param("refresh_token must not be empty"));
    }
    let response: Oauth2AccessToken = self
      .get_json(
        "/sns/oauth2/refresh_token",
        &[
          ("appid", self.app_id.as_str()),
          ("grant_type", "refresh_token"),
          ("refresh_token", refresh_token),
        ],
      )
      .await?;
    check_errcode(response.errcode, &response.errmsg)?;
    Ok(response)
  }

  /// `GET /sns/auth` — check whether an access token is valid.
  pub async fn check_access_token(
    &self,
    access_token: &str,
    openid: &str,
  ) -> Result<Oauth2CheckTokenResponse> {
    if access_token.trim().is_empty() {
      return Err(Error::invalid_param("access_token must not be empty"));
    }
    if openid.trim().is_empty() {
      return Err(Error::invalid_param("openid must not be empty"));
    }
    let response: Oauth2CheckTokenResponse = self
      .get_json("/sns/auth", &[("access_token", access_token), ("openid", openid)])
      .await?;
    check_errcode(response.errcode, &response.errmsg)?;
    Ok(response)
  }

  /// `GET /sns/userinfo` — fetch the user's profile.
  ///
  /// `lang` defaults to `zh_CN`; pass `zh_TW` or `en` for other languages.
  pub async fn user_info(
    &self,
    access_token: &str,
    openid: &str,
    lang: Option<&str>,
  ) -> Result<Oauth2UserInfo> {
    if access_token.trim().is_empty() {
      return Err(Error::invalid_param("access_token must not be empty"));
    }
    if openid.trim().is_empty() {
      return Err(Error::invalid_param("openid must not be empty"));
    }
    let mut query = vec![("access_token", access_token), ("openid", openid)];
    if let Some(lang) = lang {
      query.push(("lang", lang));
    }
    let response: Oauth2UserInfo = self.get_json("/sns/userinfo", &query).await?;
    check_errcode(response.errcode, &response.errmsg)?;
    Ok(response)
  }

  async fn get_json<T: serde::de::DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Result<T> {
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    for (key, value) in query {
      serializer.append_pair(key, value);
    }
    let url = format!("{}{path}?{}", self.base_url, serializer.finish());
    let request = HttpRequest::get(url).header("accept", "application/json");
    let response = self.http.send(request).await?;
    let text = response.text();
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "WeChat OAuth2 API returned HTTP {}: {}",
        response.status,
        truncate(&text, 512)
      )));
    }
    serde_json::from_str(&text).map_err(|e| {
      Error::UnexpectedResponse(format!(
        "invalid WeChat OAuth2 response JSON: {e}: {}",
        truncate(&text, 512)
      ))
    })
  }
}

fn check_errcode(errcode: i64, errmsg: &str) -> Result<()> {
  if errcode != 0 {
    return Err(Error::Channel(ChannelError::new(
      errcode.to_string(),
      errmsg.to_string(),
    )));
  }
  Ok(())
}

fn truncate(s: &str, max: usize) -> String {
  if s.chars().count() <= max {
    s.to_string()
  } else {
    let prefix: String = s.chars().take(max).collect();
    format!("{prefix}...")
  }
}
