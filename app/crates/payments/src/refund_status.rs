use serde::{Deserialize, Serialize};

/// Lifecycle state of one refund against a captured payment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RefundStatus {
    Pending,
    Succeeded,
    Failed,
}

impl RefundStatus {
    /// Stable string used in JSON and SQL.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Succeeded => "SUCCEEDED",
            Self::Failed => "FAILED",
        }
    }

    /// Parses the SQL/JSON representation.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "PENDING" => Some(Self::Pending),
            "SUCCEEDED" => Some(Self::Succeeded),
            "FAILED" => Some(Self::Failed),
            _ => None,
        }
    }

    /// Whether the refund can no longer advance from this state.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed)
    }

    /// Whether the transition table allows `self -> next`.
    #[must_use]
    pub fn can_transition(&self, next: &Self) -> bool {
        match self {
            Self::Pending => matches!(next, Self::Succeeded | Self::Failed),
            Self::Succeeded | Self::Failed => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RefundStatus as Status;

    const ALL: [Status; 3] = [Status::Pending, Status::Succeeded, Status::Failed];

    #[test]
    fn as_str_roundtrips_through_parse() {
        for status in ALL {
            assert_eq!(Status::parse(status.as_str()), Some(status));
        }
    }

    #[test]
    fn parse_rejects_unknown_text() {
        assert_eq!(Status::parse("REFUNDED"), None);
    }

    #[test]
    fn terminal_states_are_succeeded_and_failed() {
        assert!(Status::Succeeded.is_terminal());
        assert!(Status::Failed.is_terminal());
        assert!(!Status::Pending.is_terminal());
    }

    #[test]
    fn pending_legal_edges() {
        assert!(Status::Pending.can_transition(&Status::Succeeded));
        assert!(Status::Pending.can_transition(&Status::Failed));
    }

    #[test]
    fn pending_illegal_edges() {
        assert!(!Status::Pending.can_transition(&Status::Pending));
    }

    #[test]
    fn terminal_states_have_no_edges() {
        for terminal in [Status::Succeeded, Status::Failed] {
            for next in ALL {
                assert!(!terminal.can_transition(&next));
            }
        }
    }
}
