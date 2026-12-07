use crate::{Glob, RuleContext, RuleDecision};

/// One pattern set with a fixed effect.
///
/// A rule only ever produces `Allow` or `Deny`; `Unknown` is the absence of any match.
#[derive(Debug, Clone)]
pub struct Rule {
    decision: RuleDecision,
    subject: Glob,
    action: Glob,
    resource: Glob,
}

impl Rule {
    /// Starts building a rule. Patterns default to `*`.
    #[must_use]
    pub fn builder() -> crate::RuleBuilder {
        crate::RuleBuilder::new()
    }

    /// Creates an allowing rule for all three patterns.
    #[must_use]
    pub fn allow(
        subject: impl Into<String>,
        action: impl Into<String>,
        resource: impl Into<String>,
    ) -> Self {
        Self::new(RuleDecision::Allow, subject, action, resource)
    }

    /// Creates a denying rule for all three patterns.
    #[must_use]
    pub fn deny(
        subject: impl Into<String>,
        action: impl Into<String>,
        resource: impl Into<String>,
    ) -> Self {
        Self::new(RuleDecision::Deny, subject, action, resource)
    }

    /// Creates a rule with an explicit decision.
    #[must_use]
    pub fn new(
        decision: RuleDecision,
        subject: impl Into<String>,
        action: impl Into<String>,
        resource: impl Into<String>,
    ) -> Self {
        Self {
            decision,
            subject: Glob::new(subject),
            action: Glob::new(action),
            resource: Glob::new(resource),
        }
    }

    /// The effect this rule applies when it matches.
    #[must_use]
    pub fn decision(&self) -> RuleDecision {
        self.decision
    }

    /// Subject pattern.
    #[must_use]
    pub fn subject_pattern(&self) -> &str {
        self.subject.pattern()
    }

    /// Action pattern.
    #[must_use]
    pub fn action_pattern(&self) -> &str {
        self.action.pattern()
    }

    /// Resource pattern.
    #[must_use]
    pub fn resource_pattern(&self) -> &str {
        self.resource.pattern()
    }

    /// Whether all three patterns match the context.
    #[must_use]
    pub fn matches(&self, context: &RuleContext) -> bool {
        self.subject.matches(context.subject())
            && self.action.matches(context.action())
            && self.resource.matches(context.resource())
    }
}

#[cfg(test)]
mod tests {
    use super::Rule;
    use crate::{RuleContext, RuleDecision};

    #[test]
    fn glob_patterns_are_matched_together() {
        let rule = Rule::allow("user:*", "read", "doc-*");
        assert!(rule.matches(&RuleContext::new("user:alice", "read", "doc-1")));
        assert!(!rule.matches(&RuleContext::new("user:alice", "write", "doc-1")));
    }

    #[test]
    fn deny_rule_carries_deny_decision() {
        let rule = Rule::deny("*", "delete", "*");
        assert_eq!(rule.decision(), RuleDecision::Deny);
    }
}
