use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::AppError;

/// Structured facts extracted from one listing.
///
/// The JSON shape is the contract every backend must answer with:
///
/// ```json
/// {
///   "product_name": "Sony WH-1000XM4",
///   "category": "headphones",
///   "brand": "Sony",
///   "model": "WH-1000XM4",
///   "condition": "wie neu",
///   "key_specs": { "farbe": "schwarz" }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ExtractedItem {
    /// Normalized product name: brand plus model, without marketing words.
    #[serde(default)]
    pub product_name: String,
    /// Category label such as `tv`, `laptop` or `unknown`.
    #[serde(default)]
    pub category: String,
    /// Brand, when stated.
    #[serde(default)]
    pub brand: Option<String>,
    /// Model, when stated.
    #[serde(default)]
    pub model: Option<String>,
    /// Condition, when stated.
    #[serde(default)]
    pub condition: Option<String>,
    /// Technical facts that were actually stated, for example `{"zoll": "55 Zoll"}`.
    #[serde(default)]
    pub key_specs: BTreeMap<String, String>,
}

impl ExtractedItem {
    /// Parses one JSON object into an item, normalizing empty fields.
    ///
    /// # Errors
    ///
    /// Returns an AI error when the text is not valid JSON or carries no product name.
    pub fn from_json(text: &str) -> Result<Self, AppError> {
        let mut item: Self = serde_json::from_str(text)
            .map_err(|error| AppError::Ai(format!("malformed extraction JSON: {error}")))?;
        item.normalize()?;
        Ok(item)
    }

    /// Name shown in summaries, with a safe fallback for unexpected empty input.
    #[must_use]
    pub fn display_name(&self) -> &str {
        if self.product_name.is_empty() {
            "Unbenanntes Produkt"
        } else {
            &self.product_name
        }
    }

    /// Trims every field, drops empty options and rejects a missing product name.
    fn normalize(&mut self) -> Result<(), AppError> {
        self.product_name = self.product_name.trim().to_owned();
        if self.product_name.is_empty() {
            return Err(AppError::Ai(
                "extraction JSON has no product_name".to_owned(),
            ));
        }
        self.category = self.category.trim().to_lowercase();
        if self.category.is_empty() {
            self.category = "unknown".to_owned();
        }
        self.brand = self.brand.take().filter(|value| !value.trim().is_empty());
        self.model = self.model.take().filter(|value| !value.trim().is_empty());
        self.condition = self
            .condition
            .take()
            .filter(|value| !value.trim().is_empty());
        self.key_specs
            .retain(|key, value| !key.trim().is_empty() && !value.trim().is_empty());
        Ok(())
    }
}
