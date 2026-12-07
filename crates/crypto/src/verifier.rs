use errors::AppError;

use crate::signature::Signature;
use crate::verifying_key::VerifyingKey;

/// Verifies Ed25519 signatures against a fixed public key.
#[derive(Debug, Clone, Copy)]
pub struct Verifier {
    key: VerifyingKey,
}

impl Verifier {
    /// Creates a verifier for `key`.
    #[must_use]
    pub fn new(key: VerifyingKey) -> Self {
        Self { key }
    }

    /// Returns the verifying key in use.
    #[must_use]
    pub fn key(&self) -> VerifyingKey {
        self.key
    }

    /// Verifies `signature` over `message`, rejecting non-canonical signatures.
    pub fn verify(&self, message: &[u8], signature: &Signature) -> Result<(), AppError> {
        self.key
            .inner()
            .verify_strict(message, &(*signature).into())
            .map_err(|_| AppError::Crypto("Ed25519 signature verification failed".to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::Verifier;
    use crate::signature::Signature;
    use crate::signer::Signer;

    #[test]
    fn rejects_malformed_signature() {
        let signer = Signer::generate();
        let verifier = Verifier::new(signer.public());
        assert!(
            verifier
                .verify(b"message", &Signature::new([0xff_u8; 64]))
                .is_err()
        );
    }

    #[test]
    fn exposes_key() {
        let signer = Signer::generate();
        let verifier = Verifier::new(signer.public());
        assert_eq!(verifier.key(), signer.public());
    }
}
