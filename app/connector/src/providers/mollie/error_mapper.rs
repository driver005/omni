use crate::core::ConnectorError;
use serde_json::Value;

/// Maps Mollie error bodies to [`ConnectorError`].
///
/// Mollie returns `{ "status", "title", "detail", "field" }`. The title becomes the stable
/// code and the detail is preserved for the worker log. `field` is intentionally ignored so
/// request echoes never leave the connector. `429` and `5xx` are retryable.
#[derive(Debug, Default, Clone, Copy)]
pub struct MollieErrorMapper;

impl MollieErrorMapper {
    /// Classifies a non-2xx Mollie response.
    #[must_use]
    pub fn map(status: u16, body: &Value) -> ConnectorError {
        let retryable = status == 429 || (500..=599).contains(&status);
        let title = body
            .get("title")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty());
        let detail = body
            .get("detail")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty());
        let code = title.map_or_else(|| format!("http_{status}"), str::to_owned);
        let message = detail
            .or(title)
            .map_or_else(|| format!("Mollie returned HTTP {status}"), str::to_owned);
        ConnectorError::new(code, message, retryable)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::MollieErrorMapper;

    #[test]
    fn maps_mollie_error_fields() {
        let error = MollieErrorMapper::map(
            422,
            &json!({
                "status": 422,
                "title": "Unprocessable Entity",
                "detail": "The amount is invalid.",
                "field": "amount",
            }),
        );

        assert_eq!(error.code(), "Unprocessable Entity");
        assert_eq!(error.message(), "The amount is invalid.");
        assert!(!error.retryable());
    }

    #[test]
    fn falls_back_to_the_http_status() {
        let error = MollieErrorMapper::map(503, &json!({}));
        assert_eq!(error.code(), "http_503");
        assert!(error.retryable());
    }

    #[test]
    fn retryability_follows_status() {
        assert!(MollieErrorMapper::map(429, &json!({})).retryable());
        assert!(MollieErrorMapper::map(500, &json!({})).retryable());
        assert!(!MollieErrorMapper::map(400, &json!({})).retryable());
        assert!(!MollieErrorMapper::map(401, &json!({})).retryable());
    }
}
