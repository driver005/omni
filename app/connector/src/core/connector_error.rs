use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Normalized connector failure.
///
/// The message may include provider text, so callers must not copy it into routing metadata
/// or logs. The stable `code` and `retryable` flag are safe to branch on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectorError {
    /// Stable machine-readable code. Provider codes are passed through.
    pub code: String,
    /// Provider or connector message. Never copy this into control metadata.
    pub message: String,
    /// Whether the caller may retry the same idempotency key.
    pub retryable: bool,
}

impl ConnectorError {
    /// Builds an error with an explicit retry classification.
    #[must_use]
    pub fn new(code: impl Into<String>, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            retryable,
        }
    }

    /// Builds a non-retryable request-validation error.
    #[must_use]
    pub fn invalid_request(message: impl Into<String>) -> Self {
        Self::new("invalid_request", message, false)
    }

    /// Builds a retryable transport error.
    #[must_use]
    pub fn transport(message: impl Into<String>) -> Self {
        Self::new("transport_error", message, true)
    }

    /// Builds the error returned by a trait operation a connector does not implement.
    #[must_use]
    pub fn unsupported(operation: &str) -> Self {
        Self::new(
            "unsupported_operation",
            format!("connector does not support {operation}"),
            false,
        )
    }

    /// Classifies a provider HTTP response.
    ///
    /// Stripe-style `{ "error": { "code", "message", "type" } }` bodies become the stable
    /// provider code and message. Anything else falls back to the HTTP status. `429` and
    /// `5xx` are retryable; other statuses are not.
    #[must_use]
    pub fn from_provider_response(status: u16, body: &Value) -> Self {
        let retryable = status == 429 || (500..=599).contains(&status);
        let error = body.get("error");
        let code = error
            .and_then(|value| value.get("code"))
            .and_then(Value::as_str)
            .or_else(|| {
                error
                    .and_then(|value| value.get("type"))
                    .and_then(Value::as_str)
            })
            .map_or_else(|| format!("http_{status}"), str::to_owned);
        let message = error
            .and_then(|value| value.get("message"))
            .and_then(Value::as_str)
            .map_or_else(|| format!("provider returned HTTP {status}"), str::to_owned);
        Self::new(code, message, retryable)
    }

    /// Stable machine-readable code.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Provider or connector message. Never copy this into control metadata.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Whether the caller may retry the same idempotency key.
    #[must_use]
    pub fn retryable(&self) -> bool {
        self.retryable
    }
}

impl std::fmt::Display for ConnectorError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ConnectorError {}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::core::connector_error::ConnectorError;

    #[test]
    fn maps_stripe_error_fields() {
        let error = ConnectorError::from_provider_response(
            402,
            &json!({"error": {"code": "card_declined", "message": "declined", "type": "card_error"}}),
        );

        assert_eq!(error.code(), "card_declined");
        assert_eq!(error.message(), "declined");
        assert!(!error.retryable());
    }

    #[test]
    fn falls_back_to_error_type() {
        let error = ConnectorError::from_provider_response(
            400,
            &json!({"error": {"type": "invalid_request_error"}}),
        );

        assert_eq!(error.code(), "invalid_request_error");
        assert!(!error.retryable());
    }

    #[test]
    fn rate_limits_and_server_errors_are_retryable() {
        for status in [429, 500, 502, 503] {
            assert!(
                ConnectorError::from_provider_response(status, &json!({})).retryable(),
                "status {status} should be retryable"
            );
        }
    }

    #[test]
    fn client_errors_are_not_retryable() {
        for status in [400, 401, 402, 404, 422] {
            assert!(
                !ConnectorError::from_provider_response(status, &json!({})).retryable(),
                "status {status} should not be retryable"
            );
        }
    }
}
