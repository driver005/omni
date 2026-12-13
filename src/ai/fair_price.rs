/// Market price range derived from comparable listings.
///
/// All values are cents. Percentiles use linear interpolation between the two
/// neighbouring observations of the sorted sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FairPrice {
    /// 25th percentile.
    pub low_cents: i64,
    /// 75th percentile.
    pub high_cents: i64,
    /// 50th percentile.
    pub median_cents: i64,
    /// Number of usable observations; non-positive prices are ignored.
    pub sample_size: usize,
}

impl FairPrice {
    /// Computes the range from observed prices in cents.
    ///
    /// Non-positive prices are treated as "no price" and dropped. An empty sample yields the
    /// zero range with `sample_size == 0`, so callers can detect "no comparison available".
    #[must_use]
    pub fn from_prices(prices: &[i64]) -> Self {
        let mut sorted: Vec<i64> = prices.iter().copied().filter(|price| *price > 0).collect();
        if sorted.is_empty() {
            return Self::default();
        }
        sorted.sort_unstable();
        Self {
            low_cents: percentile(&sorted, 0.25),
            high_cents: percentile(&sorted, 0.75),
            median_cents: percentile(&sorted, 0.5),
            sample_size: sorted.len(),
        }
    }

    /// Whether the sample was large enough to describe a market.
    #[must_use]
    pub fn is_available(&self) -> bool {
        self.sample_size > 0 && self.median_cents > 0
    }
}

/// Quantile of an already sorted, non-empty slice.
fn percentile(sorted: &[i64], fraction: f64) -> i64 {
    let last = sorted.len().saturating_sub(1) as f64;
    let position = last * fraction;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let lower = position.floor() as usize;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let upper = position.ceil() as usize;
    let Some(low_value) = sorted.get(lower) else {
        return 0;
    };
    let Some(high_value) = sorted.get(upper) else {
        return *low_value;
    };
    let weight = position - position.floor();
    #[allow(clippy::cast_possible_truncation)]
    let interpolated = (*low_value as f64) + ((*high_value - *low_value) as f64 * weight);
    interpolated.round() as i64
}

#[cfg(test)]
mod tests {
    use super::FairPrice;

    #[test]
    fn empty_sample_yields_zero_range() {
        let fair = FairPrice::from_prices(&[]);
        assert_eq!(fair, FairPrice::default());
        assert_eq!(fair.sample_size, 0);
        assert!(!fair.is_available());
    }

    #[test]
    fn single_price_fills_every_quantile() {
        let fair = FairPrice::from_prices(&[12_500]);
        assert_eq!(fair.low_cents, 12_500);
        assert_eq!(fair.median_cents, 12_500);
        assert_eq!(fair.high_cents, 12_500);
        assert_eq!(fair.sample_size, 1);
        assert!(fair.is_available());
    }

    #[test]
    fn many_prices_use_linear_percentiles() {
        let fair = FairPrice::from_prices(&[400, 100, 300, 200]);
        assert_eq!(fair.low_cents, 175);
        assert_eq!(fair.median_cents, 250);
        assert_eq!(fair.high_cents, 325);
        assert_eq!(fair.sample_size, 4);
    }

    #[test]
    fn unsorted_sample_with_duplicates_is_stable() {
        let fair = FairPrice::from_prices(&[1000, 1000, 2000, 3000, 1000]);
        assert_eq!(fair.median_cents, 1000);
        assert_eq!(fair.low_cents, 1000);
        assert_eq!(fair.high_cents, 2000);
        assert_eq!(fair.sample_size, 5);
    }

    #[test]
    fn zero_prices_are_ignored() {
        let fair = FairPrice::from_prices(&[0, 0, 500]);
        assert_eq!(fair.sample_size, 1);
        assert_eq!(fair.median_cents, 500);
    }
}
