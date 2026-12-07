use errors::AppError;

use crate::routing_rule::RoutingRule;
use crate::rule_set::RuleSet;

/// Builder for a validated [`RuleSet`].
///
/// Construction is fallible because a rule set must sort cleanly: duplicate ids or priorities
/// and structurally invalid rules are rejected at build time, not at decision time.
#[derive(Debug, Clone, Default)]
pub struct RuleSetBuilder {
    rules: Vec<RoutingRule>,
}

impl RuleSetBuilder {
    /// Creates an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends one rule.
    #[must_use]
    pub fn rule(mut self, rule: RoutingRule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Appends every rule from `rules`.
    #[must_use]
    pub fn rules(mut self, rules: impl IntoIterator<Item = RoutingRule>) -> Self {
        self.rules.extend(rules);
        self
    }

    /// Validates and builds the set.
    pub fn build(self) -> Result<RuleSet, AppError> {
        RuleSet::from_rules(self.rules)
    }
}

#[cfg(test)]
mod tests {
    use super::RuleSetBuilder;
    use crate::routing_condition::RoutingCondition;
    use crate::routing_rule::RoutingRule;
    use crate::split_weight::SplitWeight;

    #[test]
    fn builder_validates_and_sorts() {
        let set = RuleSetBuilder::new()
            .rule(RoutingRule::new(
                "low",
                "low",
                1,
                RoutingCondition::Always,
                vec![SplitWeight::new("stripe", 1)],
                Vec::new(),
            ))
            .rule(RoutingRule::new(
                "high",
                "high",
                9,
                RoutingCondition::Always,
                vec![SplitWeight::new("adyen", 1)],
                Vec::new(),
            ))
            .build()
            .expect("rule set");
        assert_eq!(set.rules()[0].id, "high");
    }

    #[test]
    fn builder_rejects_duplicate_priority() {
        let rules = vec![
            RoutingRule::new(
                "one",
                "one",
                1,
                RoutingCondition::Always,
                vec![SplitWeight::new("stripe", 1)],
                Vec::new(),
            ),
            RoutingRule::new(
                "two",
                "two",
                1,
                RoutingCondition::Always,
                vec![SplitWeight::new("adyen", 1)],
                Vec::new(),
            ),
        ];
        assert!(RuleSetBuilder::new().rules(rules).build().is_err());
    }
}
