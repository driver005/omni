use std::fmt;

use errors::AppError;
use serde::{Deserialize, Serialize};

use crate::checks::Checks;

/// Client-supplied key that makes payment mutations replay-safe.
///
/// Valid keys are `8..=128` bytes from `[A-Za-z0-9_-]`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct IdempotencyKey(String);

impl IdempotencyKey {
    /// Validates a raw key.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when the key is too short, too long, or contains characters
    /// outside `[A-Za-z0-9_-]`.
    pub fn new(value: impl Into<String>) -> Result<Self, AppError> {
        let value = value.into();
        Checks::idempotency_key(&value)?;
        Ok(Self(value))
    }

    /// Raw key text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for IdempotencyKey {
    type Error = AppError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<IdempotencyKey> for String {
    fn from(value: IdempotencyKey) -> Self {
        value.0
    }
}

impl fmt::Display for IdempotencyKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::IdempotencyKey;

    #[test]
    fn accepts_minimum_and_maximum_lengths() {
        assert!(IdempotencyKey::new("12345678").is_ok());
        assert!(IdempotencyKey::new("a".repeat(128)).is_ok());
    }

    #[test]
    fn rejects_too_short_and_too_long() {
        assert!(IdempotencyKey::new("1234567").is_err());
        assert!(IdempotencyKey::new("a".repeat(129)).is_err());
    }

    #[test]
    fn rejects_illegal_characters() {
        assert!(IdempotencyKey::new("abc def 123").is_err());
        assert!(IdempotencyKey::new("abc.def.123").is_err());
    }

    #[test]
    fn accepts_underscore_and_dash() {
        assert!(IdempotencyKey::new("order_123-abc").is_ok());
    }

    #[test]
    fn exposes_raw_text_and_display() {
        let key = IdempotencyKey::new("order_123").expect("valid key");
        assert_eq!(key.as_str(), "order_123");
        assert_eq!(key.to_string(), "order_123");
    }

    #[test]
    fn serializes_and_deserializes() {
        let key = IdempotencyKey::new("order_123").expect("valid key");
        let encoded = serde_json::to_string(&key).expect("serialize");
        assert_eq!(encoded, "\"order_123\"");
        let decoded: IdempotencyKey = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, key);
    }

    #[test]
    fn deserialize_rejects_invalid_text() {
        let result = serde_json::from_str::<IdempotencyKey>("\"short\"");
        assert!(result.is_err());
    }
}
