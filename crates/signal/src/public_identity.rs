use crypto::{PublicKey, VerifyingKey};
use errors::AppError;
use utils::Base64Codec;

/// Public half of an identity: an X25519 DH key plus an Ed25519 signing key.
///
/// The wire form is `base64(x25519_public || ed25519_public)`, 64 bytes total, so a
/// contact only ever needs this single string to run X3DH and check signatures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicIdentity {
    dh: PublicKey,
    signing: VerifyingKey,
}

impl PublicIdentity {
    /// Length in bytes of the encoded form.
    pub const LENGTH: usize = 64;

    /// Combines both public halves.
    #[must_use]
    pub fn new(dh: PublicKey, signing: VerifyingKey) -> Self {
        Self { dh, signing }
    }

    /// Returns the X25519 key used for Diffie-Hellman.
    #[must_use]
    pub fn dh(&self) -> &PublicKey {
        &self.dh
    }

    /// Returns the Ed25519 key used to check signatures.
    #[must_use]
    pub fn signing(&self) -> &VerifyingKey {
        &self.signing
    }

    /// Encodes both halves as one standard-base64 string.
    #[must_use]
    pub fn encode(&self) -> String {
        let mut bytes = [0_u8; Self::LENGTH];
        bytes[..32].copy_from_slice(self.dh.as_bytes());
        bytes[32..].copy_from_slice(&self.signing.as_bytes());
        Base64Codec.encode(&bytes)
    }

    /// Decodes a string produced by [`PublicIdentity::encode`].
    pub fn decode(text: &str) -> Result<Self, AppError> {
        let bytes = Base64Codec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid identity base64: {error}")))?;
        Self::from_slice(&bytes)
    }

    /// Decodes from raw bytes.
    pub fn from_slice(bytes: &[u8]) -> Result<Self, AppError> {
        if bytes.len() != Self::LENGTH {
            return Err(AppError::Crypto(format!(
                "expected {} identity bytes, got {}",
                Self::LENGTH,
                bytes.len()
            )));
        }
        let mut dh = [0_u8; 32];
        let mut signing = [0_u8; 32];
        dh.copy_from_slice(&bytes[..32]);
        signing.copy_from_slice(&bytes[32..]);
        Ok(Self::new(
            PublicKey::new(dh),
            VerifyingKey::from_bytes(signing)?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::PublicIdentity;
    use crypto::{PublicKey, Signer};

    #[test]
    fn encoding_roundtrip() {
        let identity = PublicIdentity::new(PublicKey::new([1_u8; 32]), Signer::generate().public());
        let decoded = PublicIdentity::decode(&identity.encode()).expect("decode");
        assert_eq!(decoded, identity);
        assert!(PublicIdentity::decode("AAAA").is_err());
    }
}
