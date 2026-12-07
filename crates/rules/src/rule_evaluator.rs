use crate::{RuleContext, RuleDecision};

/// Pluggable authorization decision engine.
pub trait RuleEvaluator: Send + Sync {
    /// Decides one context.
    fn evaluate(&self, context: &RuleContext) -> RuleDecision;
}
