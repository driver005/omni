use serde::{Deserialize, Serialize};

/// Signal session policy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalSettings {
    /// Hours before a signed prekey should be rotated.
    pub prekey_rotation_hours: u64,
    /// Maximum number of skipped message keys kept per session.
    pub max_skipped_keys: usize,
    /// Maximum accepted ciphertext size in bytes.
    pub max_ciphertext_bytes: usize,
}

impl Default for SignalSettings {
    fn default() -> Self {
        Self {
            prekey_rotation_hours: 72,
            max_skipped_keys: 1000,
            max_ciphertext_bytes: 4 * 1024 * 1024,
        }
    }
}
