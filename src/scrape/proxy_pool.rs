use std::sync::RwLock;
use std::time::{Duration, Instant};

use wreq::Client;
use wreq_util::Emulation;

/// User agent used while validating proxies.
const VALIDATION_AGENT: &str = "kleinanzeigen-bot/0.1 (proxy validation)";

use crate::error::AppError;

/// Public proxy list sources.
///
/// These are community-maintained files of `host:port` entries. They are untrusted: any proxy can
/// log, modify or block traffic, so only public pages are ever fetched through them and credentials
/// are never sent.
pub const DEFAULT_SOURCES: &[&str] = &[
    "https://raw.githubusercontent.com/TheSpeedX/PROXY-List/master/http.txt",
    "https://raw.githubusercontent.com/monosans/proxy-list/main/proxies/http.txt",
    "https://raw.githubusercontent.com/clarketm/proxy-list/master/proxy-list-raw.txt",
    "https://raw.githubusercontent.com/roosterkid/openproxylist/main/HTTPS_RAW.txt",
];

/// Canary that only answers with a search page when the proxy is usable for this site.
const CANARY: &str = "https://www.kleinanzeigen.de/s-suchanfrage.html?keywords=test";

/// A rotating pool of validated proxies.
pub struct ProxyPool {
    sources: Vec<String>,
    working: RwLock<Vec<String>>,
    cursor: RwLock<usize>,
    download: Client,
    validated_at: RwLock<Option<Instant>>,
    max_candidates: usize,
    revalidate_after: Duration,
}

impl ProxyPool {
    /// Builds an empty pool over the default sources.
    ///
    /// # Errors
    ///
    /// Returns a request error when the validation client cannot be built.
    pub fn new(sources: Vec<String>) -> Result<Self, AppError> {
        let download = Client::builder()
            .timeout(Duration::from_secs(8))
            .user_agent(VALIDATION_AGENT)
            .build()
            .map_err(|error| AppError::BadRequest(error.to_string()))?;
        Ok(Self {
            sources: if sources.is_empty() {
                DEFAULT_SOURCES
                    .iter()
                    .map(|value| (*value).to_owned())
                    .collect()
            } else {
                sources
            },
            working: RwLock::new(Vec::new()),
            cursor: RwLock::new(0),
            download,
            validated_at: RwLock::new(None),
            max_candidates: std::env::var("SCRAPER_PROXY_CANDIDATES")
                .ok()
                .and_then(|value| value.trim().parse().ok())
                .unwrap_or(120),
            revalidate_after: Duration::from_secs(30 * 60),
        })
    }

    /// Number of proxies that passed validation.
    #[must_use]
    pub fn len(&self) -> usize {
        self.working.read().map(|list| list.len()).unwrap_or(0)
    }

    /// Whether the pool currently holds no usable proxy.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Refreshes the pool when it is empty or older than the revalidation window.
    ///
    /// # Errors
    ///
    /// Returns an error only when every source fails to download; an empty validation result is
    /// not an error, it simply leaves the pool empty.
    pub async fn refresh_if_stale(&self) -> Result<usize, AppError> {
        let fresh = self
            .validated_at
            .read()
            .ok()
            .and_then(|value| *value)
            .is_some_and(|at| at.elapsed() < self.revalidate_after);
        if fresh && !self.is_empty() {
            return Ok(self.len());
        }
        self.refresh().await
    }

    /// Downloads every source, parses candidates, validates them and keeps the working set.
    ///
    /// # Errors
    ///
    /// Returns an error when no source could be downloaded.
    pub async fn refresh(&self) -> Result<usize, AppError> {
        let mut candidates = Vec::new();
        let mut downloaded = false;
        for source in &self.sources {
            match self.download.get(source).send().await {
                Ok(response) if response.status().is_success() => {
                    if let Ok(text) = response.text().await {
                        downloaded = true;
                        candidates.extend(parse_proxy_list(&text));
                    }
                }
                Ok(response) => {
                    tracing::debug!(source, status = %response.status(), "proxy source rejected");
                }
                Err(error) => tracing::debug!(source, %error, "proxy source failed"),
            }
        }
        if !downloaded {
            return Err(AppError::BadRequest(
                "no proxy source could be downloaded".to_owned(),
            ));
        }
        candidates.sort();
        candidates.dedup();
        candidates.truncate(self.max_candidates);
        tracing::info!(candidates = candidates.len(), "validating free proxies");

        let mut handles = Vec::new();
        for proxy in candidates {
            handles.push(tokio::spawn(async move {
                if validates(&proxy).await {
                    Some(proxy)
                } else {
                    None
                }
            }));
        }
        let mut working = Vec::new();
        for handle in handles {
            if let Ok(Some(proxy)) = handle.await {
                working.push(proxy);
            }
        }
        if let Ok(mut guard) = self.working.write() {
            *guard = working.clone();
        }
        if let Ok(mut at) = self.validated_at.write() {
            *at = Some(Instant::now());
        }
        if let Ok(mut cursor) = self.cursor.write() {
            *cursor = 0;
        }
        tracing::info!(working = working.len(), "free proxy pool refreshed");
        Ok(working.len())
    }

    /// Returns the next proxy in round-robin order.
    #[must_use]
    pub fn next(&self) -> Option<String> {
        let list = self.working.read().ok()?;
        if list.is_empty() {
            return None;
        }
        let mut cursor = self.cursor.write().ok()?;
        let proxy = list[*cursor % list.len()].clone();
        *cursor = cursor.wrapping_add(1);
        Some(proxy)
    }

    /// Drops a proxy that failed a real request.
    pub fn mark_bad(&self, proxy: &str) {
        if let Ok(mut list) = self.working.write() {
            list.retain(|candidate| candidate != proxy);
        }
    }
}

/// Parses `host:port` entries from a list file, ignoring schemes, comments and junk.
#[must_use]
pub fn parse_proxy_list(text: &str) -> Vec<String> {
    let mut proxies = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let candidate = line
            .trim_start_matches("http://")
            .trim_start_matches("https://")
            .trim_end_matches('/')
            .split_whitespace()
            .next()
            .unwrap_or_default();
        if valid_host_port(candidate) {
            proxies.push(candidate.to_owned());
        }
    }
    proxies
}

fn valid_host_port(candidate: &str) -> bool {
    let Some((host, port)) = candidate.rsplit_once(':') else {
        return false;
    };
    if host.is_empty() || host.len() > 64 {
        return false;
    }
    if !host
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-'))
    {
        return false;
    }
    matches!(port.parse::<u16>(), Ok(value) if value > 0)
}

async fn validates(proxy: &str) -> bool {
    let Ok(url) = wreq::Proxy::all(format!("http://{proxy}")) else {
        return false;
    };
    let Ok(client) = Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent(VALIDATION_AGENT)
        .emulation(Emulation::Chrome149)
        .proxy(url)
        .build()
    else {
        return false;
    };
    match client.get(CANARY).send().await {
        Ok(response) if response.status().is_success() => response
            .text()
            .await
            .map(|body| body.contains("srchresult") || body.contains("aditem"))
            .unwrap_or(false),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_proxy_list, ProxyPool};

    #[test]
    fn parses_common_list_formats() {
        let text = "# comment\n1.2.3.4:8080\nhttp://5.6.7.8:3128/\nhttps://9.9.9.9:443\njunk\n1.2.3.4\n1.2.3.4:99999\n";
        let proxies = parse_proxy_list(text);
        assert_eq!(
            proxies,
            vec![
                "1.2.3.4:8080".to_owned(),
                "5.6.7.8:3128".to_owned(),
                "9.9.9.9:443".to_owned()
            ]
        );
    }

    #[test]
    fn rejects_malformed_entries() {
        assert!(parse_proxy_list(":8080").is_empty());
        assert!(parse_proxy_list("host:notaport").is_empty());
        assert!(parse_proxy_list("host:0").is_empty());
    }

    #[test]
    fn rotates_and_drops() {
        let pool =
            ProxyPool::new(vec!["https://example.invalid/list.txt".to_owned()]).expect("pool");
        {
            let mut working = pool.working.write().expect("lock");
            *working = vec!["a:1".to_owned(), "b:2".to_owned()];
        }
        assert_eq!(pool.next().as_deref(), Some("a:1"));
        assert_eq!(pool.next().as_deref(), Some("b:2"));
        assert_eq!(pool.next().as_deref(), Some("a:1"));
        pool.mark_bad("a:1");
        assert_eq!(pool.next().as_deref(), Some("b:2"));
        assert_eq!(pool.len(), 1);
    }
}
