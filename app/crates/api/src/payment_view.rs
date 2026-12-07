use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Public projection of one payment intent.
///
/// Ciphertext and key ids never leave the service through this type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentView {
    /// Payment intent id.
    pub id: String,
    /// Owning merchant id.
    pub merchant_id: String,
    /// Lifecycle status as stored in `payment_intents.status`.
    pub status: String,
    /// Number of confirmation attempts started for this intent.
    pub attempt_count: i32,
    /// Orchestrator execution advancing the intent, once confirmed.
    pub workflow_execution_id: Option<String>,
    /// Latest provider-sync execution, when one was started.
    pub sync_execution_id: Option<String>,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last state change time.
    pub updated_at: DateTime<Utc>,
}
