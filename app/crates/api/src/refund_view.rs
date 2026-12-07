use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Public projection of one refund.
///
/// The sealed amount and reason stay in the database; the caller only sees routing
/// metadata and lifecycle state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefundView {
    /// Refund id.
    pub id: String,
    /// Payment intent the refund belongs to.
    pub payment_id: String,
    /// Lifecycle status as stored in `refunds.status`.
    pub status: String,
    /// Orchestrator execution advancing the refund, when one was started.
    pub workflow_execution_id: Option<String>,
    /// Latest provider-sync execution, when one was started.
    pub sync_execution_id: Option<String>,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last state change time.
    pub updated_at: DateTime<Utc>,
}
