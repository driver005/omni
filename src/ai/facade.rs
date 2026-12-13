use std::fmt::Write as _;
use std::sync::{Arc, Mutex, MutexGuard};

use sha2::{Digest, Sha256};

use crate::ai::analysis::Analysis;
use crate::ai::analyst::PriceAnalyst;
use crate::ai::cache::ExtractionCache;
use crate::ai::cli::CliAnalyst;
use crate::ai::deal_score::DealScore;
use crate::ai::extracted_item::ExtractedItem;
use crate::ai::heuristic::HeuristicAnalyst;
use crate::ai::local_server::LocalServerAnalyst;
use crate::config::AiConfig;
use crate::error::AppError;

/// Analyst used by the pipeline: picks a provider, caches extractions and degrades gracefully.
///
/// Any backend failure falls back to [`HeuristicAnalyst`], so a broken local model never blocks a
/// crawl. Extraction results are cached by SHA-256 of title plus description, bounded to
/// [`ExtractionCache::LIMIT`] entries.
pub struct Analyst {
    backend: Arc<dyn PriceAnalyst>,
    fallback: HeuristicAnalyst,
    cache: Mutex<ExtractionCache>,
}

impl Analyst {
    /// Builds the analyst for the configured provider.
    ///
    /// `server` talks to an OpenAI-compatible endpoint, `cli` runs `AI_CLI`, everything else
    /// (including `heuristic`) stays local. A server client that cannot be built also degrades to
    /// the heuristic instead of failing boot.
    #[must_use]
    pub fn from_config(config: &AiConfig) -> Self {
        let provider = config.provider().trim().to_ascii_lowercase();
        match provider.as_str() {
            "server" => match LocalServerAnalyst::new(config) {
                Ok(server) => Self::with_backend(Arc::new(server)),
                Err(error) => {
                    tracing::warn!(%error, "local AI server unavailable, using heuristic");
                    Self::with_backend(Arc::new(HeuristicAnalyst))
                }
            },
            "cli" => Self::with_backend(Arc::new(CliAnalyst::new(config))),
            other => {
                if other != "heuristic" {
                    tracing::warn!(provider = other, "unknown AI provider, using heuristic");
                }
                Self::with_backend(Arc::new(HeuristicAnalyst))
            }
        }
    }

    /// Builds the analyst around an explicit backend. Used by the factory above and by tests.
    fn with_backend(backend: Arc<dyn PriceAnalyst>) -> Self {
        Self {
            backend,
            fallback: HeuristicAnalyst,
            cache: Mutex::new(ExtractionCache::new(ExtractionCache::LIMIT)),
        }
    }

    /// Full analysis for one listing.
    ///
    /// # Errors
    ///
    /// Returns an AI error only when even the heuristic cannot produce an item, which cannot
    /// happen for text input; the backend error itself is swallowed by the fallback.
    pub async fn analyse(
        &self,
        title: &str,
        description: &str,
        listing_price_cents: i64,
        prices: &[i64],
    ) -> Result<Analysis, AppError> {
        let extracted = self.extract(title, description).await?;
        let fair = self.estimate(&extracted, prices);
        let summary = self.summarize(&extracted, listing_price_cents, &fair);
        let red_flags = self.red_flags(listing_price_cents, description, &fair);
        let deal_score = DealScore::new(listing_price_cents, &fair).value();
        Ok(Analysis::new(
            extracted, summary, deal_score, fair, red_flags,
        ))
    }

    /// Locks the cache, recovering from a poisoned mutex instead of panicking.
    fn lock_cache(&self) -> MutexGuard<'_, ExtractionCache> {
        self.cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[async_trait::async_trait]
impl PriceAnalyst for Analyst {
    async fn extract(&self, title: &str, description: &str) -> Result<ExtractedItem, AppError> {
        let key = cache_key(title, description);
        if let Some(cached) = self.lock_cache().get(&key) {
            return Ok(cached);
        }
        match self.backend.extract(title, description).await {
            Ok(item) => {
                self.lock_cache().insert(key, item.clone());
                Ok(item)
            }
            Err(error) => {
                tracing::warn!(%error, "AI extraction failed, using heuristic");
                let item = self.fallback.analyze(title, description);
                self.lock_cache().insert(key, item.clone());
                Ok(item)
            }
        }
    }
}

/// SHA-256 over title, a separator byte and description, hex encoded.
fn cache_key(title: &str, description: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(title.as_bytes());
    hasher.update(b"\x00");
    hasher.update(description.as_bytes());
    let digest = hasher.finalize();
    let mut key = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(key, "{byte:02x}");
    }
    key
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use super::{cache_key, Analyst};
    use crate::ai::analyst::PriceAnalyst;
    use crate::ai::extracted_item::ExtractedItem;
    use crate::ai::heuristic::HeuristicAnalyst;
    use crate::error::AppError;

    /// Backend that counts calls, so the cache can be observed.
    struct CountingBackend {
        calls: Arc<AtomicUsize>,
    }

    #[async_trait::async_trait]
    impl PriceAnalyst for CountingBackend {
        async fn extract(
            &self,
            title: &str,
            _description: &str,
        ) -> Result<ExtractedItem, AppError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(ExtractedItem {
                product_name: title.to_owned(),
                category: "unknown".to_owned(),
                ..ExtractedItem::default()
            })
        }
    }

    /// Backend that is always down.
    struct BrokenBackend;

    #[async_trait::async_trait]
    impl PriceAnalyst for BrokenBackend {
        async fn extract(
            &self,
            _title: &str,
            _description: &str,
        ) -> Result<ExtractedItem, AppError> {
            Err(AppError::Ai("backend down".to_owned()))
        }
    }

    #[tokio::test]
    async fn cache_hit_avoids_second_backend_call() {
        let calls = Arc::new(AtomicUsize::new(0));
        let analyst = Analyst::with_backend(Arc::new(CountingBackend {
            calls: Arc::clone(&calls),
        }));

        let first = analyst
            .extract("Sony WH-1000XM4", "wie neu")
            .await
            .expect("first extraction");
        let second = analyst
            .extract("Sony WH-1000XM4", "wie neu")
            .await
            .expect("cached extraction");

        assert_eq!(first, second);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn different_description_misses_the_cache() {
        let calls = Arc::new(AtomicUsize::new(0));
        let analyst = Analyst::with_backend(Arc::new(CountingBackend {
            calls: Arc::clone(&calls),
        }));

        analyst
            .extract("Sony WH-1000XM4", "wie neu")
            .await
            .expect("first extraction");
        analyst
            .extract("Sony WH-1000XM4", "defekt")
            .await
            .expect("second extraction");

        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn backend_error_falls_back_to_heuristic() {
        let analyst = Analyst::with_backend(Arc::new(BrokenBackend));
        let item = analyst
            .extract("Sony WH-1000XM4 Kopfhörer", "wie neu")
            .await
            .expect("heuristic fallback");
        assert_eq!(item.product_name, "Sony WH-1000XM4");
        assert_eq!(item.category, "headphones");
    }

    #[tokio::test]
    async fn analyse_combines_summary_score_and_flags() {
        let analyst = Analyst::with_backend(Arc::new(HeuristicAnalyst));
        let analysis = analyst
            .analyse(
                "Sony WH-1000XM4 Kopfhörer",
                "Nur Vorkasse, kein PayPal.",
                10_000,
                &[20_000, 30_000],
            )
            .await
            .expect("analysis");

        assert!((analysis.deal_score - 0.4).abs() < f64::EPSILON);
        assert_eq!(analysis.fair_price.median_cents, 25_000);
        assert!(analysis.summary.contains("Sony WH-1000XM4"));
        assert!(
            analysis
                .red_flags
                .iter()
                .any(|flag| flag.contains("Vorkasse")),
            "{:?}",
            analysis.red_flags
        );
    }

    #[test]
    fn cache_key_is_stable_and_field_aware() {
        let same = cache_key("Sony WH-1000XM4", "wie neu");
        assert_eq!(same, cache_key("Sony WH-1000XM4", "wie neu"));
        assert_eq!(same.len(), 64);
        assert_ne!(same, cache_key("Sony WH-1000XM4", "defekt"));
        assert_ne!(same, cache_key("SonyWH-1000XM4", " wie neu"));
    }
}
