use errors::AppError;
use utils::{Base64Codec, HexCodec};

/// An Ed25519 verifying (public) key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifyingKey {
    inner: ed25519_dalek::VerifyingKey,
}

impl VerifyingKey {
    /// Length in bytes of an encoded verifying key.
    pub const LENGTH: usize = 32;

    /// Wraps raw verifying key bytes, rejecting points off the curve.
    pub fn from_bytes(bytes: [u8; 32]) -> Result<Self, AppError> {
        let inner = ed25519_dalek::VerifyingKey::from_bytes(&bytes)
            .map_err(|error| AppError::Crypto(format!("invalid Ed25519 public key: {error}")))?;
        Ok(Self { inner })
    }

    /// Parses a verifying key from a byte slice.
    pub fn from_slice(bytes: &[u8]) -> Result<Self, AppError> {
        let array: [u8; 32] = bytes.try_into().map_err(|_| {
            AppError::Crypto(format!(
                "expected {} public key bytes, got {}",
                Self::LENGTH,
                bytes.len()
            ))
        })?;
        Self::from_bytes(array)
    }

    /// Parses a verifying key from hex.
    pub fn from_hex(text: &str) -> Result<Self, AppError> {
        let bytes = HexCodec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid public key hex: {error}")))?;
        Self::from_slice(&bytes)
    }

    /// Parses a verifying key from standard base64.
    pub fn from_base64(text: &str) -> Result<Self, AppError> {
        let bytes = Base64Codec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid public key base64: {error}")))?;
        Self::from_slice(&bytes)
    }

    /// Returns the raw verifying key bytes.
    #[must_use]
    pub fn as_bytes(&self) -> [u8; 32] {
        self.inner.to_bytes()
    }

    /// Encodes the key as lowercase hex.
    #[must_use]
    pub fn to_hex(&self) -> String {
        HexCodec.encode(&self.as_bytes())
    }

    /// Encodes the key as standard base64.
    #[must_use]
    pub fn to_base64(&self) -> String {
        Base64Codec.encode(&self.as_bytes())
    }

    pub(crate) fn inner(&self) -> &ed25519_dalek::VerifyingKey {
        &self.inner
    }
}

impl From<ed25519_dalek::VerifyingKey> for VerifyingKey {
    fn from(value: ed25519_dalek::VerifyingKey) -> Self {
        Self { inner: value }
    }
}

#[cfg(test)]
mod tests {
    use super::VerifyingKey;

    #[test]
    fn encoding_roundtrip() {
        let key = VerifyingKey::from_bytes([11_u8; 32]).expect("valid key");
        assert_eq!(VerifyingKey::from_hex(&key.to_hex()).expect("hex"), key);
        assert_eq!(
            VerifyingKey::from_base64(&key.to_base64()).expect("base64"),
            key
        );
        assert!(VerifyingKey::from_slice(&[0_u8; 3]).is_err());
    }
}
