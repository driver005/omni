use crate::{Rule, RuleContext, RuleDecision, RuleEvaluator, RuleSet};

/// Deny-overrides evaluator over a fixed [`RuleSet`].
#[derive(Debug, Clone, Default)]
pub struct StaticRules {
    rules: RuleSet,
}

impl StaticRules {
    /// Creates an evaluator over a rule set.
    #[must_use]
    pub fn new(rules: RuleSet) -> Self {
        Self { rules }
    }

    /// Creates an evaluator with no rules, which answers `Unknown` for everything.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Appends one rule.
    #[must_use]
    pub fn with_rule(mut self, rule: Rule) -> Self {
        self.rules.push(rule);
        self
    }

    /// The wrapped rule set.
    #[must_use]
    pub fn rules(&self) -> &RuleSet {
        &self.rules
    }

    /// Number of rules.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Whether there are no rules.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }
}

impl RuleEvaluator for StaticRules {
    fn evaluate(&self, context: &RuleContext) -> RuleDecision {
        self.rules.evaluate(context)
    }
}

#[cfg(test)]
mod tests {
    use super::StaticRules;
    use crate::{Rule, RuleContext, RuleDecision, RuleEvaluator, RuleSet};

    #[test]
    fn empty_rules_answer_unknown() {
        let evaluator = StaticRules::empty();
        assert_eq!(
            evaluator.evaluate(&RuleContext::new("user:alice", "read", "doc-1")),
            RuleDecision::Unknown
        );
        assert!(evaluator.is_empty());
    }

    #[test]
    fn subject_glob_allow_is_applied() {
        let evaluator =
            StaticRules::new(RuleSet::new()).with_rule(Rule::allow("user:*", "read", "doc-?"));
        assert_eq!(
            evaluator.evaluate(&RuleContext::new("user:alice", "read", "doc-1")),
            RuleDecision::Allow
        );
        assert_eq!(
            evaluator.evaluate(&RuleContext::new("user:alice", "read", "doc-12")),
            RuleDecision::Unknown
        );
    }

    #[test]
    fn explicit_deny_beats_broad_allow() {
        let evaluator = StaticRules::new(
            RuleSet::new()
                .with_rule(Rule::allow("user:*", "*", "*"))
                .with_rule(Rule::deny("user:mallory", "write", "doc-*")),
        );

        assert_eq!(
            evaluator.evaluate(&RuleContext::new("user:mallory", "write", "doc-1")),
            RuleDecision::Deny
        );
        assert_eq!(
            evaluator.evaluate(&RuleContext::new("user:mallory", "read", "doc-1")),
            RuleDecision::Allow
        );
    }

    #[test]
    fn unrelated_action_is_unknown() {
        let evaluator =
            StaticRules::new(RuleSet::new().with_rule(Rule::allow("user:*", "read", "*")));
        assert_eq!(
            evaluator.evaluate(&RuleContext::new("user:alice", "delete", "doc-1")),
            RuleDecision::Unknown
        );
        assert_eq!(evaluator.len(), 1);
    }
}
