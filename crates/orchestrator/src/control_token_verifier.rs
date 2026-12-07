use contracts::ControlToken;
use errors::AppError;
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Verifies and signs the plaintext control metadata a worker returns.
///
/// The shared secret is deployment-wide. Verification is done with HMAC-SHA256 over the
/// canonical JSON of the token without its `mac` field, compared in constant time.
#[derive(Clone)]
pub struct ControlTokenVerifier {
    key: Vec<u8>,
}

impl ControlTokenVerifier {
    /// Creates a verifier. The secret must be at least 16 bytes.
    pub fn new(secret: impl AsRef<[u8]>) -> Result<Self, AppError> {
        let key = secret.as_ref().to_vec();
        if key.len() < 16 {
            return Err(AppError::Configuration(
                "control token secret must be at least 16 bytes".to_owned(),
            ));
        }
        Ok(Self { key })
    }

    /// Signs a token in place, overwriting its `mac`.
    pub fn sign(&self, token: &mut ControlToken) -> Result<(), AppError> {
        let payload = token.signing_payload()?;
        let mut mac = self.mac()?;
        mac.update(&payload);
        token.mac = hex::encode(mac.finalize().into_bytes());
        Ok(())
    }

    /// Verifies the token's `mac`, including its structural shape.
    pub fn verify(&self, token: &ControlToken) -> Result<(), AppError> {
        token.validate_shape()?;
        let payload = token.signing_payload()?;
        let supplied = hex::decode(&token.mac)
            .map_err(|_| AppError::unauthorized("control token mac is not valid hex"))?;
        let mut mac = self.mac()?;
        mac.update(&payload);
        mac.verify_slice(&supplied)
            .map_err(|_| AppError::unauthorized("control token signature mismatch"))
    }

    /// Signs a token and returns a copy.
    pub fn signed(&self, token: &ControlToken) -> Result<ControlToken, AppError> {
        let mut copy = token.clone();
        copy.mac.clear();
        self.sign(&mut copy)?;
        Ok(copy)
    }

    fn mac(&self) -> Result<Hmac<Sha256>, AppError> {
        Hmac::<Sha256>::new_from_slice(&self.key)
            .map_err(|_| AppError::internal("control token key is unusable"))
    }
}

#[cfg(test)]
mod tests {
    use contracts::ControlToken;

    use super::ControlTokenVerifier;

    fn token() -> ControlToken {
        ControlToken {
            branch_id: Some(2),
            branch_count: Some(3),
            continue_loop: Some(true),
            error_code: None,
            mac: String::new(),
        }
    }

    #[test]
    fn sign_then_verify_round_trips() {
        let verifier = ControlTokenVerifier::new("a-very-secret-key-123").expect("verifier");
        let signed = verifier.signed(&token()).expect("sign");

        assert!(verifier.verify(&signed).is_ok());
    }

    #[test]
    fn tampered_branch_is_rejected() {
        let verifier = ControlTokenVerifier::new("a-very-secret-key-123").expect("verifier");
        let mut signed = verifier.signed(&token()).expect("sign");
        signed.branch_id = Some(0);

        assert!(verifier.verify(&signed).is_err());
    }

    #[test]
    fn wrong_secret_is_rejected() {
        let signer = ControlTokenVerifier::new("a-very-secret-key-123").expect("verifier");
        let other = ControlTokenVerifier::new("another-secret-key-456").expect("verifier");
        let signed = signer.signed(&token()).expect("sign");

        assert!(other.verify(&signed).is_err());
    }

    #[test]
    fn short_secret_is_rejected_at_construction() {
        assert!(ControlTokenVerifier::new("short").is_err());
    }
}
