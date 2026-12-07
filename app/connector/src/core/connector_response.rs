use serde::{Deserialize, Serialize};

/// Provider-neutral result of a payment operation.
///
/// `raw` is the provider response body. It never contains the connector secret or the
/// payment method token, but callers should still treat it as sensitive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectorResponse {
    /// Provider-side identifier for the intent, refund, or payout.
    pub provider_reference: String,
    /// Provider lifecycle status, for example `requires_capture` or `succeeded`.
    pub status: String,
    /// Provider response body, preserved for downstream reconciliation.
    pub raw: serde_json::Value,
}

impl ConnectorResponse {
    /// Builds a response from already extracted fields.
    #[must_use]
    pub fn new(
        provider_reference: impl Into<String>,
        status: impl Into<String>,
        raw: serde_json::Value,
    ) -> Self {
        Self {
            provider_reference: provider_reference.into(),
            status: status.into(),
            raw,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::core::connector_response::ConnectorResponse;

    #[test]
    fn serializes_without_losing_raw_body() {
        let response =
            ConnectorResponse::new("pi_123", "requires_capture", json!({"id": "pi_123"}));
        let encoded = serde_json::to_string(&response).expect("json");
        let decoded: ConnectorResponse = serde_json::from_str(&encoded).expect("decode");

        assert_eq!(decoded.provider_reference, "pi_123");
        assert_eq!(decoded.status, "requires_capture");
        assert_eq!(decoded.raw["id"], "pi_123");
    }
}
