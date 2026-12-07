use serde::{Deserialize, Serialize};

/// Lifecycle state of one connector attempt for an intent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentAttemptStatus {
    Started,
    RequiresAction,
    Authorized,
    Captured,
    Failed,
    Cancelled,
}

impl PaymentAttemptStatus {
    /// Stable string used in JSON and SQL.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Started => "STARTED",
            Self::RequiresAction => "REQUIRES_ACTION",
            Self::Authorized => "AUTHORIZED",
            Self::Captured => "CAPTURED",
            Self::Failed => "FAILED",
            Self::Cancelled => "CANCELLED",
        }
    }

    /// Parses the SQL/JSON representation.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "STARTED" => Some(Self::Started),
            "REQUIRES_ACTION" => Some(Self::RequiresAction),
            "AUTHORIZED" => Some(Self::Authorized),
            "CAPTURED" => Some(Self::Captured),
            "FAILED" => Some(Self::Failed),
            "CANCELLED" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// Whether the attempt can no longer advance from this state.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Captured | Self::Failed | Self::Cancelled)
    }

    /// Whether the transition table allows `self -> next`.
    #[must_use]
    pub fn can_transition(&self, next: &Self) -> bool {
        match self {
            Self::Started => matches!(
                next,
                Self::RequiresAction | Self::Authorized | Self::Failed | Self::Cancelled
            ),
            Self::RequiresAction => {
                matches!(next, Self::Authorized | Self::Failed | Self::Cancelled)
            }
            Self::Authorized => matches!(next, Self::Captured | Self::Failed | Self::Cancelled),
            Self::Captured | Self::Failed | Self::Cancelled => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PaymentAttemptStatus as Status;

    const ALL: [Status; 6] = [
        Status::Started,
        Status::RequiresAction,
        Status::Authorized,
        Status::Captured,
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
        assert_eq!(Status::parse("PENDING"), None);
    }

    #[test]
    fn terminal_states_are_captured_failed_cancelled() {
        assert!(Status::Captured.is_terminal());
        assert!(Status::Failed.is_terminal());
        assert!(Status::Cancelled.is_terminal());
        assert!(!Status::Started.is_terminal());
        assert!(!Status::Authorized.is_terminal());
    }

    #[test]
    fn started_legal_edges() {
        let from = Status::Started;
        assert!(from.can_transition(&Status::RequiresAction));
        assert!(from.can_transition(&Status::Authorized));
        assert!(from.can_transition(&Status::Failed));
        assert!(from.can_transition(&Status::Cancelled));
    }

    #[test]
    fn started_illegal_edges() {
        let from = Status::Started;
        assert!(!from.can_transition(&Status::Captured));
        assert!(!from.can_transition(&Status::Started));
    }

    #[test]
    fn requires_action_legal_edges() {
        let from = Status::RequiresAction;
        assert!(from.can_transition(&Status::Authorized));
        assert!(from.can_transition(&Status::Failed));
        assert!(from.can_transition(&Status::Cancelled));
    }

    #[test]
    fn requires_action_illegal_edges() {
        let from = Status::RequiresAction;
        assert!(!from.can_transition(&Status::Captured));
        assert!(!from.can_transition(&Status::Started));
        assert!(!from.can_transition(&Status::RequiresAction));
    }

    #[test]
    fn authorized_legal_edges() {
        let from = Status::Authorized;
        assert!(from.can_transition(&Status::Captured));
        assert!(from.can_transition(&Status::Failed));
        assert!(from.can_transition(&Status::Cancelled));
    }

    #[test]
    fn authorized_illegal_edges() {
        let from = Status::Authorized;
        assert!(!from.can_transition(&Status::RequiresAction));
        assert!(!from.can_transition(&Status::Started));
    }

    #[test]
    fn terminal_states_have_no_edges() {
        for terminal in [Status::Captured, Status::Failed, Status::Cancelled] {
            for next in ALL {
                assert!(!terminal.can_transition(&next));
            }
        }
    }
}
