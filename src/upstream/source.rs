//! The data seam the upstream handlers run against.
//!
//! Production reads the app API through [`crate::scrape::ScrapeClient`]; tests implement
//! [`ApiSource`] over fixtures, so every handler is exercised without network access.

use std::sync::Arc;

use serde_json::Value;

use crate::error::AppError;
use crate::scrape::ScrapeClient;

/// Algolia autocomplete endpoint the reference uses for the search box.
const SUGGEST_URL: &str =
    "https://autocomplete.kleinanzeigen.de/1/indexes/ebayk_prod_suggest/query";

/// Public app credentials of the autocomplete index.
const SUGGEST_HEADERS: &[(&str, &str)] = &[
    ("x-algolia-application-id", "8YS7J0Y0H2"),
    ("x-algolia-api-key", "a29d2bf6a595867b238e885289dddadf"),
];

/// One page's worth of Kleinanzeigen data: JSON from the app API and HTML from the site.
#[async_trait::async_trait]
pub trait ApiSource: Send + Sync {
    /// Fetches one JSON document below `https://api.kleinanzeigen.de/api/`.
    async fn api_json(&self, path: &str, query: Vec<(String, String)>) -> Result<Value, AppError>;

    /// Fetches one `www.kleinanzeigen.de` page by absolute path (`/s-anzeige/<id>`).
    async fn site_html(&self, path: &str) -> Result<String, AppError>;

    /// Search-box completions. The reference posts to Algolia, not the app API.
    ///
    /// The default answers with no hits so fixture sources stay small; the production source
    /// overrides it.
    async fn suggestions(&self, _query: &str, _limit: u32) -> Result<Value, AppError> {
        Ok(serde_json::json!({ "hits": [] }))
    }
}

/// [`ApiSource`] over the shared scrape client.
pub struct ClientSource {
    client: Arc<ScrapeClient>,
}

impl ClientSource {
    /// Wraps the application's scrape client.
    #[must_use]
    pub fn new(client: Arc<ScrapeClient>) -> Self {
        Self { client }
    }
}

#[async_trait::async_trait]
impl ApiSource for ClientSource {
    async fn api_json(&self, path: &str, query: Vec<(String, String)>) -> Result<Value, AppError> {
        self.client.api_json(path, &query).await
    }

    async fn site_html(&self, path: &str) -> Result<String, AppError> {
        let url = format!("{}{path}", self.client.base());
        self.client.get(&url).await
    }

    async fn suggestions(&self, query: &str, limit: u32) -> Result<Value, AppError> {
        self.client
            .post_json(
                SUGGEST_URL,
                SUGGEST_HEADERS,
                &serde_json::json!({ "query": query, "hitsPerPage": limit }),
            )
            .await
    }
}
