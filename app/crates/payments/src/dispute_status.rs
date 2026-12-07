use serde::{Deserialize, Serialize};

/// Lifecycle state of one dispute opened against a payment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DisputeStatus {
    Opened,
    UnderReview,
    Won,
    Lost,
    Closed,
}

impl DisputeStatus {
    /// Stable string used in JSON and SQL.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Opened => "OPENED",
            Self::UnderReview => "UNDER_REVIEW",
            Self::Won => "WON",
            Self::Lost => "LOST",
            Self::Closed => "CLOSED",
        }
    }

    /// Parses the SQL/JSON representation.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "OPENED" => Some(Self::Opened),
            "UNDER_REVIEW" => Some(Self::UnderReview),
            "WON" => Some(Self::Won),
            "LOST" => Some(Self::Lost),
            "CLOSED" => Some(Self::Closed),
            _ => None,
        }
    }

    /// Whether the dispute can no longer advance from this state.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Closed)
    }

    /// Whether the transition table allows `self -> next`.
    #[must_use]
    pub fn can_transition(&self, next: &Self) -> bool {
        match self {
            Self::Opened => matches!(
                next,
                Self::UnderReview | Self::Won | Self::Lost | Self::Closed
            ),
            Self::UnderReview => matches!(next, Self::Won | Self::Lost | Self::Closed),
            Self::Won | Self::Lost => matches!(next, Self::Closed),
            Self::Closed => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DisputeStatus as Status;

    const ALL: [Status; 5] = [
        Status::Opened,
        Status::UnderReview,
        Status::Won,
        Status::Lost,
        Status::Closed,
    ];

    #[test]
    fn as_str_roundtrips_through_parse() {
        for status in ALL {
            assert_eq!(Status::parse(status.as_str()), Some(status));
        }
    }

    #[test]
    fn parse_rejects_unknown_text() {
        assert_eq!(Status::parse("OPEN"), None);
    }

    #[test]
    fn only_closed_is_terminal() {
        assert!(Status::Closed.is_terminal());
        assert!(!Status::Won.is_terminal());
        assert!(!Status::Lost.is_terminal());
        assert!(!Status::Opened.is_terminal());
    }

    #[test]
    fn opened_legal_edges() {
        let from = Status::Opened;
        assert!(from.can_transition(&Status::UnderReview));
        assert!(from.can_transition(&Status::Won));
        assert!(from.can_transition(&Status::Lost));
        assert!(from.can_transition(&Status::Closed));
    }

    #[test]
    fn opened_illegal_edges() {
        assert!(!Status::Opened.can_transition(&Status::Opened));
    }

    #[test]
    fn under_review_legal_and_illegal_edges() {
        let from = Status::UnderReview;
        assert!(from.can_transition(&Status::Won));
        assert!(from.can_transition(&Status::Lost));
        assert!(from.can_transition(&Status::Closed));
        assert!(!from.can_transition(&Status::Opened));
        assert!(!from.can_transition(&Status::UnderReview));
    }

    #[test]
    fn won_and_lost_only_close() {
        for from in [Status::Won, Status::Lost] {
            assert!(from.can_transition(&Status::Closed));
            assert!(!from.can_transition(&Status::Opened));
            assert!(!from.can_transition(&Status::UnderReview));
            assert!(!from.can_transition(&Status::Won));
            assert!(!from.can_transition(&Status::Lost));
        }
    }

    #[test]
    fn closed_has_no_edges() {
        for next in ALL {
            assert!(!Status::Closed.can_transition(&next));
        }
    }
}
