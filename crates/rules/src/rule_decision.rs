/// Three-valued authorization decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleDecision {
    /// Explicitly permitted.
    Allow,
    /// Explicitly forbidden.
    Deny,
    /// No rule matched, or the solver could not force an answer.
    Unknown,
}

impl RuleDecision {
    /// Stable string used in audit records.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => "ALLOW",
            Self::Deny => "DENY",
            Self::Unknown => "UNKNOWN",
        }
    }

    /// Whether the decision permits the action.
    #[must_use]
    pub fn permits(&self) -> bool {
        matches!(self, Self::Allow)
    }
}

#[cfg(test)]
mod tests {
    use super::RuleDecision;

    #[test]
    fn only_allow_permits() {
        assert!(RuleDecision::Allow.permits());
        assert!(!RuleDecision::Deny.permits());
        assert!(!RuleDecision::Unknown.permits());
    }

    #[test]
    fn text_forms_are_stable() {
        assert_eq!(RuleDecision::Allow.as_str(), "ALLOW");
        assert_eq!(RuleDecision::Deny.as_str(), "DENY");
        assert_eq!(RuleDecision::Unknown.as_str(), "UNKNOWN");
    }
}
