use utils::Base64Codec;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// Output of an X25519 key agreement, wiped on drop.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct SharedSecret {
    bytes: [u8; 32],
}

impl SharedSecret {
    /// Length in bytes of every shared secret.
    pub const LENGTH: usize = 32;

    /// Wraps raw secret bytes.
    #[must_use]
    pub fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    /// Borrows the raw secret bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.bytes
    }

    /// Encodes the secret as standard base64, for storage by the owner only.
    #[must_use]
    pub fn to_base64(&self) -> String {
        Base64Codec.encode(&self.bytes)
    }
}

impl std::fmt::Debug for SharedSecret {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("SharedSecret(<redacted>)")
    }
}
