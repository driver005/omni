use ed25519_dalek::Signer as _;
use errors::AppError;
use rand::rngs::OsRng;
use utils::{Base64Codec, HexCodec};

use crate::signature::Signature;
use crate::verifying_key::VerifyingKey;

/// An Ed25519 signing key.
pub struct Signer {
    key: ed25519_dalek::SigningKey,
}

impl Signer {
    /// Generates a fresh signing key from the operating system CSPRNG.
    #[must_use]
    pub fn generate() -> Self {
        Self {
            key: ed25519_dalek::SigningKey::generate(&mut OsRng),
        }
    }

    /// Wraps 32 raw secret bytes.
    #[must_use]
    pub fn from_secret_bytes(bytes: [u8; 32]) -> Self {
        Self {
            key: ed25519_dalek::SigningKey::from_bytes(&bytes),
        }
    }

    /// Parses a signing key from hex.
    pub fn from_hex(text: &str) -> Result<Self, AppError> {
        let bytes = HexCodec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid signing key hex: {error}")))?;
        Self::parse(&bytes)
    }

    /// Parses a signing key from standard base64.
    pub fn from_base64(text: &str) -> Result<Self, AppError> {
        let bytes = Base64Codec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid signing key base64: {error}")))?;
        Self::parse(&bytes)
    }

    /// Derives the matching verifying key.
    #[must_use]
    pub fn public(&self) -> VerifyingKey {
        VerifyingKey::from(self.key.verifying_key())
    }

    /// Signs `message`.
    #[must_use]
    pub fn sign(&self, message: &[u8]) -> Signature {
        Signature::from(self.key.sign(message))
    }

    /// Returns the secret bytes, for encrypted owner-side storage only.
    #[must_use]
    pub fn secret_bytes(&self) -> [u8; 32] {
        self.key.to_bytes()
    }

    fn parse(bytes: &[u8]) -> Result<Self, AppError> {
        let array: [u8; 32] = bytes.try_into().map_err(|_| {
            AppError::Crypto(format!("expected 32 signing bytes, got {}", bytes.len()))
        })?;
        Ok(Self::from_secret_bytes(array))
    }
}

impl std::fmt::Debug for Signer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Signer(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::Signer;
    use crate::signature::Signature;
    use crate::verifier::Verifier;

    #[test]
    fn signs_and_verifies() {
        let signer = Signer::generate();
        let verifier = Verifier::new(signer.public());
        let signature = signer.sign(b"attestation");
        assert!(verifier.verify(b"attestation", &signature).is_ok());
        assert!(verifier.verify(b"tampered", &signature).is_err());
    }

    #[test]
    fn secret_bytes_roundtrip() {
        let signer = Signer::generate();
        let restored = Signer::from_secret_bytes(signer.secret_bytes());
        assert_eq!(restored.public(), signer.public());
        let signature =
            Signer::from_hex(&utils::HexCodec.encode(&signer.secret_bytes())).expect("hex signer");
        assert_eq!(signature.public(), signer.public());
    }

    #[test]
    fn other_signature_fails() {
        let signer = Signer::generate();
        let other = Signer::generate();
        let verifier = Verifier::new(signer.public());
        assert!(
            verifier
                .verify(b"attestation", &other.sign(b"attestation"))
                .is_err()
        );
        assert!(
            verifier
                .verify(b"attestation", &Signature::new([0_u8; 64]))
                .is_err()
        );
    }
}
