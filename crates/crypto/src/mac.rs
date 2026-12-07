use errors::AppError;
use hmac::{Hmac, Mac as _};
use sha2::Sha256;
use utils::{Base64Codec, HexCodec};

use crate::secret_key::SecretKey;

/// HMAC-SHA256 authentication.
pub struct Mac {
    inner: Hmac<Sha256>,
}

impl Mac {
    /// Creates an HMAC for `key`.
    pub fn new(key: &SecretKey) -> Result<Self, AppError> {
        let inner = Hmac::<Sha256>::new_from_slice(key.as_bytes())
            .map_err(|_| AppError::Crypto("invalid HMAC key length".to_owned()))?;
        Ok(Self { inner })
    }

    /// Computes the tag over `message` and returns the raw bytes.
    pub fn sign_raw(&self, message: &[u8]) -> Result<[u8; 32], AppError> {
        let mut clone = self.inner.clone();
        clone.update(message);
        Ok(clone.finalize().into_bytes().into())
    }

    /// Computes the tag over `message` and returns lowercase hex.
    pub fn sign(&self, message: &[u8]) -> Result<String, AppError> {
        Ok(HexCodec.encode(&self.sign_raw(message)?))
    }

    /// Computes the tag over `message` and returns standard base64.
    pub fn sign_base64(&self, message: &[u8]) -> Result<String, AppError> {
        Ok(Base64Codec.encode(&self.sign_raw(message)?))
    }

    /// Verifies a hex tag in constant time.
    pub fn verify(&self, message: &[u8], tag_hex: &str) -> Result<(), AppError> {
        let tag = HexCodec
            .decode(tag_hex)
            .map_err(|error| AppError::Crypto(format!("invalid HMAC hex: {error}")))?;
        self.verify_slice(message, &tag)
    }

    /// Verifies a base64 tag in constant time.
    pub fn verify_base64(&self, message: &[u8], tag_base64: &str) -> Result<(), AppError> {
        let tag = Base64Codec
            .decode(tag_base64)
            .map_err(|error| AppError::Crypto(format!("invalid HMAC base64: {error}")))?;
        self.verify_slice(message, &tag)
    }

    fn verify_slice(&self, message: &[u8], tag: &[u8]) -> Result<(), AppError> {
        let mut clone = self.inner.clone();
        clone.update(message);
        clone
            .verify_slice(tag)
            .map_err(|_| AppError::Crypto("HMAC verification failed".to_owned()))
    }
}

impl std::fmt::Debug for Mac {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Mac(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::Mac;
    use crate::secret_key::SecretKey;

    #[test]
    fn signs_and_verifies() {
        let mac = Mac::new(&SecretKey::new([1_u8; 32])).expect("mac");
        let tag = mac.sign(b"payload").expect("sign");
        assert!(mac.verify(b"payload", &tag).is_ok());
        assert_eq!(tag.len(), 64);
        let base64 = mac.sign_base64(b"payload").expect("sign base64");
        assert!(mac.verify_base64(b"payload", &base64).is_ok());
    }

    #[test]
    fn rejects_tampered_message_and_tag() {
        let mac = Mac::new(&SecretKey::new([2_u8; 32])).expect("mac");
        let tag = mac.sign(b"payload").expect("sign");
        assert!(mac.verify(b"payload!", &tag).is_err());
        let mut bytes = utils::HexCodec.decode(&tag).expect("hex");
        bytes[0] ^= 0x01;
        assert!(
            mac.verify(b"payload", &utils::HexCodec.encode(&bytes))
                .is_err()
        );
        assert!(mac.verify(b"payload", "not-hex").is_err());
    }

    #[test]
    fn different_keys_produce_different_tags() {
        let left = Mac::new(&SecretKey::new([3_u8; 32])).expect("mac");
        let right = Mac::new(&SecretKey::new([4_u8; 32])).expect("mac");
        assert_ne!(
            left.sign(b"payload").expect("left"),
            right.sign(b"payload").expect("right")
        );
    }
}
