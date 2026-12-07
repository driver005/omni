use errors::AppError;
use utils::{Base64Codec, HexCodec};

/// An Ed25519 signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signature {
    inner: ed25519_dalek::Signature,
}

impl Signature {
    /// Length in bytes of an encoded signature.
    pub const LENGTH: usize = 64;

    /// Wraps raw signature bytes.
    #[must_use]
    pub fn new(bytes: [u8; 64]) -> Self {
        Self {
            inner: ed25519_dalek::Signature::from_bytes(&bytes),
        }
    }

    /// Parses a signature from a byte slice.
    pub fn from_slice(bytes: &[u8]) -> Result<Self, AppError> {
        let array: [u8; 64] = bytes.try_into().map_err(|_| {
            AppError::Crypto(format!(
                "expected {} signature bytes, got {}",
                Self::LENGTH,
                bytes.len()
            ))
        })?;
        Ok(Self::new(array))
    }

    /// Parses a signature from hex.
    pub fn from_hex(text: &str) -> Result<Self, AppError> {
        let bytes = HexCodec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid signature hex: {error}")))?;
        Self::from_slice(&bytes)
    }

    /// Parses a signature from standard base64.
    pub fn from_base64(text: &str) -> Result<Self, AppError> {
        let bytes = Base64Codec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid signature base64: {error}")))?;
        Self::from_slice(&bytes)
    }

    /// Returns the raw signature bytes.
    #[must_use]
    pub fn as_bytes(&self) -> [u8; 64] {
        self.inner.to_bytes()
    }

    /// Encodes the signature as lowercase hex.
    #[must_use]
    pub fn to_hex(&self) -> String {
        HexCodec.encode(&self.as_bytes())
    }

    /// Encodes the signature as standard base64.
    #[must_use]
    pub fn to_base64(&self) -> String {
        Base64Codec.encode(&self.as_bytes())
    }
}

impl From<ed25519_dalek::Signature> for Signature {
    fn from(value: ed25519_dalek::Signature) -> Self {
        Self { inner: value }
    }
}

impl From<Signature> for ed25519_dalek::Signature {
    fn from(value: Signature) -> Self {
        value.inner
    }
}

#[cfg(test)]
mod tests {
    use super::Signature;

    #[test]
    fn encoding_roundtrip() {
        let signature = Signature::new([9_u8; 64]);
        assert_eq!(
            Signature::from_hex(&signature.to_hex()).expect("hex"),
            signature
        );
        assert_eq!(
            Signature::from_base64(&signature.to_base64()).expect("base64"),
            signature
        );
        assert!(Signature::from_slice(&[0_u8; 4]).is_err());
    }
}
