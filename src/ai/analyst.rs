use crate::ai::analysis::Analysis;
use crate::ai::deal_score::DealScore;
use crate::ai::extracted_item::ExtractedItem;
use crate::ai::fair_price::FairPrice;
use crate::error::AppError;

/// Payment and shipping phrases that regularly precede fraud on classifieds.
const RED_FLAG_PHRASES: [(&str, &str); 4] = [
    (
        "paypal freunde",
        "Zahlung per PayPal Freunde verlangt – kein Käuferschutz.",
    ),
    ("vorkasse", "Vorkasse verlangt – Zahlung ohne Käuferschutz."),
    (
        "versand nur",
        "Versand nur eingeschränkt – Bedingungen genau prüfen.",
    ),
    ("kein versand", "Kein Versand – nur Abholung möglich."),
];

/// Analysis surface used by the crawl pipeline.
///
/// Only [`PriceAnalyst::extract`] needs a model. The remaining methods are pure and
/// deterministic, so every provider, including [`crate::ai::HeuristicAnalyst`], inherits them.
#[async_trait::async_trait]
pub trait PriceAnalyst: Send + Sync {
    /// Extracts the canonical product for a listing title and description.
    ///
    /// # Errors
    ///
    /// Returns an AI error when the backend fails and no heuristic result is available.
    async fn extract(&self, title: &str, description: &str) -> Result<ExtractedItem, AppError>;

    /// Combines extraction, market range, summary and red flags into one record.
    ///
    /// This is the pure, synchronous part of the pipeline; callers pass the product facts they
    /// already extracted so a crawl does not ask the model twice.
    fn analyse(
        &self,
        item: &ExtractedItem,
        description: &str,
        listing_price_cents: i64,
        prices: &[i64],
    ) -> Analysis {
        let fair = self.estimate(item, prices);
        let summary = self.summarize(item, listing_price_cents, &fair);
        let red_flags = self.red_flags(listing_price_cents, description, &fair);
        let deal_score = DealScore::new(listing_price_cents, &fair).value();
        Analysis::new(item.clone(), summary, deal_score, fair, red_flags)
    }

    /// Computes the market range from observed prices in cents.
    ///
    /// The item is accepted so a future provider can restrict comparables to the same product;
    /// the default implementation is pure statistics over `prices`.
    fn estimate(&self, _item: &ExtractedItem, prices: &[i64]) -> FairPrice {
        FairPrice::from_prices(prices)
    }

    /// Builds the German summary comparing the listing price with the market range.
    fn summarize(
        &self,
        item: &ExtractedItem,
        listing_price_cents: i64,
        fair: &FairPrice,
    ) -> String {
        if !fair.is_available() {
            return format!(
                "{}: Angebot für {}, kein Vergleichspreis verfügbar.",
                item.display_name(),
                euros(listing_price_cents)
            );
        }
        let rating = DealScore::new(listing_price_cents, fair).rating();
        format!(
            "{}: Angebot für {}, Marktwert {} bis {} (Median {}, {} Vergleichsangebote). {}.",
            item.display_name(),
            euros(listing_price_cents),
            euros(fair.low_cents),
            euros(fair.high_cents),
            euros(fair.median_cents),
            fair.sample_size,
            rating.label()
        )
    }

    /// Collects fraud signals from the price and the description text.
    fn red_flags(
        &self,
        listing_price_cents: i64,
        description: &str,
        fair: &FairPrice,
    ) -> Vec<String> {
        let mut flags = Vec::new();
        if fair.low_cents > 0 && listing_price_cents > 0 && listing_price_cents < fair.low_cents / 2
        {
            flags.push(
                "Preis liegt unter 50 % des Marktwerts – möglicher Betrug oder Defekt.".to_owned(),
            );
        }
        let lowered = description.to_lowercase();
        for (needle, message) in RED_FLAG_PHRASES {
            if lowered.contains(needle) {
                flags.push(message.to_owned());
            }
        }
        if description.trim().is_empty() {
            flags.push("Keine Beschreibung vorhanden.".to_owned());
        }
        flags
    }
}

/// Formats cents as German euros without grouping, for example `129900` as `1299,00 €`.
fn euros(cents: i64) -> String {
    let unsigned = cents.unsigned_abs();
    let sign = if cents < 0 { "-" } else { "" };
    format!("{sign}{},{:02} €", unsigned / 100, unsigned % 100)
}

#[cfg(test)]
mod tests {
    use super::{euros, PriceAnalyst};
    use crate::ai::extracted_item::ExtractedItem;
    use crate::ai::fair_price::FairPrice;
    use crate::ai::heuristic::HeuristicAnalyst;

    fn item() -> ExtractedItem {
        ExtractedItem {
            product_name: "Sony WH-1000XM4".to_owned(),
            category: "headphones".to_owned(),
            ..ExtractedItem::default()
        }
    }

    fn fair() -> FairPrice {
        FairPrice {
            low_cents: 15_000,
            high_cents: 25_000,
            median_cents: 20_000,
            sample_size: 12,
        }
    }

    #[test]
    fn estimate_uses_observed_prices_only() {
        let fair = HeuristicAnalyst.estimate(&item(), &[10_000, 20_000, 30_000]);
        assert_eq!(fair.median_cents, 20_000);
        assert_eq!(fair.sample_size, 3);
    }

    #[test]
    fn summary_reports_range_and_verdict() {
        let summary = HeuristicAnalyst.summarize(&item(), 12_000, &fair());
        assert!(summary.contains("Sony WH-1000XM4"), "{summary}");
        assert!(summary.contains("120,00 €"), "{summary}");
        assert!(summary.contains("Median 200,00 €"), "{summary}");
        assert!(summary.contains("Sehr guter Preis"), "{summary}");
    }

    #[test]
    fn summary_without_comparables_says_so() {
        let summary = HeuristicAnalyst.summarize(&item(), 12_000, &FairPrice::default());
        assert!(summary.contains("kein Vergleichspreis"), "{summary}");
    }

    #[test]
    fn red_flag_for_price_below_half_of_low() {
        let flags = HeuristicAnalyst.red_flags(7_000, "Guter Zustand", &fair());
        assert!(flags.iter().any(|flag| flag.contains("50 %")), "{flags:?}");
    }

    #[test]
    fn no_price_flag_at_half_of_low() {
        let flags = HeuristicAnalyst.red_flags(7_500, "Guter Zustand", &fair());
        assert!(flags.is_empty(), "{flags:?}");
    }

    #[test]
    fn red_flags_for_payment_phrases() {
        let flags = HeuristicAnalyst.red_flags(
            20_000,
            "Nur PayPal Freunde oder Vorkasse. Versand nur per DHL.",
            &fair(),
        );
        assert!(flags.iter().any(|flag| flag.contains("PayPal Freunde")));
        assert!(flags.iter().any(|flag| flag.contains("Vorkasse")));
        assert!(flags.iter().any(|flag| flag.contains("Versand")));
    }

    #[test]
    fn red_flag_for_no_shipping() {
        let flags = HeuristicAnalyst.red_flags(20_000, "Kein Versand, nur Abholung.", &fair());
        assert!(flags.iter().any(|flag| flag.contains("Kein Versand")));
    }

    #[test]
    fn red_flag_for_empty_description() {
        let flags = HeuristicAnalyst.red_flags(20_000, "   ", &fair());
        assert!(flags.iter().any(|flag| flag.contains("Keine Beschreibung")));
    }

    #[test]
    fn euros_are_formatted_german_style() {
        assert_eq!(euros(129_900), "1299,00 €");
        assert_eq!(euros(5), "0,05 €");
        assert_eq!(euros(-150), "-1,50 €");
    }
}
