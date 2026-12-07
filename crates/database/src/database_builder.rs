use std::time::Duration;

use errors::AppError;
use sea_orm::ConnectOptions;

use crate::database::Database;
use crate::sea_error_map::SeaErrorMap;

/// Entry point for constructing a [`Database`].
///
/// The connection is created lazily, so [`DatabaseBuilder::build`] is synchronous and does
/// not need a live server; call [`Database::connect`] to verify reachability at boot.
#[derive(Debug, Clone)]
pub struct DatabaseBuilder {
    url: String,
    max_connections: u32,
    min_connections: u32,
    acquire_timeout: Duration,
}

impl DatabaseBuilder {
    /// Starts a builder for `url` with the standard pool limits.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            max_connections: 16,
            min_connections: 1,
            acquire_timeout: Duration::from_secs(10),
        }
    }

    /// Replaces the connection string.
    #[must_use]
    pub fn with_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    /// Sets the upper bound on pooled connections.
    #[must_use]
    pub fn with_max_connections(mut self, value: u32) -> Self {
        self.max_connections = value;
        self
    }

    /// Sets the lower bound on pooled connections.
    #[must_use]
    pub fn with_min_connections(mut self, value: u32) -> Self {
        self.min_connections = value;
        self
    }

    /// Sets how long to wait for a connection before failing.
    #[must_use]
    pub fn with_acquire_timeout(mut self, value: Duration) -> Self {
        self.acquire_timeout = value;
        self
    }

    /// Configured connection string.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Configured upper bound.
    #[must_use]
    pub fn max_connections(&self) -> u32 {
        self.max_connections
    }

    /// Configured lower bound.
    #[must_use]
    pub fn min_connections(&self) -> u32 {
        self.min_connections
    }

    /// Configured acquire timeout.
    #[must_use]
    pub fn acquire_timeout(&self) -> Duration {
        self.acquire_timeout
    }

    /// Builds the handle. Fails only on invalid configuration or an unparsable URL.
    pub fn build(self) -> Result<Database, AppError> {
        if self.url.trim().is_empty() {
            return Err(AppError::Configuration(
                "database url is required".to_owned(),
            ));
        }
        if self.min_connections > self.max_connections {
            return Err(AppError::Configuration(
                "min_connections exceeds max_connections".to_owned(),
            ));
        }
        let mut options = ConnectOptions::new(self.url);
        options
            .max_connections(self.max_connections)
            .min_connections(self.min_connections)
            .acquire_timeout(self.acquire_timeout)
            .connect_lazy(true);
        // SeaORM has no synchronous lazy constructor. With `connect_lazy(true)` the connect
        // future performs no I/O and is ready on first poll, so one block-on keeps `build`
        // synchronous and offline; failures are URL parsing errors only.
        let connection = futures::executor::block_on(sea_orm::Database::connect(options))
            .map_err(|error| SeaErrorMap.map(error))?;
        Ok(Database::new(connection))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use errors::AppError;

    use super::DatabaseBuilder;

    #[test]
    fn fluent_setters_expose_their_values() {
        let builder = DatabaseBuilder::new("postgres://user@localhost/omni")
            .with_max_connections(4)
            .with_min_connections(2)
            .with_acquire_timeout(Duration::from_secs(3));
        assert_eq!(builder.max_connections(), 4);
        assert_eq!(builder.min_connections(), 2);
        assert_eq!(builder.acquire_timeout(), Duration::from_secs(3));
        assert_eq!(builder.url(), "postgres://user@localhost/omni");
    }

    #[test]
    fn empty_url_is_a_configuration_error() {
        let error = DatabaseBuilder::new("  ").build().expect_err("must fail");
        assert!(matches!(error, AppError::Configuration(_)));
    }

    #[test]
    fn invalid_url_is_rejected_without_connecting() {
        let error = DatabaseBuilder::new("not a url")
            .build()
            .expect_err("must fail");
        assert!(matches!(error, AppError::Storage(_)));
    }

    #[test]
    fn min_above_max_is_rejected() {
        let error = DatabaseBuilder::new("postgres://user@localhost/omni")
            .with_max_connections(1)
            .with_min_connections(4)
            .build()
            .expect_err("must fail");
        assert!(matches!(error, AppError::Configuration(_)));
    }
}
