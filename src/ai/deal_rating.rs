/// Human-readable verdict derived from a deal score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DealRating {
    /// Listing sits at 70 % of the median or below.
    Great,
    /// Listing sits between 70 % and 90 % of the median.
    Fair,
    /// Listing sits above 90 % of the median.
    High,
}

impl DealRating {
    /// Maps a price-to-median ratio onto the three verdicts.
    ///
    /// A ratio of `1.0` means the listing costs exactly the median.
    #[must_use]
    pub fn from_score(score: f64) -> Self {
        if score <= 0.7 {
            Self::Great
        } else if score <= 0.9 {
            Self::Fair
        } else {
            Self::High
        }
    }

    /// German label used in summaries.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Great => "Sehr guter Preis",
            Self::Fair => "Fairer Preis",
            Self::High => "Zu teuer",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DealRating;

    #[test]
    fn great_deal_threshold_is_seventy_percent() {
        assert_eq!(DealRating::from_score(0.5), DealRating::Great);
        assert_eq!(DealRating::from_score(0.7), DealRating::Great);
    }

    #[test]
    fn fair_threshold_ends_at_ninety_percent() {
        assert_eq!(DealRating::from_score(0.71), DealRating::Fair);
        assert_eq!(DealRating::from_score(0.9), DealRating::Fair);
    }

    #[test]
    fn above_ninety_percent_is_expensive() {
        assert_eq!(DealRating::from_score(0.91), DealRating::High);
        assert_eq!(DealRating::from_score(2.0), DealRating::High);
    }

    #[test]
    fn labels_are_german() {
        assert_eq!(DealRating::Great.label(), "Sehr guter Preis");
        assert_eq!(DealRating::High.label(), "Zu teuer");
    }
}
