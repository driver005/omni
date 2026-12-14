use std::sync::Arc;

use sea_orm::DatabaseConnection;

use crate::ai::PriceAnalyst;
use crate::config::Config;
use crate::scrape::ScrapeClient;
use crate::upstream::source::ClientSource;

/// Shared request state.
#[derive(Clone)]
pub struct AppState {
    database: DatabaseConnection,
    config: Arc<Config>,
    scraper: Arc<ScrapeClient>,
    analyst: Arc<dyn PriceAnalyst>,
    upstream: Arc<ClientSource>,
}

impl AppState {
    /// Builds the state once at boot.
    #[must_use]
    pub fn new(
        database: DatabaseConnection,
        config: Config,
        scraper: Arc<ScrapeClient>,
        analyst: Arc<dyn PriceAnalyst>,
    ) -> Self {
        let upstream = Arc::new(ClientSource::new(Arc::clone(&scraper)));
        Self {
            database,
            config: Arc::new(config),
            scraper,
            analyst,
            upstream,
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

    /// Scrape client with the configured proxy and rate limit.
    #[must_use]
    pub fn scraper(&self) -> &Arc<ScrapeClient> {
        &self.scraper
    }

    /// Upstream data source; owns the in-process response cache.
    #[must_use]
    pub fn upstream(&self) -> &Arc<ClientSource> {
        &self.upstream
    }

    /// Local AI analyst.
    #[must_use]
    pub fn analyst(&self) -> &Arc<dyn PriceAnalyst> {
        &self.analyst
    }
}
