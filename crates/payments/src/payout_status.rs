use serde::{Deserialize, Serialize};

/// Lifecycle state of one merchant payout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PayoutStatus {
    Pending,
    InTransit,
    Paid,
    Failed,
    Cancelled,
}

impl PayoutStatus {
    /// Stable string used in JSON and SQL.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::InTransit => "IN_TRANSIT",
            Self::Paid => "PAID",
            Self::Failed => "FAILED",
            Self::Cancelled => "CANCELLED",
        }
    }

    /// Parses the SQL/JSON representation.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "PENDING" => Some(Self::Pending),
            "IN_TRANSIT" => Some(Self::InTransit),
            "PAID" => Some(Self::Paid),
            "FAILED" => Some(Self::Failed),
            "CANCELLED" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// Whether the payout can no longer advance from this state.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Paid | Self::Failed | Self::Cancelled)
    }

    /// Whether the transition table allows `self -> next`.
    #[must_use]
    pub fn can_transition(&self, next: &Self) -> bool {
        match self {
            Self::Pending => matches!(next, Self::InTransit | Self::Failed | Self::Cancelled),
            Self::InTransit => matches!(next, Self::Paid | Self::Failed),
            Self::Paid | Self::Failed | Self::Cancelled => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PayoutStatus as Status;

    const ALL: [Status; 5] = [
        Status::Pending,
        Status::InTransit,
        Status::Paid,
        Status::Failed,
        Status::Cancelled,
    ];

    #[test]
    fn as_str_roundtrips_through_parse() {
        for status in ALL {
            assert_eq!(Status::parse(status.as_str()), Some(status));
        }
    }

    #[test]
    fn parse_rejects_unknown_text() {
        assert_eq!(Status::parse("SENT"), None);
    }

    #[test]
    fn terminal_states_are_paid_failed_cancelled() {
        assert!(Status::Paid.is_terminal());
        assert!(Status::Failed.is_terminal());
        assert!(Status::Cancelled.is_terminal());
        assert!(!Status::Pending.is_terminal());
        assert!(!Status::InTransit.is_terminal());
    }

    #[test]
    fn pending_legal_edges() {
        let from = Status::Pending;
        assert!(from.can_transition(&Status::InTransit));
        assert!(from.can_transition(&Status::Failed));
        assert!(from.can_transition(&Status::Cancelled));
    }

    #[test]
    fn pending_illegal_edges() {
        let from = Status::Pending;
        assert!(!from.can_transition(&Status::Paid));
        assert!(!from.can_transition(&Status::Pending));
    }

    #[test]
    fn in_transit_legal_and_illegal_edges() {
        let from = Status::InTransit;
        assert!(from.can_transition(&Status::Paid));
        assert!(from.can_transition(&Status::Failed));
        assert!(!from.can_transition(&Status::Pending));
        assert!(!from.can_transition(&Status::Cancelled));
    }

    #[test]
    fn terminal_states_have_no_edges() {
        for terminal in [Status::Paid, Status::Failed, Status::Cancelled] {
            for next in ALL {
                assert!(!terminal.can_transition(&next));
            }
        }
    }
}
