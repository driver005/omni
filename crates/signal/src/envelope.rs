use errors::AppError;
use utils::Base64Codec;

use crate::session_header::SessionHeader;

/// The only wire shape the server sees: an opaque, authenticated message envelope.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Envelope {
    version: u8,
    header: SessionHeader,
    nonce: String,
    ciphertext: String,
}

impl Envelope {
    /// Protocol version emitted by this crate: ratcheted header with a DH public key.
    pub const VERSION: u8 = 2;

    /// Oldest protocol version still parseable (the legacy symmetric envelope).
    pub const MIN_VERSION: u8 = 1;

    /// Length in bytes of the AES-GCM nonce carried by an envelope.
    pub const NONCE_LENGTH: usize = 12;

    /// Creates an envelope from already-encoded parts.
    #[must_use]
    pub fn new(
        version: u8,
        header: SessionHeader,
        nonce: impl Into<String>,
        ciphertext: impl Into<String>,
    ) -> Self {
        Self {
            version,
            header,
            nonce: nonce.into(),
            ciphertext: ciphertext.into(),
        }
    }

    /// Returns the protocol version.
    #[must_use]
    pub fn version(&self) -> u8 {
        self.version
    }

    /// Returns the plaintext routing header.
    #[must_use]
    pub fn header(&self) -> &SessionHeader {
        &self.header
    }

    /// Returns the base64 nonce.
    #[must_use]
    pub fn nonce(&self) -> &str {
        &self.nonce
    }

    /// Returns the base64 ciphertext.
    #[must_use]
    pub fn ciphertext(&self) -> &str {
        &self.ciphertext
    }

    /// Returns whether this envelope carries a ratchet header.
    #[must_use]
    pub fn is_ratcheted(&self) -> bool {
        self.version >= Self::VERSION
    }

    /// Decodes the nonce into its fixed-length form.
    pub fn nonce_bytes(&self) -> Result<[u8; 12], AppError> {
        let bytes = Base64Codec
            .decode(&self.nonce)
            .map_err(|error| AppError::Crypto(format!("invalid envelope nonce: {error}")))?;
        bytes
            .try_into()
            .map_err(|_| AppError::Crypto(format!("expected {} nonce bytes", Self::NONCE_LENGTH)))
    }

    /// Serializes the envelope as a base64 string for transport.
    pub fn encode(&self) -> Result<String, AppError> {
        let bytes = serde_json::to_vec(self)?;
        Ok(Base64Codec.encode(&bytes))
    }

    /// Parses a base64 envelope, rejecting versions outside `MIN_VERSION..=VERSION`.
    pub fn decode(text: &str) -> Result<Self, AppError> {
        let bytes = Base64Codec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid envelope base64: {error}")))?;
        let envelope: Self = serde_json::from_slice(&bytes)
            .map_err(|error| AppError::Crypto(format!("invalid envelope JSON: {error}")))?;
        if envelope.version < Self::MIN_VERSION || envelope.version > Self::VERSION {
            return Err(AppError::Crypto(format!(
                "unsupported envelope version {}",
                envelope.version
            )));
        }
        Ok(envelope)
    }
}

#[cfg(test)]
mod tests {
    use super::Envelope;
    use crate::session_header::SessionHeader;
    use crypto::PublicKey;

    #[test]
    fn encode_decode_roundtrip() {
        let header = SessionHeader::new("s", PublicKey::new([1_u8; 32]).to_base64(), 2, 0);
        let envelope = Envelope::new(2, header, "nonce", "ciphertext");
        let decoded = Envelope::decode(&envelope.encode().expect("encode")).expect("decode");
        assert_eq!(decoded, envelope);
        assert_eq!(decoded.version(), 2);
        assert!(decoded.is_ratcheted());
        assert_eq!(decoded.header().counter(), 0);
        assert_eq!(decoded.header().previous_chain_length(), 2);
    }

    #[test]
    fn accepts_legacy_version_but_flags_it() {
        let envelope = Envelope::new(1, SessionHeader::legacy("s", 0), "nonce", "ciphertext");
        let decoded = Envelope::decode(&envelope.encode().expect("encode")).expect("decode");
        assert_eq!(decoded.version(), 1);
        assert!(!decoded.is_ratcheted());
        assert!(decoded.header().ratchet_public().is_err());
    }

    #[test]
    fn rejects_unknown_versions_and_bad_payloads() {
        let mut bad = Envelope::new(2, SessionHeader::legacy("s", 0), "nonce", "ciphertext");
        bad.version = 9;
        assert!(Envelope::decode(&bad.encode().expect("encode")).is_err());
        bad.version = 0;
        assert!(Envelope::decode(&bad.encode().expect("encode")).is_err());
        assert!(Envelope::decode("not base64!").is_err());
        let envelope = Envelope::new(2, SessionHeader::legacy("s", 0), "AA==", "AA==");
        assert!(envelope.nonce_bytes().is_err());
    }
}
