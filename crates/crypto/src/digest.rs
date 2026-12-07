use sha2::{Digest as _, Sha256};
use utils::{Base64Codec, HexCodec};

/// SHA-256 hashing.
#[derive(Debug, Default, Clone, Copy)]
pub struct Digest;

impl Digest {
    /// Creates the hasher.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Hashes `bytes` with SHA-256.
    #[must_use]
    pub fn sha256(&self, bytes: &[u8]) -> [u8; 32] {
        Sha256::digest(bytes).into()
    }

    /// Hashes `bytes` and encodes the result as lowercase hex.
    #[must_use]
    pub fn sha256_hex(&self, bytes: &[u8]) -> String {
        HexCodec.encode(&self.sha256(bytes))
    }

    /// Hashes `bytes` and encodes the result as standard base64.
    #[must_use]
    pub fn sha256_base64(&self, bytes: &[u8]) -> String {
        Base64Codec.encode(&self.sha256(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::Digest;

    #[test]
    fn matches_known_vector() {
        let digest = Digest::new();
        assert_eq!(
            digest.sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn base64_encodes_same_digest() {
        let digest = Digest::new();
        assert_eq!(
            digest.sha256_base64(b"abc"),
            "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0="
        );
    }
}
