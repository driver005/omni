use errors::{AppError, ErrorKind};
use sha2::{Digest, Sha256};

use crate::connector_slot::ConnectorSlot;
use crate::routing_condition::RoutingCondition;
use crate::routing_context::RoutingContext;
use crate::routing_decision::RoutingDecision;
use crate::routing_rule::RoutingRule;
use crate::rule_set::RuleSet;

/// Blind routing rules engine.
///
/// The engine is pure: it reads plaintext [`RoutingContext`] values and connector
/// [`ConnectorSlot`] capabilities, and returns a [`RoutingDecision`]. Callers must run it inside
/// the worker, because the context is plaintext.
///
/// Evaluation order:
///
/// 1. Rules are visited by descending priority.
/// 2. A rule applies when it is enabled and its condition matches the context.
/// 3. Slots that do not advertise the tags the condition requires are filtered out.
/// 4. The rule's weighted split picks one eligible connector, deterministically from the
///    idempotency key, so a retried task lands on the same connector.
/// 5. If the split cannot resolve, the rule's fallback list is tried in order.
/// 6. If no rule produces a connector, the decision fails with `UNPROCESSABLE`.
#[derive(Debug, Clone)]
pub struct RoutingEngine {
    rules: RuleSet,
}

impl RoutingEngine {
    /// Creates an engine over an already validated rule set.
    #[must_use]
    pub fn new(rules: RuleSet) -> Self {
        Self { rules }
    }

    /// Creates an engine from raw rules, validating and sorting them first.
    pub fn from_rules(rules: Vec<RoutingRule>) -> Result<Self, AppError> {
        Ok(Self::new(RuleSet::from_rules(rules)?))
    }

    /// The rule set backing this engine.
    #[must_use]
    pub fn rules(&self) -> &RuleSet {
        &self.rules
    }

    /// Chooses one connector for `context`.
    ///
    /// `slots` must be supplied in a stable order; [`RoutingDecision::branch_index`] indexes
    /// that slice, so callers and the orchestrator must agree on it. `idempotency_key` must be
    /// stable per attempt, typically the task id, to keep weighted splits deterministic across
    /// retries.
    pub fn decide(
        &self,
        context: &RoutingContext,
        slots: &[ConnectorSlot],
        idempotency_key: &str,
    ) -> Result<RoutingDecision, AppError> {
        for rule in self.rules.rules() {
            if !rule.is_candidate(context) {
                continue;
            }
            let eligible: Vec<&ConnectorSlot> = slots
                .iter()
                .filter(|slot| Self::is_eligible(slot, &rule.condition))
                .collect();
            if eligible.is_empty() {
                continue;
            }
            if let Some(slot) = Self::pick_weighted(rule, &eligible, idempotency_key) {
                return Ok(RoutingDecision {
                    connector_id: slot.id.clone(),
                    branch_index: Self::branch_index(slots, &slot.id)?,
                    reason: format!("rule:{}", rule.id),
                    fallback: rule.fallback.clone(),
                });
            }
            if let Some(slot) = Self::pick_fallback(rule, &eligible) {
                return Ok(RoutingDecision {
                    connector_id: slot.id.clone(),
                    branch_index: Self::branch_index(slots, &slot.id)?,
                    reason: format!("fallback:{}", rule.id),
                    fallback: rule.fallback.clone(),
                });
            }
        }
        Err(AppError::request(
            ErrorKind::Unprocessable,
            "no eligible connector for routing context",
        ))
    }

    fn is_eligible(slot: &ConnectorSlot, condition: &RoutingCondition) -> bool {
        match condition {
            RoutingCondition::AmountRange { .. } | RoutingCondition::Always => true,
            RoutingCondition::CurrencyIn(currencies) => currencies
                .iter()
                .any(|currency| slot.advertises(&format!("currency:{currency}"))),
            RoutingCondition::MethodIn(methods) => methods
                .iter()
                .any(|method| slot.advertises(&format!("method:{method}"))),
            RoutingCondition::CountryIn(countries) => countries
                .iter()
                .any(|country| slot.advertises(&format!("country:{country}"))),
            RoutingCondition::IssuerBinPrefix(prefix) => {
                slot.advertises_prefix(&format!("bin:{prefix}"))
            }
        }
    }

    fn pick_weighted<'a>(
        rule: &RoutingRule,
        eligible: &[&'a ConnectorSlot],
        idempotency_key: &str,
    ) -> Option<&'a ConnectorSlot> {
        let entries: Vec<(&'a ConnectorSlot, u64)> = rule
            .split
            .iter()
            .filter_map(|entry| {
                entry
                    .resolve(eligible)
                    .map(|slot| (slot, u64::from(entry.weight)))
            })
            .collect();
        let total: u64 = entries.iter().map(|(_, weight)| *weight).sum();
        if total == 0 {
            return None;
        }
        let bucket = u64::from(Self::hash(idempotency_key, &rule.id)) % total;
        let mut cursor = 0_u64;
        for (slot, weight) in entries {
            cursor += weight;
            if bucket < cursor {
                return Some(slot);
            }
        }
        None
    }

    fn pick_fallback<'a>(
        rule: &RoutingRule,
        eligible: &[&'a ConnectorSlot],
    ) -> Option<&'a ConnectorSlot> {
        rule.fallback.iter().find_map(|connector_id| {
            eligible
                .iter()
                .find(|slot| slot.id == *connector_id)
                .copied()
        })
    }

    fn branch_index(slots: &[ConnectorSlot], connector_id: &str) -> Result<u32, AppError> {
        let index = slots
            .iter()
            .position(|slot| slot.id == connector_id)
            .ok_or_else(|| AppError::internal("selected connector is not in the slot list"))?;
        u32::try_from(index)
            .map_err(|_| AppError::internal("connector slot index exceeds the branch limit"))
    }

    fn hash(idempotency_key: &str, rule_id: &str) -> u32 {
        let mut hasher = Sha256::new();
        hasher.update(rule_id.as_bytes());
        hasher.update([0_u8]);
        hasher.update(idempotency_key.as_bytes());
        let digest = hasher.finalize();
        u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]])
    }
}

#[cfg(test)]
mod tests {
    use errors::ErrorKind;

    use super::RoutingEngine;
    use crate::connector_slot::ConnectorSlot;
    use crate::routing_condition::RoutingCondition;
    use crate::routing_context::RoutingContext;
    use crate::routing_rule::RoutingRule;
    use crate::rule_set::RuleSet;
    use crate::split_weight::SplitWeight;

    struct Fixtures;

    impl Fixtures {
        fn context(amount_minor: i64, currency: &str, method: &str) -> RoutingContext {
            RoutingContext {
                merchant_id: "merchant-1".to_owned(),
                amount_minor,
                currency: currency.to_owned(),
                method: method.to_owned(),
                country: Some("US".to_owned()),
                network: Some("visa".to_owned()),
                issuer_bin_prefix: Some("424242".to_owned()),
            }
        }

        fn slot(id: &str, capabilities: &[&str]) -> ConnectorSlot {
            ConnectorSlot::new(
                id,
                format!("connector.{id}"),
                capabilities
                    .iter()
                    .map(|capability| (*capability).to_owned())
                    .collect(),
            )
        }

        fn rule(
            id: &str,
            priority: i32,
            condition: RoutingCondition,
            split: Vec<SplitWeight>,
            fallback: &[&str],
        ) -> RoutingRule {
            RoutingRule::new(
                id,
                format!("{id} rule"),
                priority,
                condition,
                split,
                fallback.iter().map(|item| (*item).to_owned()).collect(),
            )
        }

        fn engine(rules: Vec<RoutingRule>) -> RoutingEngine {
            RoutingEngine::new(RuleSet::from_rules(rules).expect("valid rule set"))
        }
    }

    #[test]
    fn amount_range_selects_matching_rule() {
        let engine = Fixtures::engine(vec![
            Fixtures::rule(
                "large",
                10,
                RoutingCondition::AmountRange {
                    min: 1000,
                    max: 10_000,
                },
                vec![SplitWeight::new("stripe", 1)],
                &[],
            ),
            Fixtures::rule(
                "any",
                0,
                RoutingCondition::Always,
                vec![SplitWeight::new("adyen", 1)],
                &[],
            ),
        ]);
        let slots = vec![Fixtures::slot("stripe", &[]), Fixtures::slot("adyen", &[])];

        let small = engine
            .decide(&Fixtures::context(500, "USD", "card"), &slots, "task-1")
            .expect("small decision");
        assert_eq!(small.connector_id, "adyen");
        assert_eq!(small.reason, "rule:any");

        let large = engine
            .decide(&Fixtures::context(5000, "USD", "card"), &slots, "task-1")
            .expect("large decision");
        assert_eq!(large.connector_id, "stripe");
        assert_eq!(large.reason, "rule:large");
    }

    #[test]
    fn currency_and_method_filters_select_capable_slot() {
        let currency_engine = Fixtures::engine(vec![Fixtures::rule(
            "usd",
            10,
            RoutingCondition::CurrencyIn(vec!["USD".to_owned()]),
            vec![SplitWeight::new(SplitWeight::WILDCARD, 1)],
            &[],
        )]);
        let currency_slots = vec![
            Fixtures::slot("adyen", &["currency:EUR", "method:card"]),
            Fixtures::slot("stripe", &["currency:USD", "method:card"]),
        ];
        let currency_decision = currency_engine
            .decide(
                &Fixtures::context(1500, "USD", "card"),
                &currency_slots,
                "task-2",
            )
            .expect("currency decision");
        assert_eq!(currency_decision.connector_id, "stripe");
        assert_eq!(currency_decision.branch_index, 1);

        let method_engine = Fixtures::engine(vec![Fixtures::rule(
            "bank",
            10,
            RoutingCondition::MethodIn(vec!["bank_transfer".to_owned()]),
            vec![SplitWeight::new(SplitWeight::WILDCARD, 1)],
            &[],
        )]);
        let method_slots = vec![
            Fixtures::slot("stripe", &["currency:USD", "method:card"]),
            Fixtures::slot("worldpay", &["currency:USD", "method:bank_transfer"]),
        ];
        let method_decision = method_engine
            .decide(
                &Fixtures::context(1500, "USD", "bank_transfer"),
                &method_slots,
                "task-3",
            )
            .expect("method decision");
        assert_eq!(method_decision.connector_id, "worldpay");
        assert_eq!(method_decision.branch_index, 1);
    }

    #[test]
    fn higher_priority_rule_wins() {
        let engine = Fixtures::engine(vec![
            Fixtures::rule(
                "high",
                100,
                RoutingCondition::Always,
                vec![SplitWeight::new("stripe", 1)],
                &[],
            ),
            Fixtures::rule(
                "low",
                1,
                RoutingCondition::Always,
                vec![SplitWeight::new("adyen", 1)],
                &[],
            ),
        ]);
        let slots = vec![Fixtures::slot("stripe", &[]), Fixtures::slot("adyen", &[])];
        let decision = engine
            .decide(&Fixtures::context(100, "USD", "card"), &slots, "task-4")
            .expect("decision");
        assert_eq!(decision.connector_id, "stripe");
        assert_eq!(decision.branch_index, 0);
        assert_eq!(decision.reason, "rule:high");
    }

    #[test]
    fn weighted_split_is_deterministic_for_a_key() {
        let engine = Fixtures::engine(vec![Fixtures::rule(
            "split",
            1,
            RoutingCondition::Always,
            vec![SplitWeight::new("stripe", 1), SplitWeight::new("adyen", 1)],
            &[],
        )]);
        let slots = vec![Fixtures::slot("stripe", &[]), Fixtures::slot("adyen", &[])];

        let expected = engine
            .decide(&Fixtures::context(100, "USD", "card"), &slots, "retry-key")
            .expect("decision")
            .connector_id;
        for _ in 0..25 {
            let again = engine
                .decide(&Fixtures::context(100, "USD", "card"), &slots, "retry-key")
                .expect("decision");
            assert_eq!(again.connector_id, expected);
        }

        let mut seen = std::collections::BTreeSet::new();
        for index in 0..64 {
            let key = format!("task-{index}");
            let decision = engine
                .decide(&Fixtures::context(100, "USD", "card"), &slots, &key)
                .expect("decision");
            seen.insert(decision.connector_id);
        }
        assert_eq!(seen.len(), 2, "both weighted branches must be reachable");
    }

    #[test]
    fn fallback_order_is_respected() {
        let engine = Fixtures::engine(vec![Fixtures::rule(
            "unavailable",
            1,
            RoutingCondition::Always,
            vec![SplitWeight::new("missing", 1)],
            &["adyen", "stripe"],
        )]);
        let slots = vec![Fixtures::slot("stripe", &[]), Fixtures::slot("adyen", &[])];
        let decision = engine
            .decide(&Fixtures::context(100, "USD", "card"), &slots, "task-5")
            .expect("fallback decision");
        assert_eq!(decision.connector_id, "adyen");
        assert_eq!(decision.branch_index, 1);
        assert_eq!(decision.reason, "fallback:unavailable");
        assert_eq!(
            decision.fallback,
            vec!["adyen".to_owned(), "stripe".to_owned()]
        );
    }

    #[test]
    fn no_eligible_connector_is_an_error() {
        let engine = Fixtures::engine(vec![Fixtures::rule(
            "jpy",
            1,
            RoutingCondition::CurrencyIn(vec!["JPY".to_owned()]),
            vec![SplitWeight::new("stripe", 1)],
            &[],
        )]);
        let slots = vec![Fixtures::slot("stripe", &["currency:USD"])];
        let error = engine
            .decide(&Fixtures::context(100, "USD", "card"), &slots, "task-6")
            .expect_err("no eligible connector");
        assert_eq!(error.kind(), ErrorKind::Unprocessable);
    }
}
