use serde::{Deserialize, Serialize};

/// HTTP transport settings for the main server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerSettings {
    /// Address to bind, e.g. `0.0.0.0:8080`.
    pub bind: String,
    /// Path to the PEM certificate chain; empty disables TLS.
    pub cert_path: String,
    /// Path to the PEM private key; empty disables TLS.
    pub key_path: String,
    /// Maximum accepted request body in bytes.
    pub max_body_bytes: usize,
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            bind: "0.0.0.0:8080".to_owned(),
            cert_path: String::new(),
            key_path: String::new(),
            max_body_bytes: 8 * 1024 * 1024,
        }
    }
}
