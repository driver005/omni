//! The data seam the upstream handlers run against.
//!
//! Production reads the app API through [`crate::scrape::ScrapeClient`]; tests implement
//! [`ApiSource`] over fixtures, so every handler is exercised without network access.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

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

#[async_trait::async_trait]
impl<T: ApiSource + ?Sized> ApiSource for Arc<T> {
    async fn api_json(&self, path: &str, query: Vec<(String, String)>) -> Result<Value, AppError> {
        (**self).api_json(path, query).await
    }

    async fn site_html(&self, path: &str) -> Result<String, AppError> {
        (**self).site_html(path).await
    }

    async fn suggestions(&self, query: &str, limit: u32) -> Result<Value, AppError> {
        (**self).suggestions(query, limit).await
    }
}

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// Cache lifetime for an API path, matching the reference TTL table.
fn ttl_for(path: &str) -> Option<Duration> {
    if path == "ads.json" {
        Some(Duration::from_secs(10 * 60))
    } else if path.starts_with("ads/") {
        Some(Duration::from_secs(30 * 60))
    } else if path == "v2/counters/ads/vip" {
        Some(Duration::from_secs(10 * 60))
    } else if path == "categories.json" {
        Some(DAY * 7)
    } else if path.starts_with("attributes/metadata/") {
        Some(DAY * 3)
    } else if path.starts_with("locations") {
        Some(DAY * 30)
    } else if path.starts_with("stores") {
        Some(Duration::from_secs(12 * 60 * 60))
    } else if path.starts_with("users/public/") {
        Some(Duration::from_secs(6 * 60 * 60))
    } else {
        None
    }
}

/// Whether a response carries data worth keeping.
///
/// Empty search pages and empty view-count answers are dropped so a query that starts matching
/// listings is not stuck behind a cached "nothing found".
fn cacheable(path: &str, value: &Value) -> bool {
    if path == "ads.json" {
        let data = super::normalize::unwrap(value);
        let ads = super::normalize::field(&data, "ads");
        !super::normalize::as_list(super::normalize::field(ads, "ad")).is_empty()
    } else if path == "v2/counters/ads/vip" {
        !value.as_object().is_none_or(|map| map.is_empty())
    } else {
        true
    }
}

struct CacheEntry {
    at: Instant,
    value: Value,
}

/// [`ApiSource`] over the shared scrape client.
///
/// Every response is memoised in-process with the reference TTLs, so a page of results does not
/// refetch the same tree per item and repeated searches stay off the wire. Empty search pages and
/// empty view-count answers are not cached.
pub struct ClientSource {
    client: Arc<ScrapeClient>,
    cache: Mutex<HashMap<String, CacheEntry>>,
}

impl ClientSource {
    /// Wraps the application's scrape client.
    #[must_use]
    pub fn new(client: Arc<ScrapeClient>) -> Self {
        Self {
            client,
            cache: Mutex::new(HashMap::new()),
        }
    }

    fn cached(&self, key: &str, ttl: Duration) -> Option<Value> {
        let cache = self.cache.lock().ok()?;
        let entry = cache.get(key)?;
        (entry.at.elapsed() < ttl).then(|| entry.value.clone())
    }

    fn store(&self, key: String, value: &Value) {
        if let Ok(mut cache) = self.cache.lock() {
            if cache.len() > 1024 {
                cache.clear();
            }
            cache.insert(
                key,
                CacheEntry {
                    at: Instant::now(),
                    value: value.clone(),
                },
            );
        }
    }
}

#[async_trait::async_trait]
impl ApiSource for ClientSource {
    async fn api_json(&self, path: &str, query: Vec<(String, String)>) -> Result<Value, AppError> {
        let ttl = ttl_for(path);
        let key = format!(
            "{path}?{}",
            url::form_urlencoded::Serializer::new(String::new())
                .extend_pairs(query.iter().map(|(k, v)| (k.as_str(), v.as_str())))
                .finish()
        );
        if let Some(ttl) = ttl {
            if let Some(value) = self.cached(&key, ttl) {
                return Ok(value);
            }
        }
        let value = self.client.api_json(path, &query).await?;
        if ttl.is_some() && cacheable(path, &value) {
            self.store(key, &value);
        }
        Ok(value)
    }

    async fn site_html(&self, path: &str) -> Result<String, AppError> {
        let key = format!("site:{path}");
        let ttl = Duration::from_secs(2 * 60 * 60);
        if let Some(value) = self.cached(&key, ttl) {
            if let Some(html) = value.as_str() {
                return Ok(html.to_owned());
            }
        }
        let url = format!("{}{path}", self.client.base());
        let html = self.client.get(&url).await?;
        // A block page carries no `aditem` and must not be replayed for two hours.
        if html.contains("aditem") {
            self.store(key, &Value::String(html.clone()));
        }
        Ok(html)
    }

    async fn suggestions(&self, query: &str, limit: u32) -> Result<Value, AppError> {
        let key = format!("suggestions:{query}:{limit}");
        let ttl = DAY;
        if let Some(value) = self.cached(&key, ttl) {
            return Ok(value);
        }
        let value = self
            .client
            .post_json(
                SUGGEST_URL,
                SUGGEST_HEADERS,
                &serde_json::json!({ "query": query, "hitsPerPage": limit }),
            )
            .await?;
        self.store(key, &value);
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::{cacheable, ttl_for};
    use serde_json::json;

    #[test]
    fn reference_ttls_match_the_table() {
        assert_eq!(
            ttl_for("categories.json").map(|ttl| ttl.as_secs()),
            Some(7 * 86_400)
        );
        assert_eq!(
            ttl_for("attributes/metadata/216.json").map(|ttl| ttl.as_secs()),
            Some(3 * 86_400)
        );
        assert_eq!(
            ttl_for("locations/top-locations.json").map(|ttl| ttl.as_secs()),
            Some(30 * 86_400)
        );
        assert_eq!(
            ttl_for("stores/202135.json").map(|ttl| ttl.as_secs()),
            Some(12 * 3_600)
        );
        assert_eq!(ttl_for("ads.json").map(|ttl| ttl.as_secs()), Some(10 * 60));
        assert_eq!(
            ttl_for("ads/123.json").map(|ttl| ttl.as_secs()),
            Some(30 * 60)
        );
        assert!(ttl_for("unknown.json").is_none());
    }

    #[test]
    fn empty_answers_are_not_cached() {
        let empty = json!({"value": {"ads": {"paging": {"numFound": 0}}}});
        assert!(!cacheable("ads.json", &empty));
        let hit = json!({"value": {"ads": {"ad": [{"id": "1"}]}}});
        assert!(cacheable("ads.json", &hit));
        assert!(!cacheable("v2/counters/ads/vip", &json!({})));
        assert!(cacheable("v2/counters/ads/vip", &json!({"1": 5})));
        assert!(cacheable("categories.json", &json!({})));
    }
}
