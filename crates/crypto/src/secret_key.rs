use errors::AppError;
use rand::RngCore;
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use utils::{Base64Codec, HexCodec};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// A 32-byte symmetric secret whose memory is wiped when dropped.
#[derive(Clone, Zeroize, ZeroizeOnDrop, Serialize, Deserialize)]
pub struct SecretKey {
    bytes: [u8; 32],
}

impl SecretKey {
    /// Length in bytes of every symmetric key handled by this crate.
    pub const LENGTH: usize = 32;

    /// Wraps raw key material.
    #[must_use]
    pub fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    /// Generates a fresh key from the operating system CSPRNG.
    #[must_use]
    pub fn generate() -> Self {
        let mut bytes = [0_u8; Self::LENGTH];
        OsRng.fill_bytes(&mut bytes);
        Self { bytes }
    }

    /// Parses a key from lowercase or uppercase hex.
    pub fn from_hex(text: &str) -> Result<Self, AppError> {
        let bytes = HexCodec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid key hex: {error}")))?;
        Self::parse(&bytes)
    }

    /// Parses a key from standard base64.
    pub fn from_base64(text: &str) -> Result<Self, AppError> {
        let bytes = Base64Codec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid key base64: {error}")))?;
        Self::parse(&bytes)
    }

    /// Borrows the raw key bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.bytes
    }

    /// Encodes the key as lowercase hex.
    #[must_use]
    pub fn to_hex(&self) -> String {
        HexCodec.encode(&self.bytes)
    }

    /// Encodes the key as standard base64.
    #[must_use]
    pub fn to_base64(&self) -> String {
        Base64Codec.encode(&self.bytes)
    }

    fn parse(bytes: &[u8]) -> Result<Self, AppError> {
        let array: [u8; 32] = bytes.try_into().map_err(|_| {
            AppError::Crypto(format!(
                "expected {} key bytes, got {}",
                Self::LENGTH,
                bytes.len()
            ))
        })?;
        Ok(Self { bytes: array })
    }
}

impl Default for SecretKey {
    fn default() -> Self {
        Self::generate()
    }
}

impl std::fmt::Debug for SecretKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("SecretKey(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::SecretKey;

    #[test]
    fn hex_and_base64_roundtrip() {
        let key = SecretKey::generate();
        assert_eq!(key.to_hex().len(), 64);
        let from_hex = SecretKey::from_hex(&key.to_hex()).expect("hex parses");
        let from_base64 = SecretKey::from_base64(&key.to_base64()).expect("base64 parses");
        assert_eq!(from_hex.as_bytes(), key.as_bytes());
        assert_eq!(from_base64.as_bytes(), key.as_bytes());
    }

    #[test]
    fn rejects_wrong_length() {
        assert!(SecretKey::from_hex("abcd").is_err());
        assert!(SecretKey::from_base64("AAAA").is_err());
        assert!(SecretKey::from_hex("zz".repeat(16).as_str()).is_err());
    }

    #[test]
    fn generated_keys_differ() {
        assert_ne!(
            SecretKey::generate().to_hex(),
            SecretKey::generate().to_hex()
        );
    }
}
