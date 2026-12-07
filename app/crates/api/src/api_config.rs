/// Cross-cutting configuration for the generated REST surface.
#[derive(Debug, Clone)]
pub struct ApiConfig {
    /// Prefix every generated resource route is mounted under.
    pub base_path: String,
    /// Schema fingerprint this build was generated from.
    pub contract_hash: String,
    /// Largest accepted ciphertext, in bytes.
    pub max_ciphertext_bytes: usize,
    /// Largest allowed lease, in seconds.
    pub max_lease_seconds: i64,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            base_path: "/v1".to_owned(),
            contract_hash: String::new(),
            max_ciphertext_bytes: 4 * 1024 * 1024,
            max_lease_seconds: 3600,
        }
    }
}
