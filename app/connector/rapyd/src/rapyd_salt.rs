use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

/// Process-local counter that keeps salts unique within a single process.
static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Generates the per-request Rapyd salt.
///
/// Rapyd only requires a unique random-looking token per request. The value mixes the current
/// nanosecond clock, a process-local counter, and the process id, then truncates a SHA-256
/// digest to 128 bits and renders it as lowercase hex.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct RapydSalt;

impl RapydSalt {
    /// Returns 32 lowercase hex characters.
    pub(crate) fn next() -> String {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut hasher = Sha256::new();
        hasher.update(nanos.to_be_bytes());
        hasher.update(counter.to_be_bytes());
        hasher.update(u128::from(std::process::id()).to_be_bytes());
        let digest = hasher.finalize();
        hex::encode(&digest[..16])
    }
}

#[cfg(test)]
mod tests {
    use super::RapydSalt;

    #[test]
    fn salts_are_32_lowercase_hex_characters() {
        let salt = RapydSalt::next();
        assert_eq!(salt.len(), 32);
        assert!(salt.chars().all(|value| value.is_ascii_hexdigit()));
        assert_eq!(salt.to_ascii_lowercase(), salt);
    }

    #[test]
    fn salts_are_unique() {
        let first = RapydSalt::next();
        let second = RapydSalt::next();
        assert_ne!(first, second);
    }
}
