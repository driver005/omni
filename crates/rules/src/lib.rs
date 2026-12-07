//! Three-valued authorization rules: subject / action / resource globs, deny-overrides.
//!
//! [`StaticRules`] is the reference evaluator. `SolverRules` is available behind the `solver`
//! feature and uses Z3 to reason about boolean implications; it is never enabled in tests
//! because it needs the native z3 library at link time.

mod glob;
mod rule;
mod rule_builder;
mod rule_context;
mod rule_decision;
mod rule_evaluator;
mod rule_set;
mod solver_support;
mod static_rules;

pub use glob::Glob;
pub use rule::Rule;
pub use rule_builder::RuleBuilder;
pub use rule_context::RuleContext;
pub use rule_decision::RuleDecision;
pub use rule_evaluator::RuleEvaluator;
pub use rule_set::RuleSet;
pub use static_rules::StaticRules;

#[cfg(feature = "solver")]
pub use solver_support::SolverRules;
