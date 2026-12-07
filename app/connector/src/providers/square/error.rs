use serde_json::Value;

use crate::core::ConnectorError;

/// Maps a Square error body to a normalized [`ConnectorError`].
///
/// Square returns `{ "errors": [{ "code", "detail", "category" }] }`. The first entry's
/// `code` becomes the stable error code and its `detail` becomes the message. `429` and
/// `5xx` responses stay retryable; every other status is terminal.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct SquareError;

impl SquareError {
    /// Classifies a provider HTTP response.
    pub(crate) fn from_response(status: u16, body: &Value) -> ConnectorError {
        let retryable = status == 429 || (500..=599).contains(&status);
        let first = body
            .get("errors")
            .and_then(Value::as_array)
            .and_then(|errors| errors.first());
        let code = first
            .and_then(|error| error.get("code"))
            .and_then(Value::as_str)
            .or_else(|| {
                first
                    .and_then(|error| error.get("category"))
                    .and_then(Value::as_str)
            })
            .map_or_else(|| format!("http_{status}"), str::to_owned);
        let message = first
            .and_then(|error| error.get("detail"))
            .and_then(Value::as_str)
            .map_or_else(|| format!("provider returned HTTP {status}"), str::to_owned);
        ConnectorError::new(code, message, retryable)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::SquareError;

    #[test]
    fn maps_the_first_square_error_entry() {
        let error = SquareError::from_response(
            402,
            &json!({
                "errors": [
                    {"code": "CARD_DECLINED", "detail": "Card declined.", "category": "PAYMENT_METHOD_ERROR"}
                ]
            }),
        );

        assert_eq!(error.code(), "CARD_DECLINED");
        assert_eq!(error.message(), "Card declined.");
        assert!(!error.retryable());
    }

    #[test]
    fn falls_back_to_category_then_status() {
        let categorized = SquareError::from_response(
            400,
            &json!({"errors": [{"category": "INVALID_REQUEST_ERROR"}]}),
        );
        assert_eq!(categorized.code(), "INVALID_REQUEST_ERROR");

        let bare = SquareError::from_response(400, &json!({}));
        assert_eq!(bare.code(), "http_400");
        assert_eq!(bare.message(), "provider returned HTTP 400");
    }

    #[test]
    fn rate_limits_and_server_errors_are_retryable() {
        for status in [429, 500, 502, 503] {
            assert!(SquareError::from_response(status, &json!({})).retryable());
        }
    }

    #[test]
    fn client_errors_are_not_retryable() {
        for status in [400, 401, 402, 404, 422] {
            assert!(!SquareError::from_response(status, &json!({})).retryable());
        }
    }
}
