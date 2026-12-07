use errors::AppError;
use serde::{Deserialize, Serialize};

use crate::routing_condition::RoutingCondition;
use crate::routing_context::RoutingContext;
use crate::split_weight::SplitWeight;

/// One routing rule: when its condition matches, choose a connector by weighted split.
///
/// Rules are ordered by descending priority. The first enabled rule whose condition matches and
/// whose slots are available wins, so ordering is explicit and stable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutingRule {
    /// Stable rule identifier, unique inside a rule set.
    pub id: String,
    /// Human-readable name for operations dashboards.
    pub name: String,
    /// Evaluation priority; higher runs first.
    pub priority: i32,
    /// Disabled rules are ignored, but still validated.
    pub enabled: bool,
    /// Predicate over the plaintext routing context.
    pub condition: RoutingCondition,
    /// Weighted connector split, evaluated deterministically per idempotency key.
    pub split: Vec<SplitWeight>,
    /// Connector ids tried in order when the split cannot resolve.
    pub fallback: Vec<String>,
}

impl RoutingRule {
    /// Builds a rule.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        priority: i32,
        condition: RoutingCondition,
        split: Vec<SplitWeight>,
        fallback: Vec<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            priority,
            enabled: true,
            condition,
            split,
            fallback,
        }
    }

    /// Whether the rule participates in evaluation for `context`.
    #[must_use]
    pub fn is_candidate(&self, context: &RoutingContext) -> bool {
        self.enabled && self.condition.matches(context)
    }

    /// Rejects rules that cannot produce a valid decision.
    pub fn validate(&self) -> Result<(), AppError> {
        if self.id.trim().is_empty() {
            return Err(AppError::Configuration(
                "routing rule id must not be empty".to_owned(),
            ));
        }
        if self.name.trim().is_empty() {
            return Err(AppError::Configuration(format!(
                "routing rule {} has an empty name",
                self.id
            )));
        }
        if self.split.is_empty() {
            return Err(AppError::Configuration(format!(
                "routing rule {} has no split entries",
                self.id
            )));
        }
        for entry in &self.split {
            if entry.connector_id.trim().is_empty() {
                return Err(AppError::Configuration(format!(
                    "routing rule {} has an empty connector id",
                    self.id
                )));
            }
            if entry.weight == 0 {
                return Err(AppError::Configuration(format!(
                    "routing rule {} has a zero-weight split entry",
                    self.id
                )));
            }
        }
        if self.fallback.iter().any(|id| id.trim().is_empty()) {
            return Err(AppError::Configuration(format!(
                "routing rule {} has an empty fallback connector",
                self.id
            )));
        }
        self.condition.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::RoutingRule;
    use crate::routing_condition::RoutingCondition;
    use crate::split_weight::SplitWeight;

    #[test]
    fn candidate_requires_enabled_and_matching_condition() {
        let rule = RoutingRule::new(
            "rule-1",
            "Rule one",
            10,
            RoutingCondition::Always,
            vec![SplitWeight::new("stripe", 1)],
            Vec::new(),
        );
        let context = crate::routing_context::RoutingContext::default();
        assert!(rule.is_candidate(&context));

        let mut disabled = rule;
        disabled.enabled = false;
        assert!(!disabled.is_candidate(&context));
    }

    #[test]
    fn validation_rejects_empty_and_zero_weight_rules() {
        let empty_id = RoutingRule::new(
            "",
            "name",
            0,
            RoutingCondition::Always,
            vec![SplitWeight::new("stripe", 1)],
            Vec::new(),
        );
        assert!(empty_id.validate().is_err());

        let zero_weight = RoutingRule::new(
            "rule-1",
            "name",
            0,
            RoutingCondition::Always,
            vec![SplitWeight::new("stripe", 0)],
            Vec::new(),
        );
        assert!(zero_weight.validate().is_err());

        let empty_split = RoutingRule::new(
            "rule-1",
            "name",
            0,
            RoutingCondition::Always,
            Vec::new(),
            Vec::new(),
        );
        assert!(empty_split.validate().is_err());
    }
}
