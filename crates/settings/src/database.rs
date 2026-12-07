use serde::{Deserialize, Serialize};

/// Connection settings for the server control database.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseSettings {
    /// PostgreSQL connection string.
    pub url: String,
    /// Upper bound on pooled connections.
    pub max_connections: u32,
    /// Lower bound on pooled connections.
    pub min_connections: u32,
    /// Seconds to wait for a connection before failing.
    pub acquire_timeout_seconds: u64,
}

impl Default for DatabaseSettings {
    fn default() -> Self {
        Self {
            url: String::new(),
            max_connections: 16,
            min_connections: 1,
            acquire_timeout_seconds: 10,
        }
    }
}
