use zeroize::{Zeroize, ZeroizeOnDrop};

/// A single-use AES key derived from a ratchet chain step.
#[derive(Clone, Zeroize, ZeroizeOnDrop, serde::Serialize, serde::Deserialize)]
pub struct MessageKey {
    bytes: [u8; 32],
}

impl MessageKey {
    /// Length in bytes of a message key.
    pub const LENGTH: usize = 32;

    /// Wraps raw message key bytes.
    #[must_use]
    pub fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    /// Borrows the raw message key bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.bytes
    }
}

impl std::fmt::Debug for MessageKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("MessageKey(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::MessageKey;

    #[test]
    fn exposes_bytes() {
        let key = MessageKey::new([4_u8; 32]);
        assert_eq!(key.as_bytes(), &[4_u8; 32]);
        assert!(format!("{key:?}").contains("redacted"));
    }
}
