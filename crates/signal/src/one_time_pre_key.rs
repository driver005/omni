use crypto::{KeyExchange, PublicKey, SecretKey};

/// A single-use X25519 prekey consumed by one X3DH handshake.
pub struct OneTimePreKey {
    key_id: String,
    secret: SecretKey,
    public: PublicKey,
}

impl OneTimePreKey {
    /// Generates a fresh one-time prekey.
    #[must_use]
    pub fn generate(key_id: impl Into<String>) -> Self {
        let secret = KeyExchange::new().generate();
        let public = KeyExchange::new().public(&secret);
        Self {
            key_id: key_id.into(),
            secret,
            public,
        }
    }

    /// Rebuilds a one-time prekey from persisted parts.
    #[must_use]
    pub fn from_parts(key_id: impl Into<String>, secret: SecretKey, public: PublicKey) -> Self {
        Self {
            key_id: key_id.into(),
            secret,
            public,
        }
    }

    /// Returns the key identifier published in the bundle.
    #[must_use]
    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// Returns the X25519 secret half, consumed by the responder.
    #[must_use]
    pub fn secret(&self) -> &SecretKey {
        &self.secret
    }

    /// Returns the X25519 public half published to initiators.
    #[must_use]
    pub fn public(&self) -> &PublicKey {
        &self.public
    }
}

impl std::fmt::Debug for OneTimePreKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OneTimePreKey")
            .field("key_id", &self.key_id)
            .field("secret", &"<redacted>")
            .field("public", &self.public)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::OneTimePreKey;
    use crypto::KeyExchange;

    #[test]
    fn secret_matches_public() {
        let prekey = OneTimePreKey::generate("otpk-1");
        assert_eq!(prekey.key_id(), "otpk-1");
        let derived = KeyExchange::new().public(prekey.secret());
        assert_eq!(&derived, prekey.public());
        assert!(format!("{prekey:?}").contains("redacted"));
    }
}
