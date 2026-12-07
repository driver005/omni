use crypto::SecretKey;
use errors::AppError;

/// 32-byte key used to seal serialized sessions at rest.
#[derive(Clone)]
pub struct StorageKey {
    secret: SecretKey,
}

impl StorageKey {
    /// Length in bytes of a storage key.
    pub const LENGTH: usize = 32;

    /// Generates a fresh storage key from the operating system CSPRNG.
    #[must_use]
    pub fn generate() -> Self {
        Self {
            secret: SecretKey::generate(),
        }
    }

    /// Wraps raw key bytes.
    #[must_use]
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self {
            secret: SecretKey::new(bytes),
        }
    }

    /// Parses a storage key from hex.
    pub fn from_hex(text: &str) -> Result<Self, AppError> {
        Ok(Self {
            secret: SecretKey::from_hex(text)?,
        })
    }

    /// Parses a storage key from standard base64.
    pub fn from_base64(text: &str) -> Result<Self, AppError> {
        Ok(Self {
            secret: SecretKey::from_base64(text)?,
        })
    }

    /// Borrows the underlying symmetric secret.
    #[must_use]
    pub fn secret(&self) -> &SecretKey {
        &self.secret
    }
}

impl std::fmt::Debug for StorageKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("StorageKey(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::StorageKey;

    #[test]
    fn generates_distinct_keys_and_roundtrips() {
        let first = StorageKey::generate();
        let second = StorageKey::generate();
        assert_ne!(first.secret().to_base64(), second.secret().to_base64());
        let parsed = StorageKey::from_base64(&first.secret().to_base64()).expect("base64");
        assert_eq!(parsed.secret().as_bytes(), first.secret().as_bytes());
        assert!(StorageKey::from_hex("abcd").is_err());
        assert!(format!("{first:?}").contains("redacted"));
    }
}
