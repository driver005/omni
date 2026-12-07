use crate::{Rule, RuleContext, RuleDecision};

/// Ordered collection of rules.
///
/// Evaluation is deny-overrides: any matching `Deny` wins, otherwise any matching `Allow`
/// wins, otherwise the answer is `Unknown`. Order is preserved for auditing but does not
/// change the outcome.
#[derive(Debug, Clone, Default)]
pub struct RuleSet {
    rules: Vec<Rule>,
}

impl RuleSet {
    /// Creates an empty set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a set from rules.
    #[must_use]
    pub fn from_rules(rules: Vec<Rule>) -> Self {
        Self { rules }
    }

    /// Appends a rule.
    pub fn push(&mut self, rule: Rule) {
        self.rules.push(rule);
    }

    /// Appends a rule and returns the set, for chained construction.
    #[must_use]
    pub fn with_rule(mut self, rule: Rule) -> Self {
        self.rules.push(rule);
        self
    }

    /// All rules, in insertion order.
    #[must_use]
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// Number of rules.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Whether the set is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Evaluates the context against every rule.
    #[must_use]
    pub fn evaluate(&self, context: &RuleContext) -> RuleDecision {
        let mut allowed = false;
        let mut denied = false;

        for rule in &self.rules {
            if !rule.matches(context) {
                continue;
            }
            match rule.decision() {
                RuleDecision::Deny => denied = true,
                RuleDecision::Allow => allowed = true,
                RuleDecision::Unknown => {}
            }
        }

        if denied {
            RuleDecision::Deny
        } else if allowed {
            RuleDecision::Allow
        } else {
            RuleDecision::Unknown
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RuleSet;
    use crate::{Rule, RuleContext, RuleDecision};

    #[test]
    fn empty_set_is_unknown() {
        let set = RuleSet::new();
        assert_eq!(
            set.evaluate(&RuleContext::new("user", "read", "doc")),
            RuleDecision::Unknown
        );
    }

    #[test]
    fn matching_allow_rule_permits() {
        let set = RuleSet::new().with_rule(Rule::allow("user:*", "read", "doc-*"));
        assert_eq!(
            set.evaluate(&RuleContext::new("user:alice", "read", "doc-1")),
            RuleDecision::Allow
        );
    }

    #[test]
    fn deny_overrides_allow() {
        let set = RuleSet::new()
            .with_rule(Rule::allow("*", "*", "*"))
            .with_rule(Rule::deny("user:bob", "*", "*"));

        assert_eq!(
            set.evaluate(&RuleContext::new("user:bob", "read", "doc-1")),
            RuleDecision::Deny
        );
        assert_eq!(
            set.evaluate(&RuleContext::new("user:alice", "read", "doc-1")),
            RuleDecision::Allow
        );
    }

    #[test]
    fn push_and_accessors_track_size() {
        let mut set = RuleSet::new();
        assert!(set.is_empty());
        set.push(Rule::allow("*", "*", "*"));
        assert_eq!(set.len(), 1);
        assert_eq!(set.rules().len(), 1);
    }
}
