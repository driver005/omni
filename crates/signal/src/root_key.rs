use crypto::SecretKey;
use errors::AppError;
use utils::Base64Codec;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// X3DH output: the 32-byte root key both parties feed into their session chains.
#[derive(Clone, Zeroize, ZeroizeOnDrop, serde::Serialize, serde::Deserialize)]
pub struct RootKey {
    bytes: [u8; 32],
}

impl RootKey {
    /// Length in bytes of a root key.
    pub const LENGTH: usize = 32;

    /// Wraps raw root key bytes.
    #[must_use]
    pub fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    /// Borrows the raw root key bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.bytes
    }

    /// Clones the root key into a symmetric secret.
    #[must_use]
    pub fn to_secret_key(&self) -> SecretKey {
        SecretKey::new(self.bytes)
    }

    /// Encodes the root key as standard base64.
    #[must_use]
    pub fn to_base64(&self) -> String {
        Base64Codec.encode(&self.bytes)
    }

    /// Parses a root key from standard base64.
    pub fn from_base64(text: &str) -> Result<Self, AppError> {
        let bytes = Base64Codec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid root key base64: {error}")))?;
        let length = bytes.len();
        let array: [u8; 32] = bytes.try_into().map_err(|_| {
            AppError::Crypto(format!(
                "expected {} root key bytes, got {}",
                Self::LENGTH,
                length
            ))
        })?;
        Ok(Self::new(array))
    }
}

impl std::fmt::Debug for RootKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("RootKey(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::RootKey;

    #[test]
    fn base64_roundtrip() {
        let key = RootKey::new([5_u8; 32]);
        let restored = RootKey::from_base64(&key.to_base64()).expect("base64");
        assert_eq!(restored.as_bytes(), key.as_bytes());
        assert!(RootKey::from_base64("AAAA").is_err());
        assert_eq!(key.to_secret_key().as_bytes(), key.as_bytes());
    }
}
