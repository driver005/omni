use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use url::Url;
use wreq::Client;
use wreq_util::Emulation;

use crate::config::Config;
use crate::error::AppError;

use super::block_guard::BlockGuard;
use super::exit_budget::ExitBudget;
use super::model::{ListingDetail, SearchPage, SearchQuery};
use super::parser::Parser;
use super::proxy_pool::ProxyPool;

/// Upstream site root.
pub const BASE: &str = "https://www.kleinanzeigen.de";

/// Kleinanzeigen app JSON API root, the source the reference implementation reads.
pub const API_BASE: &str = "https://api.kleinanzeigen.de/api";

/// The Android app's client credential. It identifies the app, not a user, and is identical in
/// every install.
const API_AUTHORIZATION: &str = "Basic YW5kcm9pZDpUYVI2MHBFdHRZ";

/// Headers the app API requires; without them it answers 401.
const API_HEADERS: &[(&str, &str)] = &[
    ("authorization", API_AUTHORIZATION),
    ("user-agent", "okhttp/4.10.0"),
    ("accept", "application/json"),
    ("accept-language", ACCEPT_LANGUAGE),
];

/// Language header a German browser sends.
const ACCEPT_LANGUAGE: &str = "de-DE,de;q=0.9,en-US;q=0.8,en;q=0.7";

/// Rate-limited, impersonating HTTP client for Kleinanzeigen.
///
/// Mirrors the upstream scraper's policy: a browser TLS/HTTP fingerprint, `de-DE` language, a
/// retry ladder with backoff, a proxy rotation budget, and a pause after repeated blocks.
pub struct ScrapeClient {
    http: Client,
    delay: Duration,
    parser: Parser,
    base: String,
    api_base: String,
    pool: Option<std::sync::Arc<ProxyPool>>,
    clients: Mutex<HashMap<String, Client>>,
    budget: ExitBudget,
    current_proxy: Mutex<Option<String>>,
    guard: BlockGuard,
    user_agent: String,
    impersonate: bool,
    max_retries: u32,
    retry_backoff: Duration,
    requests: AtomicUsize,
}

impl ScrapeClient {
    /// Builds the client, applying the configured proxy, impersonation and retry policy.
    ///
    /// # Errors
    ///
    /// Returns a request error when the HTTP client cannot be built.
    pub fn new(config: &Config) -> Result<Self, AppError> {
        let impersonate = !config.impersonate().trim().is_empty();
        let http = Self::build_client(config, config.proxy(), impersonate, "kleinanzeigen-bot")?;
        let pool = if config.free_proxy() && config.proxy().is_none() {
            Some(std::sync::Arc::new(ProxyPool::new(
                config.proxy_sources().to_vec(),
            )?))
        } else {
            None
        };
        Ok(Self {
            http,
            delay: config.request_delay(),
            parser: Parser,
            base: BASE.to_owned(),
            api_base: API_BASE.to_owned(),
            pool,
            clients: Mutex::new(HashMap::new()),
            budget: ExitBudget::new(config.requests_per_exit()),
            current_proxy: Mutex::new(None),
            guard: BlockGuard::new(
                config.gateway_failures(),
                Duration::from_secs(config.gateway_pause_secs()),
            ),
            user_agent: config.user_agent().to_owned(),
            impersonate,
            max_retries: config.max_retries(),
            retry_backoff: Duration::from_secs(config.retry_backoff_secs()),
            requests: AtomicUsize::new(0),
        })
    }

    /// Builds a client against an alternative upstream root.
    ///
    /// Used by tests and mirrors; no proxy pool and no impersonation are applied to a local mock.
    ///
    /// # Errors
    ///
    /// Returns a request error when the HTTP client cannot be built.
    pub fn with_base(config: &Config, base: &str) -> Result<Self, AppError> {
        let mut client = Self::new(config)?;
        client.base = base.trim_end_matches('/').to_owned();
        client.api_base = format!("{}/api", client.base);
        client.pool = None;
        client.http = Self::build_client(config, None, false, &client.user_agent.to_owned())?;
        Ok(client)
    }

    fn build_client(
        config: &Config,
        proxy: Option<&str>,
        impersonate: bool,
        user_agent: &str,
    ) -> Result<Client, AppError> {
        let mut builder = Client::builder()
            .user_agent(user_agent.to_owned())
            .timeout(Duration::from_secs(30))
            .redirect(wreq::redirect::Policy::limited(10))
            .default_headers({
                let mut headers = wreq::header::HeaderMap::new();
                if let Ok(value) = wreq::header::HeaderValue::from_str(ACCEPT_LANGUAGE) {
                    headers.insert(wreq::header::ACCEPT_LANGUAGE, value);
                }
                headers
            });
        if impersonate && !config.impersonate().trim().is_empty() {
            builder = builder.emulation(Emulation::Chrome149);
        }
        if let Some(proxy) = proxy {
            builder = builder.proxy(
                wreq::Proxy::all(proxy).map_err(|error| AppError::BadRequest(error.to_string()))?,
            );
        }
        builder
            .build()
            .map_err(|error| AppError::BadRequest(error.to_string()))
    }

    /// Parser used for every page.
    #[must_use]
    pub fn parser(&self) -> &Parser {
        &self.parser
    }

    /// Upstream root this client talks to.
    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Whether a fixed proxy is configured.
    #[must_use]
    pub fn has_proxy(&self) -> bool {
        self.pool.is_none() || self.pool_size().is_some_and(|size| size > 0)
    }

    /// Number of working free proxies, when the pool is enabled.
    #[must_use]
    pub fn pool_size(&self) -> Option<usize> {
        self.pool.as_ref().map(|pool| pool.len())
    }

    /// Whether the crawler is paused after repeated blocks.
    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.guard.is_paused()
    }

    /// Requests sent since start.
    #[must_use]
    pub fn requests_sent(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }

    /// Refreshes the free proxy pool now.
    ///
    /// # Errors
    ///
    /// Returns an error when no source could be downloaded.
    pub async fn refresh_proxies(&self) -> Result<usize, AppError> {
        match self.pool.as_ref() {
            Some(pool) => pool.refresh().await,
            None => Ok(0),
        }
    }

    /// Builds the search URL for one query.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the base URL cannot be assembled.
    pub fn search_url(&self, query: &SearchQuery) -> Result<String, AppError> {
        let mut url = Url::parse(&format!("{}/s-suchanfrage.html", self.base))?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("keywords", &query.keywords);
            if let Some(category) = query.category_id.as_deref() {
                pairs.append_pair("categoryId", category);
            }
            if let Some(min) = query.min_price_cents {
                pairs.append_pair("minPrice", &format!("{:.2}", min as f64 / 100.0));
            }
            if let Some(max) = query.max_price_cents {
                pairs.append_pair("maxPrice", &format!("{:.2}", max as f64 / 100.0));
            }
            if let Some(location) = query.location_id.as_deref() {
                pairs.append_pair("locationId", location);
            }
            if let Some(radius) = query.radius_km {
                pairs.append_pair("radius", &radius.to_string());
            }
            if let Some(page) = query.page {
                pairs.append_pair("pageNum", &page.to_string());
            }
            for (key, value) in &query.attributes {
                pairs.append_pair(&format!("attr[{key}]"), value);
            }
            if let Some(token) = query.ad_type.as_deref().and_then(ad_type_token) {
                pairs.append_pair("adType", token);
            }
            if let Some(token) = query.seller_type.as_deref().and_then(seller_type_token) {
                pairs.append_pair("sellerType", token);
            }
            if let Some(token) = query.sort.as_deref().and_then(sort_token) {
                pairs.append_pair("sortingField", token);
            }
        }
        Ok(url.to_string())
    }

    /// Fetches and parses one search page.
    ///
    /// # Errors
    ///
    /// Returns a blocked, request or parse error; an empty page is a parse error so a bot wall is
    /// visible instead of silently yielding zero listings.
    pub async fn fetch_search(&self, query: &SearchQuery) -> Result<SearchPage, AppError> {
        let url = self.search_url(query)?;
        let attempts = self.max_retries.max(1);
        let mut last = String::from("search page returned no listings");
        for attempt in 0..attempts {
            if attempt > 0 {
                tokio::time::sleep(self.retry_backoff * attempt).await;
            }
            let html = self.get(&url).await?;
            let page = self.parser.search_page(&html)?;
            if !page.listings.is_empty() || html.contains("srchresult") {
                self.guard.record_success();
                return Ok(page);
            }
            // A 200 without the result container is a bot wall, not an empty search.
            last = "search page looks like a bot wall".to_owned();
            if self.guard.record_block() {
                return Err(AppError::Blocked(
                    "crawler paused after repeated blocks".to_owned(),
                ));
            }
        }
        Err(AppError::Blocked(last))
    }

    /// Fetches and parses one listing detail page.
    ///
    /// # Errors
    ///
    /// Returns a blocked, request or parse error.
    pub async fn fetch_listing(&self, url: &str) -> Result<ListingDetail, AppError> {
        let html = self.get(url).await?;
        let detail = self.parser.listing_page(&html, url)?;
        self.guard.record_success();
        Ok(detail)
    }

    /// Fetches one JSON document from the app API.
    ///
    /// Query values are appended verbatim; callers pass upstream tokens (`DATE_DESCENDING`,
    /// `PRICE_ASCENDING`) rather than friendly names.
    ///
    /// # Errors
    ///
    /// Returns a blocked, request or parse error, following the same ladder as HTML requests.
    pub async fn api_json(
        &self,
        path: &str,
        query: &[(String, String)],
    ) -> Result<serde_json::Value, AppError> {
        let mut url = Url::parse(&format!(
            "{}/{}",
            self.api_base,
            path.trim_start_matches('/')
        ))?;
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in query {
                pairs.append_pair(key, value);
            }
        }
        let body = self.get_with_headers(url.as_str(), API_HEADERS).await?;
        serde_json::from_str(&body)
            .map_err(|error| AppError::Parse(format!("api {path} returned non-JSON: {error}")))
    }

    /// Posts one JSON document with extra headers and returns the parsed answer.
    ///
    /// # Errors
    ///
    /// Returns a request error on transport failure or a non-success status, and a parse error
    /// when the answer is not JSON.
    pub async fn post_json(
        &self,
        url: &str,
        headers: &[(&str, &str)],
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, AppError> {
        tokio::time::sleep(self.delay).await;
        let (client, _) = self.client_for_attempt()?;
        let mut request = client.post(url).json(body);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let response = request
            .send()
            .await
            .map_err(|error| AppError::BadRequest(error.to_string()))?;
        if !response.status().is_success() {
            return Err(AppError::BadRequest(format!(
                "upstream returned {} for {url}",
                response.status()
            )));
        }
        let text = response
            .text()
            .await
            .map_err(|error| AppError::BadRequest(error.to_string()))?;
        serde_json::from_str(&text)
            .map_err(|error| AppError::Parse(format!("non-JSON answer from {url}: {error}")))
    }

    /// Posts a form-encoded body and returns the raw response text.
    ///
    /// Used for OAuth token endpoints such as eBay's. It honours the configured delay but does
    /// not retry: callers treat a failure as a source error and report it.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error on transport or status failure and a parse error when the
    /// body is not JSON.
    pub async fn post_form(
        &self,
        url: &str,
        headers: &[(&str, &str)],
        form: &[(&str, &str)],
    ) -> Result<serde_json::Value, AppError> {
        tokio::time::sleep(self.delay).await;
        let (client, _) = self.client_for_attempt()?;
        let body: String = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(form.iter().map(|(key, value)| (*key, *value)))
            .finish();
        let mut request = client
            .post(url)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(body);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let response = request
            .send()
            .await
            .map_err(|error| AppError::BadRequest(error.to_string()))?;
        if !response.status().is_success() {
            return Err(AppError::BadRequest(format!(
                "upstream returned {} for {url}",
                response.status()
            )));
        }
        let text = response
            .text()
            .await
            .map_err(|error| AppError::BadRequest(error.to_string()))?;
        serde_json::from_str(&text)
            .map_err(|error| AppError::Parse(format!("non-JSON answer from {url}: {error}")))
    }

    /// Fetches one URL from a bearer-authenticated JSON API.
    ///
    /// Honours the configured delay and proxy selection but bypasses the block ladder, exit budget
    /// and gateway pause: a 401 from an API like eBay Browse is an expired token, not a scrape
    /// block. Status errors keep the code in the message (`upstream returned 401 ...`) so callers
    /// can refresh their token once and retry.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error on transport or status failure.
    pub async fn get_api_text(
        &self,
        url: &str,
        headers: &[(&str, &str)],
    ) -> Result<String, AppError> {
        tokio::time::sleep(self.delay).await;
        let (client, _) = self.client_for_attempt()?;
        let mut request = client.get(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let response = request
            .send()
            .await
            .map_err(|error| AppError::BadRequest(error.to_string()))?;
        let status = response.status();
        self.requests.fetch_add(1, Ordering::SeqCst);
        if !status.is_success() {
            return Err(AppError::BadRequest(format!(
                "upstream returned {status} for {url}"
            )));
        }
        response
            .text()
            .await
            .map_err(|error| AppError::BadRequest(error.to_string()))
    }

    /// Fetches one URL through the retry ladder.
    ///
    /// 401/403/429 are blocks: the exit is dropped, the streak increments, and the ladder pauses
    /// after the configured number of consecutive blocks. 5xx and transport errors are retried
    /// with `backoff × attempt`. Other 4xx fail immediately.
    ///
    /// # Errors
    ///
    /// Returns a blocked error while paused, and a bad-request error once the ladder is exhausted.
    pub async fn get(&self, url: &str) -> Result<String, AppError> {
        self.get_with_headers(url, &[]).await
    }

    /// Fetches one URL with extra headers through the same ladder.
    ///
    /// # Errors
    ///
    /// Returns a blocked error while paused, and a bad-request error once the ladder is exhausted.
    pub async fn get_with_headers(
        &self,
        url: &str,
        headers: &[(&str, &str)],
    ) -> Result<String, AppError> {
        if self.guard.is_paused() {
            return Err(AppError::Blocked(
                "crawler paused after repeated blocks".to_owned(),
            ));
        }
        if let Some(pool) = self.pool.as_ref() {
            if pool.is_empty() {
                pool.refresh_if_stale().await?;
            }
        }

        let attempts = self.max_retries.max(1);
        let mut last: Option<String> = None;
        for attempt in 0..attempts {
            if attempt > 0 {
                tokio::time::sleep(self.retry_backoff * attempt).await;
            }
            tokio::time::sleep(self.delay).await;
            let (client, proxy) = self.client_for_attempt()?;
            self.requests.fetch_add(1, Ordering::SeqCst);
            let mut request = client.get(url);
            for (name, value) in headers {
                request = request.header(*name, *value);
            }
            let response = request.send().await;
            match response {
                Ok(response) if response.status().is_success() => {
                    self.budget.consume();
                    return response
                        .text()
                        .await
                        .map_err(|error| AppError::BadRequest(error.to_string()));
                }
                Ok(response) => {
                    let status = response.status();
                    self.budget.consume();
                    if matches!(status.as_u16(), 401 | 403 | 429) {
                        self.drop_exit(proxy.as_deref());
                        let paused = self.guard.record_block();
                        last = Some(format!("upstream blocked with {status}"));
                        if paused {
                            return Err(AppError::Blocked(
                                "crawler paused after repeated blocks".to_owned(),
                            ));
                        }
                        continue;
                    }
                    if status.is_server_error() {
                        last = Some(format!("upstream returned {status}"));
                        continue;
                    }
                    return Err(AppError::BadRequest(format!(
                        "upstream returned {status} for {url}"
                    )));
                }
                Err(error) => {
                    self.drop_exit(proxy.as_deref());
                    last = Some(format!("transport error: {error}"));
                    continue;
                }
            }
        }
        Err(AppError::BadRequest(
            last.unwrap_or_else(|| format!("no usable proxy for {url}")),
        ))
    }

    fn client_for_attempt(&self) -> Result<(Client, Option<String>), AppError> {
        match self.pool.as_ref() {
            Some(pool) => {
                let exhausted = {
                    let mut current = self
                        .current_proxy
                        .lock()
                        .map_err(|_| AppError::BadRequest("proxy state poisoned".to_owned()))?;
                    let rotate = current.is_none() || self.budget.used() >= self.budget.budget();
                    if rotate {
                        *current = pool.next();
                        self.budget.reset();
                    }
                    current.clone()
                };
                let Some(proxy) = exhausted else {
                    return Err(AppError::BadRequest("no usable proxy".to_owned()));
                };
                let client = self.client_for(&proxy)?;
                Ok((client, Some(proxy)))
            }
            None => Ok((self.http.clone(), None)),
        }
    }

    fn drop_exit(&self, proxy: Option<&str>) {
        if let (Some(pool), Some(proxy)) = (self.pool.as_ref(), proxy) {
            pool.mark_bad(proxy);
        }
        if let Ok(mut current) = self.current_proxy.lock() {
            *current = None;
        }
        self.budget.reset();
    }

    fn client_for(&self, proxy: &str) -> Result<Client, AppError> {
        if let Ok(cache) = self.clients.lock() {
            if let Some(client) = cache.get(proxy) {
                return Ok(client.clone());
            }
        }
        let client = Self::build_client_proxy(proxy, &self.user_agent, self.impersonate)?;
        if let Ok(mut cache) = self.clients.lock() {
            if cache.len() > 32 {
                cache.clear();
            }
            cache.insert(proxy.to_owned(), client.clone());
        }
        Ok(client)
    }

    fn build_client_proxy(
        proxy: &str,
        user_agent: &str,
        impersonate: bool,
    ) -> Result<Client, AppError> {
        let mut builder = Client::builder()
            .user_agent(user_agent.to_owned())
            .timeout(Duration::from_secs(30))
            .proxy(
                wreq::Proxy::all(format!("http://{proxy}"))
                    .map_err(|error| AppError::BadRequest(error.to_string()))?,
            );
        if impersonate {
            builder = builder.emulation(Emulation::Chrome149);
        }
        builder
            .build()
            .map_err(|error| AppError::BadRequest(error.to_string()))
    }
}

pub fn listing_url(id: &str) -> String {
    format!("{BASE}/s-anzeige/{id}")
}

/// Canonical seller inventory URL for a user id.
#[must_use]
pub fn seller_url(id: &str) -> String {
    format!("{BASE}/s-bestandsliste.html?userId={id}")
}

/// Canonical store page URL for a store id or slug.
#[must_use]
pub fn store_url(store: &str) -> String {
    format!("{BASE}/pro/{store}")
}

/// Store inventory search URL for a store id.
#[must_use]
pub fn store_inventory_url(id: &str) -> String {
    format!("{BASE}/s-suchanfrage.html?storeIds={id}")
}

/// Category page URL for a category id.
#[must_use]
pub fn category_url(id: &str) -> String {
    format!("{BASE}/s-kategorie/c{id}")
}

/// Location page URL for a location id.
#[must_use]
pub fn location_url(id: &str) -> String {
    format!("{BASE}/s-ort/l{id}")
}

/// Autocomplete URL for a partial keyword.
///
/// # Errors
///
/// Returns a parse error when the base URL cannot be assembled.
pub fn suggestions_url(query: &str, limit: u32) -> Result<String, AppError> {
    let mut url = Url::parse(&format!("{BASE}/s-suggest.html"))?;
    url.query_pairs_mut()
        .append_pair("q", query)
        .append_pair("limit", &limit.to_string());
    Ok(url.to_string())
}

/// Location lookup URL for a name or postal code.
///
/// # Errors
///
/// Returns a parse error when the base URL cannot be assembled.
pub fn location_search_url(query: &str, limit: u32) -> Result<String, AppError> {
    let mut url = Url::parse(&format!("{BASE}/s-ort.html"))?;
    url.query_pairs_mut()
        .append_pair("q", query)
        .append_pair("limit", &limit.to_string());
    Ok(url.to_string())
}

/// Location lookup URL for a coordinate pair.
///
/// # Errors
///
/// Returns a parse error when the base URL cannot be assembled.
pub fn nearest_location_url(latitude: f64, longitude: f64) -> Result<String, AppError> {
    let mut url = Url::parse(&format!("{BASE}/s-ort.html"))?;
    url.query_pairs_mut()
        .append_pair("latitude", &latitude.to_string())
        .append_pair("longitude", &longitude.to_string());
    Ok(url.to_string())
}

/// URL of the top-location list.
#[must_use]
pub fn top_locations_url() -> String {
    format!("{BASE}/s-ort/top")
}

fn sort_token(value: &str) -> Option<&'static str> {
    match value {
        "newest" => Some("DATE_DESC"),
        "price_asc" => Some("PRICE_ASC"),
        "price_desc" => Some("PRICE_DESC"),
        "distance" => Some("DISTANCE"),
        _ => None,
    }
}

fn seller_type_token(value: &str) -> Option<&'static str> {
    match value {
        "private" => Some("PRIVATE"),
        "commercial" => Some("COMMERCIAL"),
        _ => None,
    }
}

fn ad_type_token(value: &str) -> Option<&'static str> {
    match value {
        "offer" => Some("OFFERED"),
        "wanted" => Some("WANTED"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::ScrapeClient;
    use crate::scrape::model::SearchQuery;

    fn client() -> ScrapeClient {
        let config = crate::config::Config::from_env().expect("env");
        ScrapeClient::with_base(&config, "http://127.0.0.1:9").expect("client")
    }

    #[test]
    fn builds_search_urls_with_filters() {
        let query = SearchQuery {
            keywords: "sony tv".to_owned(),
            category_id: Some("175".to_owned()),
            min_price_cents: Some(10_000),
            max_price_cents: Some(50_000),
            location_id: Some("3433".to_owned()),
            radius_km: Some(20),
            page: Some(2),
            ..SearchQuery::default()
        };
        let url = client().search_url(&query).expect("url");
        assert!(url.starts_with("http://127.0.0.1:9/s-suchanfrage.html?"));
        assert!(url.contains("keywords=sony+tv"));
        assert!(url.contains("categoryId=175"));
        assert!(url.contains("minPrice=100.00"));
        assert!(url.contains("maxPrice=500.00"));
        assert!(url.contains("pageNum=2"));
    }

    #[test]
    fn maps_sort_and_type_filters() {
        let query = SearchQuery {
            keywords: "tv".to_owned(),
            sort: Some("price_asc".to_owned()),
            seller_type: Some("private".to_owned()),
            ad_type: Some("offer".to_owned()),
            attributes: vec![("autos.marke".to_owned(), "sony".to_owned())],
            ..SearchQuery::default()
        };
        let url = client().search_url(&query).expect("url");
        assert!(url.contains("sortingField=PRICE_ASC"));
        assert!(url.contains("sellerType=PRIVATE"));
        assert!(url.contains("adType=OFFERED"));
        assert!(url.contains("attr%5Bautos.marke%5D=sony"));
    }
}
