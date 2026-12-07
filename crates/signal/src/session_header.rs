use crypto::PublicKey;
use errors::AppError;

/// Plaintext routing header carried inside every opaque envelope.
///
/// Version 2 headers carry the sender's ratchet public key, the length of the sender's
/// previous sending chain, and the message number within the current chain. Version 1
/// headers (legacy symmetric sessions) have no ratchet fields and decode with `None`/`0`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SessionHeader {
    session_id: String,
    #[serde(default)]
    ratchet_key: Option<String>,
    #[serde(default)]
    previous_chain_length: u64,
    counter: u64,
}

impl SessionHeader {
    /// Creates a ratcheted header.
    #[must_use]
    pub fn new(
        session_id: impl Into<String>,
        ratchet_key: impl Into<String>,
        previous_chain_length: u64,
        counter: u64,
    ) -> Self {
        Self {
            session_id: session_id.into(),
            ratchet_key: Some(ratchet_key.into()),
            previous_chain_length,
            counter,
        }
    }

    /// Creates a legacy version 1 header with no ratchet fields.
    #[must_use]
    pub fn legacy(session_id: impl Into<String>, counter: u64) -> Self {
        Self {
            session_id: session_id.into(),
            ratchet_key: None,
            previous_chain_length: 0,
            counter,
        }
    }

    /// Returns the session identifier.
    #[must_use]
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// Returns the base64 ratchet public key, when present.
    #[must_use]
    pub fn ratchet_key(&self) -> Option<&str> {
        self.ratchet_key.as_deref()
    }

    /// Decodes the ratchet public key, failing for legacy headers.
    pub fn ratchet_public(&self) -> Result<PublicKey, AppError> {
        let text = self.ratchet_key.as_deref().ok_or_else(|| {
            AppError::Crypto("envelope has no ratchet key (legacy version 1)".to_owned())
        })?;
        PublicKey::from_base64(text)
    }

    /// Returns the sender's previous sending chain length.
    #[must_use]
    pub fn previous_chain_length(&self) -> u64 {
        self.previous_chain_length
    }

    /// Returns the message number within the sender's current chain.
    #[must_use]
    pub fn counter(&self) -> u64 {
        self.counter
    }

    /// Serializes the header for use as authenticated associated data.
    pub fn encode(&self) -> Result<String, AppError> {
        serde_json::to_string(self).map_err(AppError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::SessionHeader;
    use crypto::PublicKey;

    #[test]
    fn encodes_deterministically_with_ratchet_fields() {
        let key = PublicKey::new([5_u8; 32]).to_base64();
        let header = SessionHeader::new("session", key, 3, 7);
        assert_eq!(header.session_id(), "session");
        assert_eq!(header.counter(), 7);
        assert_eq!(header.previous_chain_length(), 3);
        assert!(header.ratchet_key().is_some());
        assert_eq!(
            header.ratchet_public().expect("ratchet key"),
            PublicKey::new([5_u8; 32])
        );
        assert_eq!(
            header.encode().expect("encode"),
            header.encode().expect("encode")
        );
    }

    #[test]
    fn legacy_header_decodes_without_ratchet_fields() {
        let json = r#"{"session_id":"s","counter":2}"#;
        let header: SessionHeader = serde_json::from_str(json).expect("legacy json");
        assert_eq!(header.session_id(), "s");
        assert_eq!(header.counter(), 2);
        assert!(header.ratchet_public().is_err());
        assert_eq!(header.previous_chain_length(), 0);
    }
}
