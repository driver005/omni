use crate::core::ConnectorError;
use serde_json::Value;

/// Maps PayPal error bodies to [`ConnectorError`].
///
/// PayPal returns `{ "name", "message", "details" }`. The name becomes the stable code and the
/// message is preserved for the worker log. `details` is intentionally ignored so request
/// echoes never leave the connector. `429` and `5xx` are retryable.
#[derive(Debug, Default, Clone, Copy)]
pub struct PayPalErrorMapper;

impl PayPalErrorMapper {
    /// Classifies a non-2xx PayPal response.
    #[must_use]
    pub fn map(status: u16, body: &Value) -> ConnectorError {
        let retryable = status == 429 || (500..=599).contains(&status);
        let code = body
            .get("name")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| format!("http_{status}"), str::to_owned);
        let message = body
            .get("message")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| format!("PayPal returned HTTP {status}"), str::to_owned);
        ConnectorError::new(code, message, retryable)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::PayPalErrorMapper;

    #[test]
    fn maps_paypal_error_fields() {
        let error = PayPalErrorMapper::map(
            422,
            &json!({
                "name": "UNPROCESSABLE_ENTITY",
                "message": "The requested action could not be performed.",
                "details": [{"field": "amount"}]
            }),
        );
        assert_eq!(error.code(), "UNPROCESSABLE_ENTITY");
        assert_eq!(
            error.message(),
            "The requested action could not be performed."
        );
        assert!(!error.retryable());
    }

    #[test]
    fn falls_back_to_the_http_status() {
        let error = PayPalErrorMapper::map(500, &json!({}));
        assert_eq!(error.code(), "http_500");
        assert!(error.retryable());
    }

    #[test]
    fn retryability_follows_status() {
        assert!(PayPalErrorMapper::map(429, &json!({})).retryable());
        assert!(PayPalErrorMapper::map(503, &json!({})).retryable());
        assert!(!PayPalErrorMapper::map(400, &json!({})).retryable());
        assert!(!PayPalErrorMapper::map(401, &json!({})).retryable());
    }
}
