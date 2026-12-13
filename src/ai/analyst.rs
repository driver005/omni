use crate::error::AppError;

/// Structured facts extracted from one listing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ExtractedItem {
    /// Normalized product name, for example `Sony WH-1000XM4`.
    pub product_name: String,
    /// Category label.
    pub category: String,
    /// Brand, when stated.
    pub brand: Option<String>,
    /// Model, when stated.
    pub model: Option<String>,
}

/// AI surface used by the crawl pipeline.
#[async_trait::async_trait]
pub trait PriceAnalyst: Send + Sync {
    /// Extracts the canonical product for a listing title and description.
    ///
    /// # Errors
    ///
    /// Returns an AI error when the backend fails and no heuristic result is available.
    async fn extract(&self, title: &str, description: &str) -> Result<ExtractedItem, AppError>;
}

/// Deterministic fallback that needs no model.
#[derive(Debug, Default, Clone, Copy)]
pub struct HeuristicAnalyst;

#[async_trait::async_trait]
impl PriceAnalyst for HeuristicAnalyst {
    async fn extract(&self, title: &str, _description: &str) -> Result<ExtractedItem, AppError> {
        let cleaned = title
            .split(['|', '-', ','])
            .next()
            .unwrap_or(title)
            .trim()
            .to_owned();
        Ok(ExtractedItem {
            product_name: cleaned,
            category: "unknown".to_owned(),
            brand: None,
            model: None,
        })
    }
}
