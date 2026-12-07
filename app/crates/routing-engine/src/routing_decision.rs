use serde::{Deserialize, Serialize};

/// The connector choice produced by a rule.
///
/// This is the only routing output that leaves the worker, and only its
/// [`RoutingDecision::branch_index`] crosses the control plane. The connector id, rule reason,
/// and fallback list stay local and are never logged with context fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutingDecision {
    /// Selected connector identifier.
    pub connector_id: String,
    /// Zero-based index of the selected slot in the order the caller supplied slots.
    ///
    /// This is the value a worker copies into `ControlToken::branch_id`.
    pub branch_index: u32,
    /// Local explanation, for example `rule:stripe-preferred` or `fallback:always`.
    pub reason: String,
    /// Remaining connector ids the caller may try if the selected connector fails.
    pub fallback: Vec<String>,
}
