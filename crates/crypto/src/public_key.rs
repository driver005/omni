use errors::AppError;
use serde::{Deserialize, Serialize};
use utils::{Base64Codec, HexCodec};

/// An X25519 public key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicKey {
    inner: x25519_dalek::PublicKey,
}

impl PublicKey {
    /// Length in bytes of an encoded X25519 public key.
    pub const LENGTH: usize = 32;

    /// Wraps raw public key bytes.
    #[must_use]
    pub fn new(bytes: [u8; 32]) -> Self {
        Self {
            inner: x25519_dalek::PublicKey::from(bytes),
        }
    }

    /// Parses a key from lowercase or uppercase hex.
    pub fn from_hex(text: &str) -> Result<Self, AppError> {
        let bytes = HexCodec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid public key hex: {error}")))?;
        Self::parse(&bytes)
    }

    /// Parses a key from standard base64.
    pub fn from_base64(text: &str) -> Result<Self, AppError> {
        let bytes = Base64Codec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid public key base64: {error}")))?;
        Self::parse(&bytes)
    }

    /// Borrows the raw key bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 32] {
        self.inner.as_bytes()
    }

    /// Encodes the key as lowercase hex.
    #[must_use]
    pub fn to_hex(&self) -> String {
        HexCodec.encode(self.as_bytes())
    }

    /// Encodes the key as standard base64.
    #[must_use]
    pub fn to_base64(&self) -> String {
        Base64Codec.encode(self.as_bytes())
    }

    pub(crate) fn inner(&self) -> &x25519_dalek::PublicKey {
        &self.inner
    }

    fn parse(bytes: &[u8]) -> Result<Self, AppError> {
        let array: [u8; 32] = bytes.try_into().map_err(|_| {
            AppError::Crypto(format!(
                "expected {} public key bytes, got {}",
                Self::LENGTH,
                bytes.len()
            ))
        })?;
        Ok(Self::new(array))
    }
}

#[cfg(test)]
mod tests {
    use super::PublicKey;

    #[test]
    fn encoding_roundtrip() {
        let key = PublicKey::new([7_u8; 32]);
        assert_eq!(PublicKey::from_hex(&key.to_hex()).expect("hex"), key);
        assert_eq!(
            PublicKey::from_base64(&key.to_base64()).expect("base64"),
            key
        );
        assert!(PublicKey::from_base64("AA==").is_err());
    }
}
