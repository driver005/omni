use std::fmt;

use crate::ai::deal_rating::DealRating;
use crate::ai::fair_price::FairPrice;

/// Listing price expressed as a fraction of the market median.
///
/// `1.0` means the listing costs the median, `0.7` means 30 % below it. A missing or
/// non-positive median yields the neutral score `1.0` so callers never divide by zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DealScore(f64);

impl DealScore {
    /// Builds the ratio from a listing price in cents and the estimated market range.
    #[must_use]
    pub fn new(listing_price_cents: i64, fair: &FairPrice) -> Self {
        if !fair.is_available() || listing_price_cents <= 0 {
            return Self(1.0);
        }
        #[allow(clippy::cast_precision_loss)]
        let ratio = listing_price_cents as f64 / fair.median_cents as f64;
        Self(ratio)
    }

    /// Raw ratio, `1.0` being the median price.
    #[must_use]
    pub fn value(self) -> f64 {
        self.0
    }

    /// Verdict for this ratio.
    #[must_use]
    pub fn rating(self) -> DealRating {
        DealRating::from_score(self.0)
    }
}

impl fmt::Display for DealScore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:.2}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::DealScore;
    use crate::ai::deal_rating::DealRating;
    use crate::ai::fair_price::FairPrice;

    fn fair() -> FairPrice {
        FairPrice {
            low_cents: 800,
            high_cents: 1200,
            median_cents: 1000,
            sample_size: 10,
        }
    }

    #[test]
    fn score_is_price_over_median() {
        let score = DealScore::new(700, &fair());
        assert!((score.value() - 0.7).abs() < f64::EPSILON);
        assert_eq!(score.rating(), DealRating::Great);
    }

    #[test]
    fn ninety_percent_is_still_fair() {
        assert_eq!(DealScore::new(900, &fair()).rating(), DealRating::Fair);
    }

    #[test]
    fn expensive_listing_is_high() {
        assert_eq!(DealScore::new(1200, &fair()).rating(), DealRating::High);
    }

    #[test]
    fn missing_market_yields_neutral_score() {
        let score = DealScore::new(500, &FairPrice::default());
        assert!((score.value() - 1.0).abs() < f64::EPSILON);
        assert_eq!(score.rating(), DealRating::High);
    }
}
