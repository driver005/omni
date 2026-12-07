use std::collections::HashSet;

use errors::AppError;

use crate::routing_rule::RoutingRule;

/// Validated, priority-ordered collection of routing rules.
///
/// The set is always sorted by descending priority with rule id as the tie-break, so decision
/// evaluation does not depend on file order beyond that. Duplicate priorities are rejected
/// because they would make "first match wins" depend on incidental ordering.
#[derive(Debug, Clone, Default)]
pub struct RuleSet {
    rules: Vec<RoutingRule>,
}

impl RuleSet {
    /// Creates an empty set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Validates and sorts `rules` into a set.
    pub fn from_rules(rules: Vec<RoutingRule>) -> Result<Self, AppError> {
        let mut set = Self { rules };
        set.sort_and_validate()?;
        Ok(set)
    }

    /// Validates every rule, rejects duplicate ids and priorities, then sorts by priority.
    pub fn sort_and_validate(&mut self) -> Result<(), AppError> {
        let mut ids = HashSet::new();
        let mut priorities = HashSet::new();
        for rule in &self.rules {
            rule.validate()?;
            if !ids.insert(rule.id.clone()) {
                return Err(AppError::Configuration(format!(
                    "duplicate routing rule id {}",
                    rule.id
                )));
            }
            if !priorities.insert(rule.priority) {
                return Err(AppError::Configuration(format!(
                    "duplicate routing rule priority {}",
                    rule.priority
                )));
            }
        }
        self.rules.sort_by(|left, right| {
            right
                .priority
                .cmp(&left.priority)
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(())
    }

    /// Rules in evaluation order.
    #[must_use]
    pub fn rules(&self) -> &[RoutingRule] {
        &self.rules
    }

    /// Number of rules.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Whether the set has no rules.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::RuleSet;
    use crate::routing_condition::RoutingCondition;
    use crate::routing_rule::RoutingRule;
    use crate::split_weight::SplitWeight;

    struct Fixtures;

    impl Fixtures {
        fn rule(id: &str, priority: i32) -> RoutingRule {
            RoutingRule::new(
                id,
                "fixture rule",
                priority,
                RoutingCondition::Always,
                vec![SplitWeight::new("stripe", 1)],
                Vec::new(),
            )
        }
    }

    #[test]
    fn sorts_by_priority_descending() {
        let set = RuleSet::from_rules(vec![Fixtures::rule("low", 1), Fixtures::rule("high", 10)])
            .expect("rule set");
        let ids: Vec<&str> = set.rules().iter().map(|rule| rule.id.as_str()).collect();
        assert_eq!(ids, vec!["high", "low"]);
        assert_eq!(set.len(), 2);
        assert!(!set.is_empty());
    }

    #[test]
    fn duplicate_priority_is_rejected() {
        let error = RuleSet::from_rules(vec![Fixtures::rule("one", 5), Fixtures::rule("two", 5)])
            .expect_err("duplicate priority");
        assert!(error.to_string().contains("priority"));
    }

    #[test]
    fn duplicate_rule_id_is_rejected() {
        let error = RuleSet::from_rules(vec![Fixtures::rule("same", 1), Fixtures::rule("same", 2)])
            .expect_err("duplicate id");
        assert!(error.to_string().contains("rule id"));
    }

    #[test]
    fn zero_weight_rule_is_rejected() {
        let mut rule = Fixtures::rule("bad", 0);
        rule.split = vec![SplitWeight::new("stripe", 0)];
        assert!(RuleSet::from_rules(vec![rule]).is_err());
    }
}
