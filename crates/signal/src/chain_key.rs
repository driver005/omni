use errors::AppError;

use crate::key_schedule::KeySchedule;
use crate::message_key::MessageKey;

/// A per-direction symmetric chain key. Advancing it yields one message key per message.
#[derive(Clone, zeroize::Zeroize, zeroize::ZeroizeOnDrop, serde::Serialize, serde::Deserialize)]
pub struct ChainKey {
    bytes: [u8; 32],
}

impl ChainKey {
    /// Length in bytes of a chain key.
    pub const LENGTH: usize = 32;

    /// Wraps raw chain key bytes.
    #[must_use]
    pub fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    /// Borrows the raw chain key bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.bytes
    }

    /// Derives the message key for the current step and the next chain key.
    ///
    /// Delegates to [`KeySchedule::kdf_ck`], which uses HMAC-SHA256 with distinct domain
    /// labels so the message key and next chain key are independent.
    pub fn advance(&self) -> Result<(MessageKey, Self), AppError> {
        let (next, message) = KeySchedule::new().kdf_ck(self)?;
        Ok((message, next))
    }
}

impl std::fmt::Debug for ChainKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("ChainKey(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::ChainKey;
    use crypto::Mac;

    #[test]
    fn advance_is_deterministic_and_one_way() {
        let chain = ChainKey::new([7_u8; 32]);
        let (message, next) = chain.advance().expect("advance");
        let (message_again, next_again) = chain.advance().expect("advance again");
        assert_eq!(message.as_bytes(), message_again.as_bytes());
        assert_eq!(next.as_bytes(), next_again.as_bytes());
        assert_ne!(next.as_bytes(), chain.as_bytes());
        assert_ne!(message.as_bytes(), next.as_bytes());
    }

    #[test]
    fn steps_diverge() {
        let chain = ChainKey::new([8_u8; 32]);
        let (first, next) = chain.advance().expect("first");
        let (second, _) = next.advance().expect("second");
        assert_ne!(first.as_bytes(), second.as_bytes());
    }

    #[test]
    fn advance_uses_hmac_labels() {
        let chain = ChainKey::new([2_u8; 32]);
        let mac = Mac::new(&crypto::SecretKey::new([2_u8; 32])).expect("mac");
        let (message, next) = chain.advance().expect("advance");
        assert_eq!(
            next.as_bytes(),
            &mac.sign_raw(&[0x01]).expect("chain label")
        );
        assert_eq!(
            message.as_bytes(),
            &mac.sign_raw(&[0x02]).expect("message label")
        );
    }
}
