use errors::AppError;
use utils::Base64Codec;

/// AES-256-GCM output: a 96-bit nonce plus authenticated ciphertext.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ciphertext {
    nonce: [u8; 12],
    data: Vec<u8>,
}

impl Ciphertext {
    /// Length in bytes of the GCM nonce.
    pub const NONCE_LENGTH: usize = 12;

    /// Creates a sealed value from its parts.
    #[must_use]
    pub fn new(nonce: [u8; 12], data: Vec<u8>) -> Self {
        Self { nonce, data }
    }

    /// Borrows the nonce.
    #[must_use]
    pub fn nonce(&self) -> &[u8; 12] {
        &self.nonce
    }

    /// Borrows the ciphertext (tag appended by GCM).
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Consumes the value and returns the ciphertext.
    #[must_use]
    pub fn into_data(self) -> Vec<u8> {
        self.data
    }

    /// Packs nonce and ciphertext into a single byte vector.
    #[must_use]
    pub fn to_combined(&self) -> Vec<u8> {
        let mut combined = Vec::with_capacity(Self::NONCE_LENGTH + self.data.len());
        combined.extend_from_slice(&self.nonce);
        combined.extend_from_slice(&self.data);
        combined
    }

    /// Unpacks a vector produced by [`Ciphertext::to_combined`].
    pub fn from_combined(bytes: &[u8]) -> Result<Self, AppError> {
        if bytes.len() < Self::NONCE_LENGTH {
            return Err(AppError::Crypto(format!(
                "ciphertext shorter than {} nonce bytes",
                Self::NONCE_LENGTH
            )));
        }
        let (nonce, data) = bytes.split_at(Self::NONCE_LENGTH);
        let nonce: [u8; 12] = nonce
            .try_into()
            .map_err(|_| AppError::Crypto("invalid AES-GCM nonce".to_owned()))?;
        Ok(Self::new(nonce, data.to_vec()))
    }

    /// Encodes the combined form as standard base64.
    #[must_use]
    pub fn to_base64(&self) -> String {
        Base64Codec.encode(&self.to_combined())
    }

    /// Decodes a combined form from standard base64.
    pub fn from_base64(text: &str) -> Result<Self, AppError> {
        let bytes = Base64Codec
            .decode(text)
            .map_err(|error| AppError::Crypto(format!("invalid ciphertext base64: {error}")))?;
        Self::from_combined(&bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::Ciphertext;

    #[test]
    fn combined_roundtrip() {
        let sealed = Ciphertext::new([3_u8; 12], vec![1, 2, 3, 4]);
        let restored = Ciphertext::from_combined(&sealed.to_combined()).expect("combined");
        assert_eq!(restored, sealed);
        let from_base64 = Ciphertext::from_base64(&sealed.to_base64()).expect("base64");
        assert_eq!(from_base64, sealed);
    }

    #[test]
    fn rejects_short_input() {
        assert!(Ciphertext::from_combined(&[0_u8; 4]).is_err());
    }
}
