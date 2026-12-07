use sha2::{Digest, Sha256};

/// Stable fingerprint of the schema revision a build was generated from.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ContractHash(String);

impl ContractHash {
    /// Computes the hash over ordered schema fragments.
    #[must_use]
    pub fn compute(parts: &[String]) -> Self {
        let mut digest = Sha256::new();
        for part in parts {
            digest.update(part.as_bytes());
            digest.update([0u8]);
        }
        Self(hex::encode(digest.finalize()))
    }

    /// Wraps an already computed hash.
    #[must_use]
    pub fn parse(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// The hex digest.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Constant-time-ish equality for boot checks.
    #[must_use]
    pub fn matches(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
