use std::time::Duration;

use reqwest::Client;
use url::Url;

use crate::config::Config;
use crate::error::AppError;

use super::model::{ListingDetail, SearchPage, SearchQuery};
use super::parser::Parser;

/// Upstream site root.
pub const BASE: &str = "https://www.kleinanzeigen.de";

/// Rate-limited HTTP client for Kleinanzeigen.
///
/// Every request waits for the configured interval first, so a crawl never bursts. The proxy is
/// optional but required in practice: the site answers 403 outside Germany.
pub struct ScrapeClient {
    http: Client,
    delay: Duration,
    parser: Parser,
    base: String,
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
            parser: Parser,
            base: BASE.to_owned(),
        })
    }

    /// Builds a client against an alternative upstream root.
    ///
    /// Used by tests and by mirrors; the production constructor always targets the real site.
    ///
    /// # Errors
    ///
    /// Returns a request error when the HTTP client cannot be built.
    pub fn with_base(config: &Config, base: &str) -> Result<Self, AppError> {
        let mut client = Self::new(config)?;
        client.base = base.trim_end_matches('/').to_owned();
        Ok(client)
    }

    /// Upstream root this client talks to.
    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Whether a proxy is configured.
    #[must_use]
    pub fn has_proxy(&self) -> bool {
        self.http.get(&self.base).build().is_ok()
    }

    /// Shared HTML parser.
    #[must_use]
    pub fn parser(&self) -> &Parser {
        &self.parser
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
            if let Some(sort) = query.sort.as_deref().and_then(sort_token) {
                pairs.append_pair("sortType", sort);
            }
            if let Some(seller_type) = query.seller_type.as_deref().and_then(seller_type_token) {
                pairs.append_pair("posterType", seller_type);
            }
            if let Some(ad_type) = query.ad_type.as_deref().and_then(ad_type_token) {
                pairs.append_pair("adType", ad_type);
            }
        }
        Ok(url.to_string())
    }

    /// Fetches and parses one search page.
    ///
    /// # Errors
    ///
    /// Returns a request error for transport failures and a parse error when no cards are found.
    pub async fn fetch_search(&self, query: &SearchQuery) -> Result<SearchPage, AppError> {
        let url = self.search_url(query)?;
        let html = self.get(&url).await?;
        let page = self.parser.search_page(&html)?;
        if page.listings.is_empty() {
            return Err(AppError::Parse(format!(
                "search page returned no listings: {url}"
            )));
        }
        Ok(page)
    }

    /// Fetches and parses one listing detail page.
    ///
    /// # Errors
    ///
    /// Returns a request error for transport failures and a parse error when the page does not
    /// match the expected markup.
    pub async fn fetch_listing(&self, url: &str) -> Result<ListingDetail, AppError> {
        let html = self.get(url).await?;
        self.parser.listing_page(&html, url)
    }

    /// Fetches one URL as text after the polite delay.
    ///
    /// # Errors
    ///
    /// Returns a request error for transport failures and an upstream error for non-success
    /// statuses.
    pub async fn get(&self, url: &str) -> Result<String, AppError> {
        tokio::time::sleep(self.delay).await;
        let response = self.http.get(url).send().await?;
        if !response.status().is_success() {
            return Err(AppError::BadRequest(format!(
                "upstream returned {} for {url}",
                response.status()
            )));
        }
        Ok(response.text().await?)
    }
}

/// Canonical listing URL for an id.
#[must_use]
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
        "price_asc" => Some("PRICE_ASCENDING"),
        "price_desc" => Some("PRICE_DESCENDING"),
        "distance" => Some("DISTANCE_ASCENDING"),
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
        ScrapeClient::new(&config).expect("client")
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
            attributes: vec![("autos.marke".to_owned(), "bmw".to_owned())],
            sort: Some("price_asc".to_owned()),
            seller_type: Some("commercial".to_owned()),
            ad_type: Some("offer".to_owned()),
        };
        let url = client().search_url(&query).expect("url");
        assert!(url.starts_with("https://www.kleinanzeigen.de/s-suchanfrage.html?"));
        assert!(url.contains("keywords=sony+tv"));
        assert!(url.contains("categoryId=175"));
        assert!(url.contains("minPrice=100.00"));
        assert!(url.contains("maxPrice=500.00"));
        assert!(url.contains("pageNum=2"));
    }
}
