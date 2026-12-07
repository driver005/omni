use crate::core::ConnectorError;
use serde_json::Value;

/// Maps Braintree error bodies to [`ConnectorError`].
///
/// Braintree returns `{ "message", "code" }`. The code becomes the stable identifier and the
/// message is preserved for the worker log. `429` and `5xx` are retryable.
#[derive(Debug, Default, Clone, Copy)]
pub struct BraintreeErrorMapper;

impl BraintreeErrorMapper {
    /// Classifies a non-2xx Braintree response.
    #[must_use]
    pub fn map(status: u16, body: &Value) -> ConnectorError {
        let retryable = status == 429 || (500..=599).contains(&status);
        let code = body
            .get("code")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| format!("http_{status}"), str::to_owned);
        let message = body
            .get("message")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(
                || format!("Braintree returned HTTP {status}"),
                str::to_owned,
            );
        ConnectorError::new(code, message, retryable)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::BraintreeErrorMapper;

    #[test]
    fn maps_braintree_error_fields() {
        let error = BraintreeErrorMapper::map(
            422,
            &json!({"code": "2001", "message": "Transaction declined"}),
        );
        assert_eq!(error.code(), "2001");
        assert_eq!(error.message(), "Transaction declined");
        assert!(!error.retryable());
    }

    #[test]
    fn falls_back_to_the_http_status() {
        let error = BraintreeErrorMapper::map(502, &json!({}));
        assert_eq!(error.code(), "http_502");
        assert!(error.retryable());
    }

    #[test]
    fn retryability_follows_status() {
        assert!(BraintreeErrorMapper::map(429, &json!({})).retryable());
        assert!(BraintreeErrorMapper::map(500, &json!({})).retryable());
        assert!(!BraintreeErrorMapper::map(401, &json!({})).retryable());
    }
}
