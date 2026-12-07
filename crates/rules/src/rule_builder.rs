use crate::{Glob, Rule, RuleDecision};

/// Builder for [`Rule`].
#[derive(Debug, Clone)]
pub struct RuleBuilder {
    decision: RuleDecision,
    subject: Glob,
    action: Glob,
    resource: Glob,
}

impl Default for RuleBuilder {
    fn default() -> Self {
        Self {
            decision: RuleDecision::Allow,
            subject: Glob::any(),
            action: Glob::any(),
            resource: Glob::any(),
        }
    }
}

impl RuleBuilder {
    /// Starts with an allow rule that matches everything.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the effect.
    #[must_use]
    pub fn decision(mut self, decision: RuleDecision) -> Self {
        self.decision = decision;
        self
    }

    /// Sets the subject pattern.
    #[must_use]
    pub fn subject(mut self, pattern: impl Into<String>) -> Self {
        self.subject = Glob::new(pattern);
        self
    }

    /// Sets the action pattern.
    #[must_use]
    pub fn action(mut self, pattern: impl Into<String>) -> Self {
        self.action = Glob::new(pattern);
        self
    }

    /// Sets the resource pattern.
    #[must_use]
    pub fn resource(mut self, pattern: impl Into<String>) -> Self {
        self.resource = Glob::new(pattern);
        self
    }

    /// Builds the rule.
    #[must_use]
    pub fn build(self) -> Rule {
        Rule::new(
            self.decision,
            self.subject.pattern(),
            self.action.pattern(),
            self.resource.pattern(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::RuleBuilder;
    use crate::{RuleContext, RuleDecision};

    #[test]
    fn defaults_allow_everything() {
        let rule = RuleBuilder::new().build();
        assert_eq!(rule.decision(), RuleDecision::Allow);
        assert!(rule.matches(&RuleContext::new("anyone", "anything", "anywhere")));
    }

    #[test]
    fn patterns_are_applied() {
        let rule = RuleBuilder::new()
            .decision(RuleDecision::Deny)
            .subject("guest:*")
            .action("write")
            .resource("*")
            .build();

        assert!(rule.matches(&RuleContext::new("guest:1", "write", "doc")));
        assert!(!rule.matches(&RuleContext::new("user:1", "write", "doc")));
    }
}
