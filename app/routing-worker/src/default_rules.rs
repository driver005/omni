use errors::AppError;
use routing_engine::{RoutingCondition, RoutingRule, RuleSet, SplitWeight};

/// Built-in rule set used when no routing rules file is present.
///
/// Two rules cover the common cases:
///
/// * `stripe-preferred` sends card payments to `stripe` most of the time, keeping `adyen` as a
///   weighted minority and as the fallback.
/// * `always` routes everything else to the first eligible connector slot.
///
/// The built-in set mirrors `routing-rules.json`, so a worker behaves the same with or without
/// the checked-in file.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultRules;

impl DefaultRules {
    /// Builds and validates the default rule set.
    pub fn build() -> Result<RuleSet, AppError> {
        RuleSet::from_rules(vec![
            RoutingRule::new(
                "stripe-preferred",
                "Prefer Stripe for card payments",
                10,
                RoutingCondition::MethodIn(vec!["card".to_owned()]),
                vec![
                    SplitWeight::new("stripe", 80),
                    SplitWeight::new("adyen", 20),
                ],
                vec!["adyen".to_owned()],
            ),
            RoutingRule::new(
                "always",
                "Route to the first eligible connector slot",
                0,
                RoutingCondition::Always,
                vec![SplitWeight::new(SplitWeight::WILDCARD, 1)],
                Vec::new(),
            ),
        ])
    }
}

#[cfg(test)]
mod tests {
    use routing_engine::{RoutingContext, RoutingEngine};

    use super::DefaultRules;
    use crate::slot_registry::SlotRegistry;

    struct Fixtures;

    impl Fixtures {
        fn context(method: &str) -> RoutingContext {
            RoutingContext {
                merchant_id: "merchant-1".to_owned(),
                amount_minor: 1500,
                currency: "USD".to_owned(),
                method: method.to_owned(),
                country: Some("US".to_owned()),
                network: Some("visa".to_owned()),
                issuer_bin_prefix: Some("424242".to_owned()),
            }
        }
    }

    #[test]
    fn default_rules_route_card_payments_to_a_named_connector() {
        let rules = DefaultRules::build().expect("default rules");
        let slots = SlotRegistry::from_rules(&rules);
        let engine = RoutingEngine::new(rules);
        let decision = engine
            .decide(&Fixtures::context("card"), &slots, "task-1")
            .expect("card decision");
        assert!(decision.connector_id == "stripe" || decision.connector_id == "adyen");
        assert!(decision.reason == "rule:stripe-preferred");
    }

    #[test]
    fn default_rules_fall_through_to_the_first_slot() {
        let rules = DefaultRules::build().expect("default rules");
        let slots = SlotRegistry::from_rules(&rules);
        let engine = RoutingEngine::new(rules);
        let decision = engine
            .decide(&Fixtures::context("bank_transfer"), &slots, "task-2")
            .expect("bank decision");
        assert_eq!(decision.connector_id, slots[0].id);
        assert_eq!(decision.branch_index, 0);
        assert_eq!(decision.reason, "rule:always");
    }
}
