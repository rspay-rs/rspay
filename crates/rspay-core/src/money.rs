use std::fmt;
use std::str::FromStr;

use serde::de::{self, Deserialize, Deserializer};
use serde::ser::{Serialize, Serializer};

use crate::error::{Error, Result};

/// A monetary amount stored as an integer number of minor units (cents, 分).
///
/// Serializes to/from a decimal yuan string such as `"0.01"`, matching the
/// wire format used by Alipay. WeChat Pay's integer cents are converted at the
/// API boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Amount(i64);

impl Amount {
  /// Zero amount.
  pub const ZERO: Self = Self(0);

  /// Create an amount from integer cents (分).
  pub const fn from_cents(cents: i64) -> Self {
    Self(cents)
  }

  /// Return the amount in integer cents (分).
  pub const fn cents(self) -> i64 {
    self.0
  }

  /// Parse a decimal yuan string, e.g. `"0.01"`, `"12"`, `"12.5"`.
  ///
  /// At most two fractional digits are accepted; floating point is never used.
  pub fn from_yuan_str(input: &str) -> Result<Self> {
    let s = input.trim();
    if s.is_empty() {
      return Err(Error::invalid_param("amount is empty"));
    }
    if s.starts_with('-') {
      return Err(Error::invalid_param(format!(
        "amount must not be negative: {input}"
      )));
    }
    let s = s.strip_prefix('+').unwrap_or(s);
    let (int_part, frac_part) = match s.split_once('.') {
      Some((int_part, frac_part)) => (int_part, Some(frac_part)),
      None => (s, None),
    };
    if int_part.is_empty() || !int_part.bytes().all(|b| b.is_ascii_digit()) {
      return Err(Error::invalid_param(format!("invalid amount: {input}")));
    }
    let mut cents: i64 = int_part
      .parse::<i64>()
      .map_err(|_| Error::invalid_param(format!("amount out of range: {input}")))?
      .checked_mul(100)
      .ok_or_else(|| Error::invalid_param(format!("amount out of range: {input}")))?;
    if let Some(frac) = frac_part {
      if frac.len() > 2 || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::invalid_param(format!(
          "amount has more than two decimal places: {input}"
        )));
      }
      let mut frac_value: i64 = 0;
      for byte in frac.bytes() {
        frac_value = frac_value * 10 + i64::from(byte - b'0');
      }
      if frac.len() == 1 {
        frac_value *= 10;
      }
      cents = cents
        .checked_add(frac_value)
        .ok_or_else(|| Error::invalid_param(format!("amount out of range: {input}")))?;
    }
    Ok(Self(cents))
  }

  /// Format as a decimal yuan string with exactly two fractional digits, e.g. `"0.01"`.
  pub fn to_yuan_string(self) -> String {
    let abs = self.0.unsigned_abs();
    let sign = if self.0 < 0 { "-" } else { "" };
    format!("{sign}{}.{:02}", abs / 100, abs % 100)
  }

  /// Checked addition.
  pub fn checked_add(self, rhs: Self) -> Option<Self> {
    self.0.checked_add(rhs.0).map(Self)
  }

  /// Checked subtraction.
  pub fn checked_sub(self, rhs: Self) -> Option<Self> {
    self.0.checked_sub(rhs.0).map(Self)
  }
}

impl From<i64> for Amount {
  /// Interpret the integer as cents (分).
  fn from(cents: i64) -> Self {
    Self(cents)
  }
}

impl fmt::Display for Amount {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(&self.to_yuan_string())
  }
}

impl FromStr for Amount {
  type Err = Error;

  fn from_str(s: &str) -> Result<Self> {
    Self::from_yuan_str(s)
  }
}

impl Serialize for Amount {
  fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
    serializer.serialize_str(&self.to_yuan_string())
  }
}

impl<'de> Deserialize<'de> for Amount {
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
    let value = String::deserialize(deserializer)?;
    Self::from_yuan_str(&value).map_err(de::Error::custom)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_and_formats() {
    assert_eq!(Amount::from_yuan_str("0.01").unwrap().cents(), 1);
    assert_eq!(Amount::from_yuan_str("1").unwrap().cents(), 100);
    assert_eq!(Amount::from_yuan_str("1.5").unwrap().cents(), 150);
    assert_eq!(Amount::from_yuan_str("12.34").unwrap().cents(), 1234);
    assert_eq!(Amount::from_cents(1234).to_yuan_string(), "12.34");
    assert_eq!(Amount::from_cents(1).to_yuan_string(), "0.01");
    assert_eq!(Amount::from_cents(0).to_yuan_string(), "0.00");
  }

  #[test]
  fn rejects_bad_input() {
    assert!(Amount::from_yuan_str("").is_err());
    assert!(Amount::from_yuan_str("-1").is_err());
    assert!(Amount::from_yuan_str("1.234").is_err());
    assert!(Amount::from_yuan_str("abc").is_err());
    assert!(Amount::from_yuan_str("1.2.3").is_err());
  }

  #[test]
  fn serde_roundtrip() {
    let amount: Amount = serde_json::from_str("\"0.01\"").unwrap();
    assert_eq!(amount.cents(), 1);
    assert_eq!(serde_json::to_string(&amount).unwrap(), "\"0.01\"");
  }
}
