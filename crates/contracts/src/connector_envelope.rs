use std::collections::BTreeMap;

use errors::{AppError, ErrorKind};
use serde::{Deserialize, Serialize};

/// Plaintext routing wrapper stored as one opaque task input.
///
/// The server never parses this string: it contains only already-encrypted payloads plus the
/// connector ids the routing layer may choose. Each connector message is a Signal
/// `PreKeyMessage` sealed to that connector worker; the routing message is sealed to the
/// routing worker. No plaintext payment data is present.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectorEnvelope {
    routing_ciphertext: String,
    routing_key_id: String,
    connectors: BTreeMap<String, String>,
}

impl ConnectorEnvelope {
    /// Builds an envelope from a routing message and per-connector messages.
    #[must_use]
    pub fn new(
        routing_ciphertext: impl Into<String>,
        routing_key_id: impl Into<String>,
        connectors: BTreeMap<String, String>,
    ) -> Self {
        Self {
            routing_ciphertext: routing_ciphertext.into(),
            routing_key_id: routing_key_id.into(),
            connectors,
        }
    }

    /// Ciphertext addressed to the routing worker.
    #[must_use]
    pub fn routing_ciphertext(&self) -> &str {
        &self.routing_ciphertext
    }

    /// Key id the routing message is sealed to.
    #[must_use]
    pub fn routing_key_id(&self) -> &str {
        &self.routing_key_id
    }

    /// One ciphertext per candidate connector id.
    #[must_use]
    pub fn connectors(&self) -> &BTreeMap<String, String> {
        &self.connectors
    }

    /// Ciphertext for one connector, or a not-found error.
    pub fn for_connector(&self, connector_id: &str) -> Result<&str, AppError> {
        self.connectors
            .get(connector_id)
            .map(String::as_str)
            .ok_or_else(|| {
                AppError::request(
                    ErrorKind::Unprocessable,
                    format!("envelope has no ciphertext for connector {connector_id}"),
                )
            })
    }

    /// Serializes for storage in a ciphertext column.
    pub fn encode(&self) -> Result<String, AppError> {
        serde_json::to_string(self).map_err(AppError::from)
    }

    /// Parses an envelope from a stored task input.
    pub fn decode(text: &str) -> Result<Self, AppError> {
        serde_json::from_str(text).map_err(AppError::from)
    }

    /// Rejects empty messages so a misconfigured client fails early.
    pub fn validate(&self) -> Result<(), AppError> {
        if self.routing_ciphertext.is_empty() || self.routing_key_id.is_empty() {
            return Err(AppError::bad_request("routing message is incomplete"));
        }
        if self.connectors.is_empty() || self.connectors.values().any(|message| message.is_empty())
        {
            return Err(AppError::bad_request(
                "envelope requires one ciphertext per connector",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::ConnectorEnvelope;

    fn envelope() -> ConnectorEnvelope {
        let mut connectors = BTreeMap::new();
        connectors.insert("stripe".to_owned(), "stripe-sealed".to_owned());
        connectors.insert("adyen".to_owned(), "adyen-sealed".to_owned());
        ConnectorEnvelope::new("routing-sealed", "router-key", connectors)
    }

    #[test]
    fn roundtrips_and_selects_a_connector() {
        let encoded = envelope().encode().expect("encode");
        let decoded = ConnectorEnvelope::decode(&encoded).expect("decode");
        assert_eq!(
            decoded.for_connector("stripe").expect("stripe"),
            "stripe-sealed"
        );
        assert!(decoded.for_connector("missing").is_err());
        decoded.validate().expect("valid");
    }

    #[test]
    fn rejects_incomplete_envelopes() {
        let envelope = ConnectorEnvelope::new("", "", BTreeMap::new());
        assert!(envelope.validate().is_err());
    }
}
