use crypto::PublicKey;
use errors::AppError;
use serde::{Deserialize, Serialize};
use utils::Base64Codec;

use crate::public_identity::PublicIdentity;

/// First message of a session: the X3DH material plus the ratcheted envelope.
///
/// The server stores and relays this whole string as opaque ciphertext. Only the recipient
/// identity, the ephemeral public key, the session id and the envelope travel; no secret
/// material is serialized.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreKeyMessage {
    session_id: String,
    identity_key: String,
    ephemeral_key: String,
    envelope: String,
}

impl PreKeyMessage {
    /// Builds a prekey message from already encoded parts.
    #[must_use]
    pub fn new(
        session_id: impl Into<String>,
        identity_key: impl Into<String>,
        ephemeral_key: impl Into<String>,
        envelope: impl Into<String>,
    ) -> Self {
        Self {
            session_id: session_id.into(),
            identity_key: identity_key.into(),
            ephemeral_key: ephemeral_key.into(),
            envelope: envelope.into(),
        }
    }

    /// Session identifier the initiator chose.
    #[must_use]
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// Encoded initiator identity (X25519 + Ed25519).
    #[must_use]
    pub fn identity_key(&self) -> &str {
        &self.identity_key
    }

    /// Encoded X3DH ephemeral public key.
    #[must_use]
    pub fn ephemeral_key(&self) -> &str {
        &self.ephemeral_key
    }

    /// The ratcheted envelope carrying the payload.
    #[must_use]
    pub fn envelope(&self) -> &str {
        &self.envelope
    }

    /// Decodes the initiator identity.
    pub fn initiator_identity(&self) -> Result<PublicIdentity, AppError> {
        PublicIdentity::decode(&self.identity_key)
    }

    /// Decodes the X3DH ephemeral public key.
    pub fn ephemeral(&self) -> Result<PublicKey, AppError> {
        PublicKey::from_base64(&self.ephemeral_key)
    }

    /// Serializes to a base64 JSON string suitable for an opaque ciphertext column.
    pub fn encode(&self) -> Result<String, AppError> {
        let bytes = serde_json::to_vec(self).map_err(AppError::from)?;
        Ok(Base64Codec.encode(&bytes))
    }

    /// Parses a string produced by [`Self::encode`].
    pub fn decode(text: &str) -> Result<Self, AppError> {
        let bytes = Base64Codec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid prekey message: {error}")))?;
        serde_json::from_slice(&bytes).map_err(AppError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::PreKeyMessage;

    #[test]
    fn roundtrips_and_exposes_material() {
        let identity = "aWRlbnRpdHk=".to_owned();
        let ephemeral = "ZXBoZW1lcmFs".to_owned();
        let message = PreKeyMessage::new("s-1", &identity, &ephemeral, "ZW52ZWxvcGU=");
        let encoded = message.encode().expect("encode");
        let decoded = PreKeyMessage::decode(&encoded).expect("decode");
        assert_eq!(decoded.session_id(), "s-1");
        assert_eq!(decoded.identity_key(), identity);
        assert_eq!(decoded.ephemeral_key(), ephemeral);
        assert_eq!(decoded.envelope(), "ZW52ZWxvcGU=");
    }

    #[test]
    fn rejects_garbage() {
        assert!(PreKeyMessage::decode("not-base64").is_err());
    }
}
