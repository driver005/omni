use crypto::PublicKey;

/// Identifier for a message key retained after an out-of-order or ratchet-boundary skip.
///
/// Ordering is by ratchet public key and then message number, so the oldest entries are the
/// first to be evicted when [`crate::StoredSession`] reaches its skipped-key cap.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct SkippedMessageKey {
    ratchet_key: [u8; 32],
    counter: u64,
}

impl SkippedMessageKey {
    /// Creates the identifier for one message on the chain of `ratchet_key`.
    #[must_use]
    pub fn new(ratchet_key: &PublicKey, counter: u64) -> Self {
        Self {
            ratchet_key: *ratchet_key.as_bytes(),
            counter,
        }
    }

    /// Returns the ratchet public key bytes that produced this chain.
    #[must_use]
    pub fn ratchet_key(&self) -> [u8; 32] {
        self.ratchet_key
    }

    /// Returns the message number within that chain.
    #[must_use]
    pub fn counter(&self) -> u64 {
        self.counter
    }
}

#[cfg(test)]
mod tests {
    use super::SkippedMessageKey;
    use crypto::PublicKey;

    #[test]
    fn orders_by_ratchet_then_counter() {
        let first = SkippedMessageKey::new(&PublicKey::new([1_u8; 32]), 9);
        let second = SkippedMessageKey::new(&PublicKey::new([1_u8; 32]), 10);
        let other_chain = SkippedMessageKey::new(&PublicKey::new([2_u8; 32]), 0);
        assert!(first < second);
        assert!(second < other_chain);
        assert_eq!(first.counter(), 9);
        assert_eq!(first.ratchet_key(), [1_u8; 32]);
    }
}
