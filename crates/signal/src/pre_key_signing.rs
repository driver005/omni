use crypto::{PublicKey, Signature, Verifier};
use errors::AppError;

use crate::identity_key_pair::IdentityKeyPair;
use crate::public_identity::PublicIdentity;

/// Domain-separated signing and verification of signed prekeys.
#[derive(Debug, Default, Clone, Copy)]
pub struct PreKeySigning;

impl PreKeySigning {
    /// Domain separation tag prefixed to every signed-prekey payload.
    pub const DOMAIN: &'static [u8] = b"omni-signed-prekey-v1";

    /// Creates the helper.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Builds the bytes an identity signs when publishing a signed prekey.
    #[must_use]
    pub fn payload(&self, public: &PublicKey) -> Vec<u8> {
        let mut payload = Vec::with_capacity(Self::DOMAIN.len() + PublicKey::LENGTH);
        payload.extend_from_slice(Self::DOMAIN);
        payload.extend_from_slice(public.as_bytes());
        payload
    }

    /// Signs `public` with the identity signing key.
    #[must_use]
    pub fn sign(&self, identity: &IdentityKeyPair, public: &PublicKey) -> Signature {
        identity.sign(&self.payload(public))
    }

    /// Verifies that `signature` was produced by `identity` over `public`.
    pub fn verify(
        &self,
        identity: &PublicIdentity,
        public: &PublicKey,
        signature: &Signature,
    ) -> Result<(), AppError> {
        Verifier::new(*identity.signing()).verify(&self.payload(public), signature)
    }
}

#[cfg(test)]
mod tests {
    use super::PreKeySigning;
    use crate::identity_key_pair::IdentityKeyPair;
    use crypto::KeyExchange;

    #[test]
    fn accepts_matching_signature() {
        let identity = IdentityKeyPair::generate();
        let public = KeyExchange::new().generate();
        let public = KeyExchange::new().public(&public);
        let signing = PreKeySigning::new();
        let signature = signing.sign(&identity, &public);
        assert!(
            signing
                .verify(&identity.public(), &public, &signature)
                .is_ok()
        );
    }

    #[test]
    fn rejects_other_key_or_signature() {
        let identity = IdentityKeyPair::generate();
        let exchange = KeyExchange::new();
        let first = exchange.generate();
        let second = exchange.generate();
        let public = exchange.public(&first);
        let other = exchange.public(&second);
        let signing = PreKeySigning::new();
        let signature = signing.sign(&identity, &public);
        assert!(
            signing
                .verify(&identity.public(), &other, &signature)
                .is_err()
        );
        assert!(
            signing
                .verify(&IdentityKeyPair::generate().public(), &public, &signature)
                .is_err()
        );
    }
}
