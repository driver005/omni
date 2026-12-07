//! Blind routing rules engine.
//!
//! The engine maps a plaintext [`RoutingContext`] to one connector and one branch index. It runs
//! only inside connector-aware workers: the control plane never sees the context, the connector
//! choice, or the rule reason.
//!
//! # Model
//!
//! * A [`RuleSet`] holds priority-ordered [`RoutingRule`]s. Duplicate priorities and invalid
//!   rules are rejected when the set is built, so evaluation is deterministic.
//! * Each rule has a [`RoutingCondition`], a weighted [`SplitWeight`] list, and a fallback list.
//! * [`ConnectorSlot`]s advertise capability tags. Rules translate their condition into
//!   `currency:`, `country:`, `method:`, and `bin:` tags, and slots that do not advertise them
//!   are filtered out before selection.
//! * Weighted splits hash the caller's idempotency key, so a retried task selects the same
//!   connector even though no state is stored.
//!
//! ```ignore
//! let engine = RoutingEngine::new(RuleSet::from_rules(rules)?);
//! let decision = engine.decide(&context, &slots, task_id)?;
//! // decision.branch_index becomes ControlToken.branch_id inside the worker.
//! ```

mod connector_slot;
mod routing_condition;
mod routing_context;
mod routing_decision;
mod routing_engine;
mod routing_rule;
mod rule_set;
mod rule_set_builder;
mod split_weight;

pub use connector_slot::ConnectorSlot;
pub use routing_condition::RoutingCondition;
pub use routing_context::RoutingContext;
pub use routing_decision::RoutingDecision;
pub use routing_engine::RoutingEngine;
pub use routing_rule::RoutingRule;
pub use rule_set::RuleSet;
pub use rule_set_builder::RuleSetBuilder;
pub use split_weight::SplitWeight;
