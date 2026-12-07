use serde::{Deserialize, Serialize};

use crate::core::connector_error::ConnectorError;

/// Provider-neutral payment operation request.
///
/// The plaintext request travels inside the worker's encrypted task payload. For operations
/// that act on an existing authorization, `payment_method_token` carries the provider
/// reference returned by `authorize`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectorRequest {
    /// Caller-supplied key that makes retries idempotent.
    pub idempotency_key: String,
    /// Amount in the currency's smallest unit.
    pub amount_minor: i64,
    /// ISO-4217 currency code.
    pub currency: String,
    /// Payment method token or, for follow-up operations, the provider reference.
    pub payment_method_token: String,
    /// Opaque provider metadata, forwarded as scalar form fields.
    #[serde(default)]
    pub metadata: serde_json::Value,
}

impl ConnectorRequest {
    /// Builds a request with empty metadata.
    #[must_use]
    pub fn new(
        idempotency_key: impl Into<String>,
        amount_minor: i64,
        currency: impl Into<String>,
        payment_method_token: impl Into<String>,
    ) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            amount_minor,
            currency: currency.into(),
            payment_method_token: payment_method_token.into(),
            metadata: serde_json::Value::Null,
        }
    }

    /// Attaches provider metadata.
    #[must_use]
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = metadata;
        self
    }

    /// Validates the fields every provider operation needs.
    pub fn validate(&self) -> Result<(), ConnectorError> {
        if self.idempotency_key.trim().is_empty() {
            return Err(ConnectorError::invalid_request(
                "idempotency key is required",
            ));
        }
        if self.payment_method_token.trim().is_empty() {
            return Err(ConnectorError::invalid_request(
                "payment method token is required",
            ));
        }
        if self.currency.len() != 3
            || !self
                .currency
                .chars()
                .all(|value| value.is_ascii_alphabetic())
        {
            return Err(ConnectorError::invalid_request(
                "currency must be a three-letter ISO-4217 code",
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for ConnectorRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ConnectorRequest")
            .field("idempotency_key", &self.idempotency_key)
            .field("amount_minor", &self.amount_minor)
            .field("currency", &self.currency)
            .field("payment_method_token", &"<redacted>")
            .field("metadata", &self.metadata)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use crate::core::connector_request::ConnectorRequest;

    #[test]
    fn validates_a_well_formed_request() {
        let request = ConnectorRequest::new("key-1", 1_000, "USD", "pm_123");
        assert!(request.validate().is_ok());
    }

    #[test]
    fn rejects_missing_idempotency_key() {
        let request = ConnectorRequest::new("", 1_000, "USD", "pm_123");
        assert!(request.validate().is_err());
    }

    #[test]
    fn rejects_missing_payment_token() {
        let request = ConnectorRequest::new("key-1", 1_000, "USD", "");
        assert!(request.validate().is_err());
    }

    #[test]
    fn rejects_short_currency() {
        let request = ConnectorRequest::new("key-1", 1_000, "US", "pm_123");
        assert!(request.validate().is_err());
    }

    #[test]
    fn debug_redacts_the_payment_token() {
        let request = ConnectorRequest::new("key-1", 1_000, "USD", "pm_secret_card");
        let rendered = format!("{request:?}");
        assert!(!rendered.contains("pm_secret_card"));
        assert!(rendered.contains("<redacted>"));
    }
}
