use serde::{Deserialize, Serialize};

/// Lifecycle state of a recurring-payment mandate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MandateStatus {
    Pending,
    Active,
    Revoked,
    Expired,
}

impl MandateStatus {
    /// Stable string used in JSON and SQL.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Active => "ACTIVE",
            Self::Revoked => "REVOKED",
            Self::Expired => "EXPIRED",
        }
    }

    /// Parses the SQL/JSON representation.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "PENDING" => Some(Self::Pending),
            "ACTIVE" => Some(Self::Active),
            "REVOKED" => Some(Self::Revoked),
            "EXPIRED" => Some(Self::Expired),
            _ => None,
        }
    }

    /// Whether the mandate can no longer advance from this state.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Revoked | Self::Expired)
    }

    /// Whether the transition table allows `self -> next`.
    #[must_use]
    pub fn can_transition(&self, next: &Self) -> bool {
        match self {
            Self::Pending => matches!(next, Self::Active | Self::Revoked | Self::Expired),
            Self::Active => matches!(next, Self::Revoked | Self::Expired),
            Self::Revoked | Self::Expired => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MandateStatus as Status;

    const ALL: [Status; 4] = [
        Status::Pending,
        Status::Active,
        Status::Revoked,
        Status::Expired,
    ];

    #[test]
    fn as_str_roundtrips_through_parse() {
        for status in ALL {
            assert_eq!(Status::parse(status.as_str()), Some(status));
        }
    }

    #[test]
    fn parse_rejects_unknown_text() {
        assert_eq!(Status::parse("INACTIVE"), None);
    }

    #[test]
    fn terminal_states_are_revoked_and_expired() {
        assert!(Status::Revoked.is_terminal());
        assert!(Status::Expired.is_terminal());
        assert!(!Status::Pending.is_terminal());
        assert!(!Status::Active.is_terminal());
    }

    #[test]
    fn pending_legal_edges() {
        let from = Status::Pending;
        assert!(from.can_transition(&Status::Active));
        assert!(from.can_transition(&Status::Revoked));
        assert!(from.can_transition(&Status::Expired));
    }

    #[test]
    fn pending_illegal_edges() {
        assert!(!Status::Pending.can_transition(&Status::Pending));
    }

    #[test]
    fn active_legal_and_illegal_edges() {
        let from = Status::Active;
        assert!(from.can_transition(&Status::Revoked));
        assert!(from.can_transition(&Status::Expired));
        assert!(!from.can_transition(&Status::Pending));
        assert!(!from.can_transition(&Status::Active));
    }

    #[test]
    fn terminal_states_have_no_edges() {
        for terminal in [Status::Revoked, Status::Expired] {
            for next in ALL {
                assert!(!terminal.can_transition(&next));
            }
        }
    }
}
