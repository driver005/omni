use routing_engine::{ConnectorSlot, RuleSet, SplitWeight};

/// Derives the connector slot list from the rules that reference connectors.
///
/// A routing worker does not query a connector registry, so the rule file is the source of
/// truth: every named connector in a split or fallback becomes one slot, in first-reference
/// order. A connector's capabilities are the tags its rules require from it, which keeps the
/// synthetic registry consistent with the conditions that will filter it.
///
/// Slot order is stable for a given rule set, and [`routing_engine::RoutingDecision`] branch
/// indexes refer to it, so the orchestrator must order switch branches the same way.
#[derive(Debug, Default, Clone, Copy)]
pub struct SlotRegistry;

impl SlotRegistry {
    /// Builds the slot list referenced by `rules`.
    #[must_use]
    pub fn from_rules(rules: &RuleSet) -> Vec<ConnectorSlot> {
        let mut slots: Vec<ConnectorSlot> = Vec::new();
        for rule in rules.rules() {
            let tags = rule.condition.required_tags();
            let connectors = rule
                .split
                .iter()
                .map(|entry| entry.connector_id.as_str())
                .chain(rule.fallback.iter().map(String::as_str));
            for connector_id in connectors {
                if connector_id == SplitWeight::WILDCARD {
                    continue;
                }
                match slots.iter_mut().find(|slot| slot.id == connector_id) {
                    Some(slot) => Self::extend_capabilities(slot, &tags),
                    None => slots.push(ConnectorSlot::new(
                        connector_id,
                        format!("connector.{connector_id}"),
                        tags.clone(),
                    )),
                }
            }
        }
        slots
    }

    fn extend_capabilities(slot: &mut ConnectorSlot, tags: &[String]) {
        for tag in tags {
            if !slot.capabilities.contains(tag) {
                slot.capabilities.push(tag.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use routing_engine::{RoutingCondition, RoutingRule, RuleSet, SplitWeight};

    use super::SlotRegistry;

    struct Fixtures;

    impl Fixtures {
        fn rules() -> RuleSet {
            RuleSet::from_rules(vec![
                RoutingRule::new(
                    "cards",
                    "cards",
                    10,
                    RoutingCondition::MethodIn(vec!["card".to_owned()]),
                    vec![
                        SplitWeight::new("stripe", 1),
                        SplitWeight::new(SplitWeight::WILDCARD, 1),
                    ],
                    vec!["adyen".to_owned()],
                ),
                RoutingRule::new(
                    "usd",
                    "usd",
                    0,
                    RoutingCondition::CurrencyIn(vec!["USD".to_owned()]),
                    vec![SplitWeight::new("stripe", 1)],
                    Vec::new(),
                ),
            ])
            .expect("rule set")
        }
    }

    #[test]
    fn slots_are_deduped_in_first_reference_order() {
        let slots = SlotRegistry::from_rules(&Fixtures::rules());
        let ids: Vec<&str> = slots.iter().map(|slot| slot.id.as_str()).collect();
        assert_eq!(ids, vec!["stripe", "adyen"]);
    }

    #[test]
    fn capabilities_accumulate_across_rules() {
        let slots = SlotRegistry::from_rules(&Fixtures::rules());
        let stripe = slots
            .iter()
            .find(|slot| slot.id == "stripe")
            .expect("stripe");
        assert!(stripe.advertises("method:card"));
        assert!(stripe.advertises("currency:USD"));
        assert_eq!(stripe.task_type, "connector.stripe");
    }

    #[test]
    fn wildcard_does_not_create_a_slot() {
        let slots = SlotRegistry::from_rules(&Fixtures::rules());
        assert!(slots.iter().all(|slot| slot.id != SplitWeight::WILDCARD));
    }
}
