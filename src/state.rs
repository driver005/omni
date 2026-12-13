use std::sync::Arc;

use sea_orm::DatabaseConnection;

use crate::config::Config;

/// Shared request state.
#[derive(Clone)]
pub struct AppState {
    database: DatabaseConnection,
    config: Arc<Config>,
}

impl AppState {
    /// Builds the state once at boot.
    #[must_use]
    pub fn new(database: DatabaseConnection, config: Config) -> Self {
        Self {
            database,
            config: Arc::new(config),
        }
    }

    /// Storage handle.
    #[must_use]
    pub fn database(&self) -> &DatabaseConnection {
        &self.database
    }

    /// Loaded configuration.
    #[must_use]
    pub fn config(&self) -> &Config {
        &self.config
    }
}
