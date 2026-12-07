use crypto::{KeyExchange, SecretKey, Signature, Signer};

use crate::public_identity::PublicIdentity;

/// A long-term identity: X25519 for X3DH and Ed25519 for authenticated signatures.
pub struct IdentityKeyPair {
    dh: SecretKey,
    signing: Signer,
}

impl IdentityKeyPair {
    /// Generates a fresh identity from the operating system CSPRNG.
    #[must_use]
    pub fn generate() -> Self {
        Self {
            dh: KeyExchange::new().generate(),
            signing: Signer::generate(),
        }
    }

    /// Rebuilds an identity from persisted secrets.
    #[must_use]
    pub fn from_secrets(dh: SecretKey, signing: Signer) -> Self {
        Self { dh, signing }
    }

    /// Returns the X25519 secret used for Diffie-Hellman.
    #[must_use]
    pub fn dh_secret(&self) -> &SecretKey {
        &self.dh
    }

    /// Returns the Ed25519 signer.
    #[must_use]
    pub fn signer(&self) -> &Signer {
        &self.signing
    }

    /// Derives the publishable half of this identity.
    #[must_use]
    pub fn public(&self) -> PublicIdentity {
        PublicIdentity::new(KeyExchange::new().public(&self.dh), self.signing.public())
    }

    /// Signs `message` with the identity signing key.
    #[must_use]
    pub fn sign(&self, message: &[u8]) -> Signature {
        self.signing.sign(message)
    }
}

impl std::fmt::Debug for IdentityKeyPair {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("IdentityKeyPair(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use crypto::Verifier;

    use super::IdentityKeyPair;
    use crate::public_identity::PublicIdentity;

    #[test]
    fn public_identity_verifies_own_signatures() {
        let identity = IdentityKeyPair::generate();
        let signature = identity.sign(b"proof");
        let verifier = Verifier::new(*identity.public().signing());
        assert!(verifier.verify(b"proof", &signature).is_ok());
    }

    #[test]
    fn public_identity_encoding_roundtrip() {
        let identity = IdentityKeyPair::generate();
        let public = identity.public();
        let decoded = PublicIdentity::decode(&public.encode()).expect("decode");
        assert_eq!(decoded, public);
    }

    #[test]
    fn secrets_do_not_leak_through_debug() {
        let identity = IdentityKeyPair::generate();
        assert!(format!("{identity:?}").contains("redacted"));
    }
}
