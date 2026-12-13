use crate::ai::extracted_item::ExtractedItem;
use crate::ai::fair_price::FairPrice;

/// Complete analysis of one listing: what it is, what it should cost and what looks off.
#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    /// Product facts extracted from title and description.
    pub extracted: ExtractedItem,
    /// German one-paragraph summary.
    pub summary: String,
    /// Listing price divided by the market median; `1.0` is exactly the median.
    pub deal_score: f64,
    /// Estimated market range from comparable prices.
    pub fair_price: FairPrice,
    /// Suspicious signals found in the description or price.
    pub red_flags: Vec<String>,
}

impl Analysis {
    /// Assembles an analysis from its already computed parts.
    #[must_use]
    pub fn new(
        extracted: ExtractedItem,
        summary: String,
        deal_score: f64,
        fair_price: FairPrice,
        red_flags: Vec<String>,
    ) -> Self {
        Self {
            extracted,
            summary,
            deal_score,
            fair_price,
            red_flags,
        }
    }
}
