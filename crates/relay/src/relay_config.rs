use errors::AppError;

/// Relay limits and lease defaults.
#[derive(Debug, Clone)]
pub struct RelayConfig {
    max_ciphertext_bytes: usize,
    default_lease_seconds: i64,
    max_claim_batch: usize,
}

impl RelayConfig {
    /// Starts building a config.
    #[must_use]
    pub fn builder() -> crate::RelayConfigBuilder {
        crate::RelayConfigBuilder::new()
    }

    /// Largest accepted ciphertext, in bytes.
    #[must_use]
    pub fn max_ciphertext_bytes(&self) -> usize {
        self.max_ciphertext_bytes
    }

    /// Lease length used by the service when a caller does not override it.
    #[must_use]
    pub fn default_lease_seconds(&self) -> i64 {
        self.default_lease_seconds
    }

    /// Largest batch a single claim may return.
    #[must_use]
    pub fn max_claim_batch(&self) -> usize {
        self.max_claim_batch
    }
}

impl Default for RelayConfig {
    fn default() -> Self {
        Self {
            max_ciphertext_bytes: 256 * 1024,
            default_lease_seconds: 30,
            max_claim_batch: 100,
        }
    }
}

/// Builder for [`RelayConfig`].
#[derive(Debug, Default)]
pub struct RelayConfigBuilder {
    max_ciphertext_bytes: Option<usize>,
    default_lease_seconds: Option<i64>,
    max_claim_batch: Option<usize>,
}

impl RelayConfigBuilder {
    /// Starts with defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the ciphertext size ceiling.
    #[must_use]
    pub fn max_ciphertext_bytes(mut self, value: usize) -> Self {
        self.max_ciphertext_bytes = Some(value);
        self
    }

    /// Sets the default lease length.
    #[must_use]
    pub fn default_lease_seconds(mut self, value: i64) -> Self {
        self.default_lease_seconds = Some(value);
        self
    }

    /// Sets the maximum claim batch.
    #[must_use]
    pub fn max_claim_batch(mut self, value: usize) -> Self {
        self.max_claim_batch = Some(value);
        self
    }

    /// Builds the config, rejecting a zero size ceiling.
    pub fn build(self) -> Result<RelayConfig, AppError> {
        let defaults = RelayConfig::default();
        let max_ciphertext_bytes = self
            .max_ciphertext_bytes
            .unwrap_or(defaults.max_ciphertext_bytes);
        if max_ciphertext_bytes == 0 {
            return Err(AppError::Configuration(
                "relay max ciphertext size must be positive".to_owned(),
            ));
        }
        Ok(RelayConfig {
            max_ciphertext_bytes,
            default_lease_seconds: self
                .default_lease_seconds
                .unwrap_or(defaults.default_lease_seconds)
                .max(1),
            max_claim_batch: self
                .max_claim_batch
                .unwrap_or(defaults.max_claim_batch)
                .max(1),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::RelayConfig;

    #[test]
    fn defaults_are_sane() {
        let config = RelayConfig::default();

        assert!(config.max_ciphertext_bytes() > 0);
        assert_eq!(config.default_lease_seconds(), 30);
    }

    #[test]
    fn builder_rejects_zero_size() {
        assert!(
            RelayConfig::builder()
                .max_ciphertext_bytes(0)
                .build()
                .is_err()
        );
    }

    #[test]
    fn builder_overrides_values() {
        let config = RelayConfig::builder()
            .max_ciphertext_bytes(16)
            .default_lease_seconds(5)
            .max_claim_batch(7)
            .build()
            .expect("config builds");

        assert_eq!(config.max_ciphertext_bytes(), 16);
        assert_eq!(config.default_lease_seconds(), 5);
        assert_eq!(config.max_claim_batch(), 7);
    }
}
