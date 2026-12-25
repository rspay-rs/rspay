//! Alipay OpenAPI v3 request signing and response verification.
//!
//! Requests carry an `Authorization` header of the form
//! `ALIPAY-SHA256withRSA app_id=...,app_cert_sn=...,nonce=...,timestamp=...,sign=...`
//! where the signature is RSA PKCS#1 v1.5 over
//!
//! ```text
//! ${authString}\n${httpMethod}\n${uri}\n${body}\n[${appAuthToken}\n]
//! ```
//!
//! Responses are verified with the `alipay-timestamp`, `alipay-nonce` and
//! `alipay-signature` headers over
//!
//! ```text
//! ${timestamp}\n${nonce}\n${body}\n
//! ```

use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
use rspay_core::{Error, Result};

/// Signature scheme prefix used in the `Authorization` header.
pub const AUTH_SCHEMA: &str = "ALIPAY-SHA256withRSA";

/// Request header carrying the signed authorization string.
pub const HEADER_AUTHORIZATION: &str = "Authorization";
/// Request header carrying a unique request id.
pub const HEADER_REQUEST_ID: &str = "alipay-request-id";
/// Request header carrying the SDK version.
pub const HEADER_SDK_VERSION: &str = "alipay-sdk-version";
/// Request header carrying the app auth token for third-party calls.
pub const HEADER_APP_AUTH_TOKEN: &str = "alipay-app-auth-token";
/// Response header carrying the signing timestamp.
pub const HEADER_TIMESTAMP: &str = "alipay-timestamp";
/// Response header carrying the signing nonce.
pub const HEADER_NONCE: &str = "alipay-nonce";
/// Response header carrying the response signature.
pub const HEADER_SIGNATURE: &str = "alipay-signature";

/// Parameters that make up a v3 `Authorization` header.
#[derive(Debug, Clone)]
pub struct Authorization<'a> {
  /// Application id.
  pub app_id: &'a str,
  /// Application public-key certificate serial number (certificate mode only).
  pub app_cert_sn: Option<&'a str>,
  /// HTTP method, e.g. `POST` or `GET`.
  pub method: &'a str,
  /// Request URI including the query string, excluding the host.
  pub uri: &'a str,
  /// Request body text (empty string for GET requests).
  pub body: &'a str,
  /// Millisecond timestamp as a decimal string.
  pub timestamp: &'a str,
  /// Random nonce.
  pub nonce: &'a str,
  /// Application auth token for third-party calls, if any.
  pub app_auth_token: Option<&'a str>,
}

impl<'a> Authorization<'a> {
  /// Create authorization parameters for a request.
  pub fn new(
    app_id: &'a str,
    method: &'a str,
    uri: &'a str,
    body: &'a str,
    timestamp: &'a str,
    nonce: &'a str,
  ) -> Self {
    Self {
      app_id,
      app_cert_sn: None,
      method,
      uri,
      body,
      timestamp,
      nonce,
      app_auth_token: None,
    }
  }

  /// Set the application certificate serial number.
  #[must_use]
  pub fn app_cert_sn(mut self, app_cert_sn: Option<&'a str>) -> Self {
    self.app_cert_sn = app_cert_sn;
    self
  }

  /// Set the application auth token.
  #[must_use]
  pub fn app_auth_token(mut self, app_auth_token: Option<&'a str>) -> Self {
    self.app_auth_token = app_auth_token;
    self
  }

  /// The authentication string embedded in the `Authorization` header.
  ///
  /// `app_cert_sn` is omitted when empty (public-key mode).
  pub fn auth_string(&self) -> String {
    let mut out = format!("app_id={}", self.app_id);
    if let Some(sn) = self.app_cert_sn.filter(|sn| !sn.is_empty()) {
      out.push_str(",app_cert_sn=");
      out.push_str(sn);
    }
    out.push_str(",nonce=");
    out.push_str(self.nonce);
    out.push_str(",timestamp=");
    out.push_str(self.timestamp);
    out
  }

  /// The exact string that is signed.
  pub fn sign_content(&self) -> String {
    let mut content = format!(
      "{}\n{}\n{}\n{}\n",
      self.auth_string(),
      self.method,
      self.uri,
      self.body
    );
    if let Some(token) = self.app_auth_token.filter(|token| !token.is_empty()) {
      content.push_str(token);
      content.push('\n');
    }
    content
  }
}

/// Build the `Authorization` header value for a v3 request.
pub fn authorization_header(signer: &RsaSigner, authorization: &Authorization<'_>) -> Result<String> {
  let content = authorization.sign_content();
  let signature = signer.sign(HashAlgorithm::Sha256, content.as_bytes())?;
  Ok(format!(
    "{AUTH_SCHEMA} {},sign={signature}",
    authorization.auth_string()
  ))
}

/// The exact string signed by Alipay in a v3 response.
pub fn response_sign_content(timestamp: &str, nonce: &str, body: &str) -> String {
  format!("{timestamp}\n{nonce}\n{body}\n")
}

/// Verify an Alipay v3 response signature.
pub fn verify_response(
  verifier: &RsaVerifier,
  timestamp: &str,
  nonce: &str,
  body: &str,
  signature: &str,
) -> Result<()> {
  if timestamp.is_empty() || nonce.is_empty() || signature.is_empty() {
    return Err(Error::signature(
      "alipay v3 response missing signature headers (alipay-timestamp / alipay-nonce / alipay-signature)",
    ));
  }
  let content = response_sign_content(timestamp, nonce, body);
  verifier.verify(HashAlgorithm::Sha256, content.as_bytes(), signature)
}

#[cfg(test)]
mod tests {
  use super::*;

  const APP_PRIVATE: &str = include_str!("../../tests/fixtures/app_private.pem");
  const ALIPAY_PUBLIC: &str = include_str!("../../tests/fixtures/alipay_public.pem");

  // Reference vectors generated independently with Node.js `crypto.createSign`.
  const POST_CERT_SIGNATURE: &str = "vyGUWpRBGCiGYgIgWs+4BA4nGld5rx00xOVvJGADrCJT+5oHcBdNGGnAmuLoz/riHuzfbFNwNyUeBOgqtGN7SQUrEBD7w5WMLCCVrxOE3fEaSouwe684IYGpz0+w4IvFuyWxxel99GU6O5sSF5pQc1fvcKe8pOFBZkm8q+GTLtV2QkSGWQBQN+NuY+hN/sf0Rj7S+dhDcd+gniZM7Pk12XhFYHNbr19LxRpEsu3cKKULaGFyLjooIKekAHF5Wnr4AT1lX3Uuey0A31E0fYDwvmTL7sF2K79tv2MuElvl0/qizSSsZETJgF+gBpGE3KqIevozgoDWNA9Q6UTgFu0M2A==";
  const GET_CERT_SIGNATURE: &str = "QJngVdAr37dv9E3lr9hltiuosdrgN3RmY1plS2Ld/JNSgIiWorbkNEQmNHsb0xzXpGi0mWhHzomnEkGJJoHMXhib4E8U9KjIDBluk64TZypwoUEEnYq0CYC+kdDQKXQld7H6dv76HjgHXzsscTcYdTJJvnaAtivp/NhRnN4rga3UsEAPl1VdJ2h1+U8BmWgadFxGB5i6YysKW8DmPjy8NMvnNZgEqMi2/i0hFlv1D9rWxvsn9AqnbtPKltMEWSOG2SBnJQy59O5czQPY+4jnILroKMU2Y09tXV5CQuMOqN8QJeHwKtSN8CgFpQ4jmIe4vbQwHv4+eypPA3ElckStVw==";
  const POST_TOKEN_SIGNATURE: &str = "TwPl9oWQFmfQafT/qsmeAXp2heYytaLzvxxrHS9sBPfbcIzw9Wgj6KjC4sLRVm9td1byvHbhTNb8wiPZG9uCuIhzSosIkzUSnt+hlvlCzWmDk360QdiyI0O6jM4Sr/gvv2OrO52Acn+z3LzCTCU0sLz6ItGMD9QP3W7vp2X8ELHE7+YXIksRt+bvtTrRAoq9zA19HB00fsIKK45e8gCTTDSnqHftJZhgVd/Yn7v5Pms9PgTNT7+ulDmv0CDrBmWYtzBQUGuV5TPtqOP86Rf2nzXqIvbZ9TmaX3p+AD6H5ZaHK2zbwEA21GWuES/8zm4YVGE9/8qXinoEEObt+pSRCw==";
  const POST_NO_CERT_SIGNATURE: &str = "jc2NpsxLN2uybR9SNk075+/X+zbdO6YCWRZ1qcX8BHBggr5+Tr2XZouEv3Ows1fE+pXViZctLVdfHdLkje419uhf+yxu8dBbVKOUnbBwpVFitFnwkya2CdtfQR+d6qs76hpUSnU2Qer23Uj0E0zhrtwH9K07MmByDEgK+3VqB7Jd/vs46T8B8vt5O5Vo07mCJWEjxpHJzboK5KME9LT+FaSEDWOlHO9DrMdFQSRg1GcACYrcV8tsgQwRD538aJum6npaRc8rCdCClRLDd0gwYFNwUyU914XFAKzFyFPb2EJPqXwIUSLZ8ZWwe337HoPx8CmpCcxKYzxvGr/LwCQzZw==";
  const RESPONSE_SIGNATURE: &str = "XAr2mZNI7ymbFQfVQn7Y0xX7nDd4wGigd39XppqePQK9Nol992RxJoMh6rPDzJW0eVFRwUVuoHvfKadwpHbPAUPx8+WHs07fO0BsfL83NZDrY/uWyfvF/Oyyj2oF4EsnLS3PPn5pTqqAooxN+uMtgmsoNjY6ozCU0qZXXyu8Or8bN1GiMOyIOdZq/Tb+P7M+s4FNAnZxD2OsqZrYqv4VsWoqDctsFB5UOHMRzGVKHOU1hqGH4Akk61FWGFs4TljBimkHpx1aDapetScPJEwOfE9NynyNeP1HRBU9Ftq7JugzsxT6/ouOQN/3A3mpt8q7AtM68K4VqH6enzT5dynROw==";
  const CERT_SN: &str = "b09baa7d1d5b198c713b230c5a6ec8e7";

  fn signer() -> RsaSigner {
    RsaSigner::from_pem(APP_PRIVATE).unwrap()
  }

  #[test]
  fn post_with_cert_matches_reference() {
    let body = r#"{"out_trade_no":"ORDER_1","subject":"测试商品","total_amount":"0.01"}"#;
    let auth = Authorization::new(
      "2021000000000001",
      "POST",
      "/v3/alipay/trade/precreate",
      body,
      "1700000000000",
      "0123456789abcdef0123456789abcdef",
    )
    .app_cert_sn(Some(CERT_SN));
    assert_eq!(
      auth.auth_string(),
      "app_id=2021000000000001,app_cert_sn=b09baa7d1d5b198c713b230c5a6ec8e7,nonce=0123456789abcdef0123456789abcdef,timestamp=1700000000000"
    );
    assert_eq!(
      auth.sign_content(),
      format!(
        "app_id=2021000000000001,app_cert_sn=b09baa7d1d5b198c713b230c5a6ec8e7,nonce=0123456789abcdef0123456789abcdef,timestamp=1700000000000\nPOST\n/v3/alipay/trade/precreate\n{body}\n"
      )
    );
    let header = authorization_header(&signer(), &auth).unwrap();
    assert_eq!(
      header,
      format!(
        "ALIPAY-SHA256withRSA {},sign={POST_CERT_SIGNATURE}",
        auth.auth_string()
      )
    );
  }

  #[test]
  fn get_with_query_matches_reference() {
    let auth = Authorization::new(
      "2021000000000001",
      "GET",
      "/v3/alipay/trade/order/settle/query?out_request_no=SETTLE_001&trade_no=2024010122010",
      "",
      "1700000000000",
      "abcdefghijklmnopqrstuvwxyz012345",
    )
    .app_cert_sn(Some(CERT_SN));
    let header = authorization_header(&signer(), &auth).unwrap();
    assert_eq!(
      header,
      format!(
        "ALIPAY-SHA256withRSA {},sign={GET_CERT_SIGNATURE}",
        auth.auth_string()
      )
    );
  }

  #[test]
  fn post_with_app_auth_token_matches_reference() {
    let auth = Authorization::new(
      "2021000000000001",
      "POST",
      "/v3/alipay/trade/query",
      r#"{"out_trade_no":"ORDER_1"}"#,
      "1700000000000",
      "0123456789abcdef0123456789abcdef",
    )
    .app_cert_sn(Some(CERT_SN))
    .app_auth_token(Some("202212BB_D64b2be8afd4b6c8468cf585bd05E50"));
    let header = authorization_header(&signer(), &auth).unwrap();
    assert_eq!(
      header,
      format!(
        "ALIPAY-SHA256withRSA {},sign={POST_TOKEN_SIGNATURE}",
        auth.auth_string()
      )
    );
  }

  #[test]
  fn post_without_cert_omits_cert_sn() {
    let auth = Authorization::new(
      "2021000000000001",
      "POST",
      "/v3/alipay/trade/query",
      r#"{"out_trade_no":"ORDER_2","total_amount":"12.34","subject":"无证书模式"}"#,
      "1700000000000",
      "abcdefghijklmnopqrstuvwxyz012345",
    );
    assert_eq!(
      auth.auth_string(),
      "app_id=2021000000000001,nonce=abcdefghijklmnopqrstuvwxyz012345,timestamp=1700000000000"
    );
    let header = authorization_header(&signer(), &auth).unwrap();
    assert_eq!(
      header,
      format!(
        "ALIPAY-SHA256withRSA {},sign={POST_NO_CERT_SIGNATURE}",
        auth.auth_string()
      )
    );
  }

  #[test]
  fn response_verification_matches_reference() {
    let body = r#"{"out_trade_no":"ORDER_1","qr_code":"https://qr.alipay.com/bax0001"}"#;
    assert_eq!(
      response_sign_content("1700000000000", "nonce123", body),
      format!("1700000000000\nnonce123\n{body}\n")
    );
    let verifier = RsaVerifier::from_pem(ALIPAY_PUBLIC).unwrap();
    verify_response(&verifier, "1700000000000", "nonce123", body, RESPONSE_SIGNATURE).unwrap();
    // Tampered body must fail.
    let tampered = body.replace("bax0001", "bax0002");
    assert!(
      verify_response(
        &verifier,
        "1700000000000",
        "nonce123",
        &tampered,
        RESPONSE_SIGNATURE
      )
      .is_err()
    );
    // Missing headers must fail.
    assert!(verify_response(&verifier, "", "nonce123", body, RESPONSE_SIGNATURE).is_err());
  }
}
