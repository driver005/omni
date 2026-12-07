use serde::{Deserialize, Serialize};

/// Lifecycle state of a payment intent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentIntentStatus {
    RequiresPaymentMethod,
    RequiresConfirmation,
    Processing,
    RequiresAction,
    Authorized,
    Captured,
    Cancelled,
    Failed,
}

impl PaymentIntentStatus {
    /// Stable string used in JSON and SQL.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::RequiresPaymentMethod => "REQUIRES_PAYMENT_METHOD",
            Self::RequiresConfirmation => "REQUIRES_CONFIRMATION",
            Self::Processing => "PROCESSING",
            Self::RequiresAction => "REQUIRES_ACTION",
            Self::Authorized => "AUTHORIZED",
            Self::Captured => "CAPTURED",
            Self::Cancelled => "CANCELLED",
            Self::Failed => "FAILED",
        }
    }

    /// Parses the SQL/JSON representation.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "REQUIRES_PAYMENT_METHOD" => Some(Self::RequiresPaymentMethod),
            "REQUIRES_CONFIRMATION" => Some(Self::RequiresConfirmation),
            "PROCESSING" => Some(Self::Processing),
            "REQUIRES_ACTION" => Some(Self::RequiresAction),
            "AUTHORIZED" => Some(Self::Authorized),
            "CAPTURED" => Some(Self::Captured),
            "CANCELLED" => Some(Self::Cancelled),
            "FAILED" => Some(Self::Failed),
            _ => None,
        }
    }

    /// Whether the intent can no longer advance from this state.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Captured | Self::Cancelled | Self::Failed)
    }

    /// Whether the transition table allows `self -> next`.
    #[must_use]
    pub fn can_transition(&self, next: &Self) -> bool {
        match self {
            Self::RequiresPaymentMethod => matches!(
                next,
                Self::RequiresConfirmation | Self::RequiresAction | Self::Cancelled | Self::Failed
            ),
            Self::RequiresConfirmation => matches!(
                next,
                Self::Processing
                    | Self::RequiresAction
                    | Self::Authorized
                    | Self::Cancelled
                    | Self::Failed
            ),
            Self::Processing => matches!(
                next,
                Self::RequiresAction
                    | Self::Authorized
                    | Self::Captured
                    | Self::Cancelled
                    | Self::Failed
            ),
            Self::RequiresAction => matches!(
                next,
                Self::Processing | Self::Authorized | Self::Cancelled | Self::Failed
            ),
            Self::Authorized => {
                matches!(next, Self::Captured | Self::Cancelled | Self::Failed)
            }
            Self::Captured | Self::Cancelled | Self::Failed => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PaymentIntentStatus as Status;

    const ALL: [Status; 8] = [
        Status::RequiresPaymentMethod,
        Status::RequiresConfirmation,
        Status::Processing,
        Status::RequiresAction,
        Status::Authorized,
        Status::Captured,
        Status::Cancelled,
        Status::Failed,
    ];

    #[test]
    fn as_str_roundtrips_through_parse() {
        for status in ALL {
            assert_eq!(Status::parse(status.as_str()), Some(status));
        }
    }

    #[test]
    fn parse_rejects_unknown_text() {
        assert_eq!(Status::parse("REFUNDED"), None);
        assert_eq!(Status::parse("captured"), None);
    }

    #[test]
    fn terminal_states_are_captured_cancelled_failed() {
        assert!(Status::Captured.is_terminal());
        assert!(Status::Cancelled.is_terminal());
        assert!(Status::Failed.is_terminal());
        assert!(!Status::Authorized.is_terminal());
        assert!(!Status::Processing.is_terminal());
    }

    #[test]
    fn requires_payment_method_legal_edges() {
        let from = Status::RequiresPaymentMethod;
        assert!(from.can_transition(&Status::RequiresConfirmation));
        assert!(from.can_transition(&Status::RequiresAction));
        assert!(from.can_transition(&Status::Cancelled));
        assert!(from.can_transition(&Status::Failed));
    }

    #[test]
    fn requires_payment_method_illegal_edges() {
        let from = Status::RequiresPaymentMethod;
        assert!(!from.can_transition(&Status::Processing));
        assert!(!from.can_transition(&Status::Authorized));
        assert!(!from.can_transition(&Status::Captured));
        assert!(!from.can_transition(&Status::RequiresPaymentMethod));
    }

    #[test]
    fn requires_confirmation_legal_edges() {
        let from = Status::RequiresConfirmation;
        assert!(from.can_transition(&Status::Processing));
        assert!(from.can_transition(&Status::RequiresAction));
        assert!(from.can_transition(&Status::Authorized));
        assert!(from.can_transition(&Status::Cancelled));
        assert!(from.can_transition(&Status::Failed));
    }

    #[test]
    fn requires_confirmation_illegal_edges() {
        let from = Status::RequiresConfirmation;
        assert!(!from.can_transition(&Status::Captured));
        assert!(!from.can_transition(&Status::RequiresPaymentMethod));
    }

    #[test]
    fn processing_legal_edges() {
        let from = Status::Processing;
        assert!(from.can_transition(&Status::RequiresAction));
        assert!(from.can_transition(&Status::Authorized));
        assert!(from.can_transition(&Status::Captured));
        assert!(from.can_transition(&Status::Cancelled));
        assert!(from.can_transition(&Status::Failed));
    }

    #[test]
    fn processing_illegal_edges() {
        let from = Status::Processing;
        assert!(!from.can_transition(&Status::RequiresPaymentMethod));
        assert!(!from.can_transition(&Status::RequiresConfirmation));
        assert!(!from.can_transition(&Status::Processing));
    }

    #[test]
    fn requires_action_legal_edges() {
        let from = Status::RequiresAction;
        assert!(from.can_transition(&Status::Processing));
        assert!(from.can_transition(&Status::Authorized));
        assert!(from.can_transition(&Status::Cancelled));
        assert!(from.can_transition(&Status::Failed));
    }

    #[test]
    fn requires_action_illegal_edges() {
        let from = Status::RequiresAction;
        assert!(!from.can_transition(&Status::Captured));
        assert!(!from.can_transition(&Status::RequiresConfirmation));
    }

    #[test]
    fn authorized_legal_edges() {
        let from = Status::Authorized;
        assert!(from.can_transition(&Status::Captured));
        assert!(from.can_transition(&Status::Cancelled));
        assert!(from.can_transition(&Status::Failed));
    }

    #[test]
    fn authorized_illegal_edges() {
        let from = Status::Authorized;
        assert!(!from.can_transition(&Status::Processing));
        assert!(!from.can_transition(&Status::RequiresAction));
        assert!(!from.can_transition(&Status::Authorized));
    }

    #[test]
    fn terminal_states_have_no_edges() {
        for terminal in [Status::Captured, Status::Cancelled, Status::Failed] {
            for next in ALL {
                assert!(!terminal.can_transition(&next));
            }
        }
    }
}
