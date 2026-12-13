use std::time::Duration;

use reqwest::Client;

use crate::config::Config;
use crate::error::AppError;

/// Rate-limited HTTP client for Kleinanzeigen.
pub struct ScrapeClient {
    http: Client,
    delay: Duration,
}

impl ScrapeClient {
    /// Builds the client, applying the configured proxy and user agent.
    ///
    /// # Errors
    ///
    /// Returns a request error when the HTTP client cannot be built.
    pub fn new(config: &Config) -> Result<Self, AppError> {
        let mut builder = Client::builder()
            .user_agent(config.user_agent())
            .timeout(Duration::from_secs(30));
        if let Some(proxy) = config.proxy() {
            builder = builder.proxy(reqwest::Proxy::all(proxy)?);
        }
        Ok(Self {
            http: builder.build()?,
            delay: config.request_delay(),
        })
    }

    /// Fetches one URL as text after the polite delay.
    ///
    /// # Errors
    ///
    /// Returns a request error for transport failures and a bad-request error for non-success
    /// statuses.
    pub async fn get(&self, url: &str) -> Result<String, AppError> {
        tokio::time::sleep(self.delay).await;
        let response = self.http.get(url).send().await?;
        if !response.status().is_success() {
            return Err(AppError::BadRequest(format!(
                "upstream returned {}",
                response.status()
            )));
        }
        Ok(response.text().await?)
    }
}
