use serde_json::Value;

use crate::core::ConnectorError;

/// Maps an SEPA gateway error body to a normalized [`ConnectorError`].
///
/// The gateway returns `{ "code", "message" }`. The `code` becomes the stable error code and
/// the `message` becomes the message. `429` and `5xx` responses stay retryable; every other
/// status is terminal.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct SepaError;

impl SepaError {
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
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| format!("provider returned HTTP {status}"), str::to_owned);
        ConnectorError::new(code, message, retryable)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::SepaError;

    #[test]
    fn maps_gateway_code_and_message() {
        let error = SepaError::from_response(
            402,
            &json!({"code": "insufficient_funds", "message": "Account has insufficient funds."}),
        );

        assert_eq!(error.code(), "insufficient_funds");
        assert_eq!(error.message(), "Account has insufficient funds.");
        assert!(!error.retryable());
    }

    #[test]
    fn falls_back_to_the_http_status() {
        let error = SepaError::from_response(400, &json!({}));
        assert_eq!(error.code(), "http_400");
        assert_eq!(error.message(), "provider returned HTTP 400");
    }

    #[test]
    fn ignores_blank_error_fields() {
        let error = SepaError::from_response(409, &json!({"code": " ", "message": ""}));
        assert_eq!(error.code(), "http_409");
        assert_eq!(error.message(), "provider returned HTTP 409");
    }

    #[test]
    fn rate_limits_and_server_errors_are_retryable() {
        for status in [429, 500, 502, 503] {
            assert!(SepaError::from_response(status, &json!({})).retryable());
        }
    }

    #[test]
    fn client_errors_are_not_retryable() {
        for status in [400, 401, 402, 404, 422] {
            assert!(!SepaError::from_response(status, &json!({})).retryable());
        }
    }
}
