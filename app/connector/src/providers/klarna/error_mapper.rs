use crate::core::ConnectorError;
use serde_json::Value;

/// Maps Klarna error bodies to [`ConnectorError`].
///
/// Klarna returns `{ "error_code", "error_messages": [...] }`. The first message is preserved
/// for the worker log; additional messages are ignored so request echoes never leave the
/// connector. `429` and `5xx` are retryable.
#[derive(Debug, Default, Clone, Copy)]
pub struct KlarnaErrorMapper;

impl KlarnaErrorMapper {
    /// Classifies a non-2xx Klarna response.
    #[must_use]
    pub fn map(status: u16, body: &Value) -> ConnectorError {
        let retryable = status == 429 || (500..=599).contains(&status);
        let code = body
            .get("error_code")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| format!("http_{status}"), str::to_owned);
        let message = Self::first_message(body)
            .map_or_else(|| format!("Klarna returned HTTP {status}"), str::to_owned);
        ConnectorError::new(code, message, retryable)
    }

    fn first_message(body: &Value) -> Option<&str> {
        body.get("error_messages")
            .and_then(Value::as_array)
            .and_then(|messages| messages.first())
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::KlarnaErrorMapper;

    #[test]
    fn maps_klarna_error_fields() {
        let error = KlarnaErrorMapper::map(
            422,
            &json!({
                "error_code": "BAD_VALUE",
                "error_messages": ["order_amount must be positive"],
            }),
        );

        assert_eq!(error.code(), "BAD_VALUE");
        assert_eq!(error.message(), "order_amount must be positive");
        assert!(!error.retryable());
    }

    #[test]
    fn falls_back_to_the_http_status() {
        let error = KlarnaErrorMapper::map(503, &json!({}));
        assert_eq!(error.code(), "http_503");
        assert!(error.retryable());
    }

    #[test]
    fn retryability_follows_status() {
        assert!(KlarnaErrorMapper::map(429, &json!({})).retryable());
        assert!(KlarnaErrorMapper::map(500, &json!({})).retryable());
        assert!(!KlarnaErrorMapper::map(400, &json!({})).retryable());
        assert!(!KlarnaErrorMapper::map(401, &json!({})).retryable());
    }
}
