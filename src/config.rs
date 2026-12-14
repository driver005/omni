use std::time::Duration;

/// Runtime configuration, read once from the environment.
///
/// Every value has a safe default so the binary boots with no configuration; scraping still
/// refuses to run without an egress that can reach the site (`SCRAPER_PROXY`).
#[derive(Debug, Clone)]
pub struct Config {
    bind: String,
    database_url: String,
    proxy: Option<String>,
    free_proxy: bool,
    proxy_sources: Vec<String>,
    requests_per_second: f64,
    user_agent: String,
    impersonate: String,
    max_retries: u32,
    retry_backoff_secs: u64,
    requests_per_exit: u32,
    gateway_failures: u32,
    gateway_pause_secs: u64,
    crawl_interval_seconds: u64,
    ai: AiConfig,
    notifications: NotificationConfig,
    sources: SourceConfig,
}

/// Additional marketplaces and shop connectors.
#[derive(Debug, Clone)]
pub struct SourceConfig {
    ebay_client_id: Option<String>,
    ebay_client_secret: Option<String>,
    ebay_marketplace: String,
    ebay_environment: String,
    amazon_domain: String,
    shopify_stores: Vec<String>,
    shopify_max_pages: u32,
}

impl Default for SourceConfig {
    fn default() -> Self {
        Self {
            ebay_client_id: None,
            ebay_client_secret: None,
            ebay_marketplace: "EBAY_DE".to_owned(),
            ebay_environment: "production".to_owned(),
            amazon_domain: "www.amazon.de".to_owned(),
            shopify_stores: Vec::new(),
            shopify_max_pages: 4,
        }
    }
}

impl SourceConfig {
    /// eBay developer client id, enables the Browse API.
    #[must_use]
    pub fn ebay_client_id(&self) -> Option<&str> {
        self.ebay_client_id.as_deref()
    }

    /// eBay developer client secret.
    #[must_use]
    pub fn ebay_client_secret(&self) -> Option<&str> {
        self.ebay_client_secret.as_deref()
    }

    /// eBay marketplace id, default `EBAY_DE`.
    #[must_use]
    pub fn ebay_marketplace(&self) -> &str {
        &self.ebay_marketplace
    }

    /// eBay environment: `production` (default) or `sandbox`.
    #[must_use]
    pub fn ebay_environment(&self) -> &str {
        &self.ebay_environment
    }

    /// Amazon host, default `www.amazon.de`.
    #[must_use]
    pub fn amazon_domain(&self) -> &str {
        &self.amazon_domain
    }

    /// Shopify domains seeded into the database at boot.
    #[must_use]
    pub fn shopify_stores(&self) -> &[String] {
        &self.shopify_stores
    }

    /// Page cap per Shopify catalog sync (250 products per page).
    #[must_use]
    pub fn shopify_max_pages(&self) -> u32 {
        self.shopify_max_pages
    }
}

/// Local AI settings.
///
/// `provider` selects the backend: `server` talks to any OpenAI-compatible endpoint (Ollama,
/// llama.cpp, LM Studio, vLLM), `cli` shells out to a local agent command, `heuristic` does no
/// network at all.
#[derive(Debug, Clone)]
pub struct AiConfig {
    provider: String,
    base_url: String,
    model: String,
    api_key: Option<String>,
    cli_command: String,
    timeout_seconds: u64,
}

/// Outbound notification settings.
#[derive(Debug, Clone, Default)]
pub struct NotificationConfig {
    ntfy_url: Option<String>,
    telegram_bot_token: Option<String>,
    telegram_chat_id: Option<String>,
}

impl Config {
    /// Reads the configuration from the process environment.
    ///
    /// # Errors
    ///
    /// Returns a configuration error when a numeric variable is malformed.
    pub fn from_env() -> Result<Self, errors::ConfigError> {
        Ok(Self {
            bind: env_or("BIND", "127.0.0.1:8080"),
            database_url: env_or("DATABASE_URL", "sqlite://data/kleinanzeigen.db?mode=rwc"),
            proxy: std::env::var("SCRAPER_PROXY")
                .ok()
                .filter(|value| !value.is_empty()),
            free_proxy: flag("SCRAPER_FREE_PROXY", true),
            proxy_sources: std::env::var("SCRAPER_PROXY_SOURCES")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .map(|value| {
                    value
                        .split(',')
                        .map(|entry| entry.trim().to_owned())
                        .filter(|entry| !entry.is_empty())
                        .collect()
                })
                .unwrap_or_default(),
            requests_per_second: number("SCRAPER_RPS", 1.0)?,
            user_agent: env_or(
                "SCRAPER_USER_AGENT",
                "kleinanzeigen-bot/0.1 (+personal use; contact via app config)",
            ),
            impersonate: env_or("SCRAPER_IMPERSONATE", "chrome"),
            max_retries: number("SCRAPER_MAX_RETRIES", 3.0)? as u32,
            retry_backoff_secs: number("SCRAPER_RETRY_BACKOFF_SECS", 2.0)? as u64,
            requests_per_exit: number("SCRAPER_REQUESTS_PER_EXIT", 300.0)? as u32,
            gateway_failures: number("SCRAPER_GATEWAY_FAILURES", 3.0)? as u32,
            gateway_pause_secs: number("SCRAPER_GATEWAY_PAUSE_SECS", 300.0)? as u64,
            crawl_interval_seconds: number("CRAWL_INTERVAL_SECONDS", 900.0)? as u64,
            ai: AiConfig {
                provider: env_or("AI_PROVIDER", "heuristic"),
                base_url: env_or("AI_BASE_URL", "http://127.0.0.1:11434/v1"),
                model: env_or("AI_MODEL", "qwen2.5:7b"),
                api_key: std::env::var("AI_API_KEY")
                    .ok()
                    .filter(|value| !value.is_empty()),
                cli_command: env_or("AI_CLI", "opencode run"),
                timeout_seconds: number("AI_TIMEOUT_SECONDS", 60.0)? as u64,
            },
            notifications: NotificationConfig {
                ntfy_url: std::env::var("NTFY_URL")
                    .ok()
                    .filter(|value| !value.is_empty()),
                telegram_bot_token: std::env::var("TELEGRAM_BOT_TOKEN")
                    .ok()
                    .filter(|value| !value.is_empty()),
                telegram_chat_id: std::env::var("TELEGRAM_CHAT_ID")
                    .ok()
                    .filter(|value| !value.is_empty()),
            },
            sources: SourceConfig {
                ebay_client_id: optional("EBAY_CLIENT_ID"),
                ebay_client_secret: optional("EBAY_CLIENT_SECRET"),
                ebay_marketplace: env_or("EBAY_MARKETPLACE_ID", "EBAY_DE"),
                ebay_environment: env_or("EBAY_ENV", "production"),
                amazon_domain: env_or("AMAZON_DOMAIN", "www.amazon.de"),
                shopify_stores: optional("SHOPIFY_STORES")
                    .map(|value| {
                        value
                            .split(',')
                            .map(|entry| entry.trim().to_owned())
                            .filter(|entry| !entry.is_empty())
                            .collect()
                    })
                    .unwrap_or_default(),
                shopify_max_pages: number("SHOPIFY_MAX_PAGES", 4.0)? as u32,
            },
        })
    }

    /// Socket address the HTTP server binds.
    #[must_use]
    pub fn bind(&self) -> &str {
        &self.bind
    }

    /// SQLite connection string.
    #[must_use]
    pub fn database_url(&self) -> &str {
        &self.database_url
    }

    /// German egress used for scraping, when configured.
    #[must_use]
    pub fn proxy(&self) -> Option<&str> {
        self.proxy.as_deref()
    }

    /// Whether the free proxy pool is enabled when no static proxy is set.
    #[must_use]
    pub fn free_proxy(&self) -> bool {
        self.free_proxy
    }

    /// Overrides the free proxy list sources.
    #[must_use]
    pub fn proxy_sources(&self) -> &[String] {
        &self.proxy_sources
    }

    /// Browser profile used for TLS/HTTP impersonation; empty disables it.
    #[must_use]
    pub fn impersonate(&self) -> &str {
        &self.impersonate
    }

    /// Total attempts for one request.
    #[must_use]
    pub fn max_retries(&self) -> u32 {
        self.max_retries.max(1)
    }

    /// Base backoff between attempts, multiplied by the attempt number.
    #[must_use]
    pub fn retry_backoff_secs(&self) -> u64 {
        self.retry_backoff_secs
    }

    /// Requests allowed through one proxy exit before rotating.
    #[must_use]
    pub fn requests_per_exit(&self) -> u32 {
        self.requests_per_exit.max(1)
    }

    /// Consecutive blocks that pause the crawler.
    #[must_use]
    pub fn gateway_failures(&self) -> u32 {
        self.gateway_failures.max(1)
    }

    /// Pause length after the block threshold is reached.
    #[must_use]
    pub fn gateway_pause_secs(&self) -> u64 {
        self.gateway_pause_secs
    }

    /// Minimum delay between outbound scrape requests.
    #[must_use]
    pub fn requests_per_second(&self) -> f64 {
        self.requests_per_second
    }

    /// User agent sent with scrape requests.
    #[must_use]
    pub fn user_agent(&self) -> &str {
        &self.user_agent
    }

    /// Default interval for saved searches that do not override it.
    #[must_use]
    pub fn crawl_interval_seconds(&self) -> u64 {
        self.crawl_interval_seconds
    }

    /// Additional marketplace and shop connectors.
    #[must_use]
    pub fn sources(&self) -> &SourceConfig {
        &self.sources
    }

    /// Local AI settings.
    #[must_use]
    pub fn ai(&self) -> &AiConfig {
        &self.ai
    }

    /// Notification settings.
    #[must_use]
    pub fn notifications(&self) -> &NotificationConfig {
        &self.notifications
    }

    /// Delay derived from the configured rate.
    #[must_use]
    pub fn request_delay(&self) -> Duration {
        let rate = if self.requests_per_second > 0.0 {
            self.requests_per_second
        } else {
            1.0
        };
        Duration::from_secs_f64(1.0 / rate)
    }
}

impl AiConfig {
    /// Backend selector: `server`, `cli` or `heuristic`.
    #[must_use]
    pub fn provider(&self) -> &str {
        &self.provider
    }

    /// OpenAI-compatible base URL.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Model identifier sent to the server.
    #[must_use]
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Optional bearer token.
    #[must_use]
    pub fn api_key(&self) -> Option<&str> {
        self.api_key.as_deref()
    }

    /// Local CLI used when the provider is `cli`.
    #[must_use]
    pub fn cli_command(&self) -> &str {
        &self.cli_command
    }

    /// Per-request timeout.
    #[must_use]
    pub fn timeout_seconds(&self) -> u64 {
        self.timeout_seconds
    }
}

impl NotificationConfig {
    /// ntfy topic URL, when configured.
    #[must_use]
    pub fn ntfy_url(&self) -> Option<&str> {
        self.ntfy_url.as_deref()
    }

    /// Telegram bot token, when configured.
    #[must_use]
    pub fn telegram_bot_token(&self) -> Option<&str> {
        self.telegram_bot_token.as_deref()
    }

    /// Telegram chat id, when configured.
    #[must_use]
    pub fn telegram_chat_id(&self) -> Option<&str> {
        self.telegram_chat_id.as_deref()
    }
}

fn optional(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn env_or(name: &str, fallback: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}

fn flag(name: &str, fallback: bool) -> bool {
    match std::env::var(name) {
        Ok(value) => matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        ),
        Err(_) => fallback,
    }
}

fn number(name: &str, fallback: f64) -> Result<f64, errors::ConfigError> {
    match std::env::var(name) {
        Ok(value) => value
            .trim()
            .parse::<f64>()
            .map_err(|_| errors::ConfigError::invalid(name)),
        Err(_) => Ok(fallback),
    }
}

/// Configuration errors.
pub mod errors {
    /// Raised when the environment holds an unusable value.
    #[derive(Debug, thiserror::Error)]
    pub enum ConfigError {
        /// A numeric variable did not parse.
        #[error("{0} must be a number")]
        Invalid(String),
    }

    impl ConfigError {
        pub(crate) fn invalid(name: &str) -> Self {
            Self::Invalid(name.to_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn request_delay_follows_the_rate() {
        let config = Config {
            bind: "127.0.0.1:0".to_owned(),
            database_url: "sqlite::memory:".to_owned(),
            proxy: None,
            free_proxy: false,
            proxy_sources: Vec::new(),
            requests_per_second: 2.0,
            user_agent: "test".to_owned(),
            impersonate: String::new(),
            max_retries: 3,
            retry_backoff_secs: 2,
            requests_per_exit: 300,
            gateway_failures: 3,
            gateway_pause_secs: 300,
            crawl_interval_seconds: 60,
            ai: super::AiConfig {
                provider: "heuristic".to_owned(),
                base_url: "http://127.0.0.1:11434/v1".to_owned(),
                model: "m".to_owned(),
                api_key: None,
                cli_command: "opencode run".to_owned(),
                timeout_seconds: 30,
            },
            notifications: super::NotificationConfig {
                ntfy_url: None,
                telegram_bot_token: None,
                telegram_chat_id: None,
            },
            sources: super::SourceConfig::default(),
        };
        assert_eq!(config.request_delay().as_millis(), 500);
    }

    #[test]
    fn zero_rate_falls_back_to_one_per_second() {
        let mut config = Config {
            bind: String::new(),
            database_url: String::new(),
            proxy: None,
            free_proxy: false,
            proxy_sources: Vec::new(),
            requests_per_second: 0.0,
            user_agent: String::new(),
            impersonate: String::new(),
            max_retries: 3,
            retry_backoff_secs: 2,
            requests_per_exit: 300,
            gateway_failures: 3,
            gateway_pause_secs: 300,
            crawl_interval_seconds: 0,
            ai: super::AiConfig {
                provider: String::new(),
                base_url: String::new(),
                model: String::new(),
                api_key: None,
                cli_command: String::new(),
                timeout_seconds: 0,
            },
            notifications: super::NotificationConfig {
                ntfy_url: None,
                telegram_bot_token: None,
                telegram_chat_id: None,
            },
            sources: super::SourceConfig::default(),
        };
        config.requests_per_second = 0.0;
        assert_eq!(config.request_delay().as_secs(), 1);
    }
}
