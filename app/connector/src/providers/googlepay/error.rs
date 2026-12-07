use crate::core::ConnectorError;
use serde_json::Value;

/// Maps a wallet gateway error body to a normalized [`ConnectorError`].
///
/// The gateway returns `{ "code", "message" }`. That top-level pair becomes the stable error
/// code and message. A body without the pair falls back to the HTTP status. `429` and `5xx`
/// responses stay retryable; every other status is terminal.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct GooglePayError;

impl GooglePayError {
    /// Classifies a provider HTTP response.
    pub(crate) fn from_response(status: u16, body: &Value) -> ConnectorError {
        let retryable = status == 429 || (500..=599).contains(&status);
        let code = body
            .get("code")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| format!("http_{status}"), str::to_owned);
        let message = body
            .get("message")
            .and_then(Value::as_str)
            .map_or_else(|| format!("provider returned HTTP {status}"), str::to_owned);
        ConnectorError::new(code, message, retryable)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::GooglePayError;

    #[test]
    fn maps_top_level_code_and_message() {
        let error = GooglePayError::from_response(
            402,
            &json!({"code": "payment_declined", "message": "Payment was declined."}),
        );

        assert_eq!(error.code(), "payment_declined");
        assert_eq!(error.message(), "Payment was declined.");
        assert!(!error.retryable());
    }

    #[test]
    fn falls_back_to_the_http_status() {
        let error = GooglePayError::from_response(400, &json!({}));
        assert_eq!(error.code(), "http_400");
        assert_eq!(error.message(), "provider returned HTTP 400");
    }

    #[test]
    fn rate_limits_and_server_errors_are_retryable() {
        for status in [429, 500, 502, 503] {
            assert!(GooglePayError::from_response(status, &json!({})).retryable());
        }
    }

    #[test]
    fn client_errors_are_not_retryable() {
        for status in [400, 401, 402, 404, 422] {
            assert!(!GooglePayError::from_response(status, &json!({})).retryable());
        }
    }
}
