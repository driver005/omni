use crypto::{KeyExchange, PublicKey, SecretKey, Signature};
use errors::AppError;

use crate::identity_key_pair::IdentityKeyPair;
use crate::pre_key_signing::PreKeySigning;
use crate::public_identity::PublicIdentity;

/// A medium-term X25519 prekey signed by the owner's identity key.
pub struct SignedPreKey {
    key_id: String,
    secret: SecretKey,
    public: PublicKey,
    signature: Signature,
}

impl SignedPreKey {
    /// Generates and signs a signed prekey for `identity`.
    #[must_use]
    pub fn generate(identity: &IdentityKeyPair, key_id: impl Into<String>) -> Self {
        let secret = KeyExchange::new().generate();
        let public = KeyExchange::new().public(&secret);
        let signature = PreKeySigning::new().sign(identity, &public);
        Self {
            key_id: key_id.into(),
            secret,
            public,
            signature,
        }
    }

    /// Rebuilds a signed prekey from persisted parts.
    #[must_use]
    pub fn from_parts(
        key_id: impl Into<String>,
        secret: SecretKey,
        public: PublicKey,
        signature: Signature,
    ) -> Self {
        Self {
            key_id: key_id.into(),
            secret,
            public,
            signature,
        }
    }

    /// Returns the key identifier published in the bundle.
    #[must_use]
    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// Returns the X25519 secret half.
    #[must_use]
    pub fn secret(&self) -> &SecretKey {
        &self.secret
    }

    /// Returns the X25519 public half.
    #[must_use]
    pub fn public(&self) -> &PublicKey {
        &self.public
    }

    /// Returns the identity signature over the public half.
    #[must_use]
    pub fn signature(&self) -> &Signature {
        &self.signature
    }

    /// Checks this prekey's signature against the owner identity.
    pub fn verify(&self, identity: &PublicIdentity) -> Result<(), AppError> {
        PreKeySigning::new().verify(identity, &self.public, &self.signature)
    }
}

impl std::fmt::Debug for SignedPreKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SignedPreKey")
            .field("key_id", &self.key_id)
            .field("secret", &"<redacted>")
            .field("public", &self.public)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::SignedPreKey;
    use crate::identity_key_pair::IdentityKeyPair;
    use crypto::Signature;

    #[test]
    fn generated_signature_verifies() {
        let identity = IdentityKeyPair::generate();
        let prekey = SignedPreKey::generate(&identity, "spk-1");
        assert_eq!(prekey.key_id(), "spk-1");
        assert!(prekey.verify(&identity.public()).is_ok());
    }

    #[test]
    fn tampered_signature_is_rejected() {
        let identity = IdentityKeyPair::generate();
        let prekey = SignedPreKey::generate(&identity, "spk-1");
        let forged = SignedPreKey::from_parts(
            "spk-1",
            prekey.secret().clone(),
            *prekey.public(),
            Signature::new([0_u8; 64]),
        );
        assert!(forged.verify(&identity.public()).is_err());
        assert!(
            prekey
                .verify(&IdentityKeyPair::generate().public())
                .is_err()
        );
    }
}
