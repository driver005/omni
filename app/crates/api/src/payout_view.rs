use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Public projection of one payout.
///
/// Destination, amount and metadata stay sealed; the caller sees routing and lifecycle state only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PayoutView {
    /// Payout id.
    pub id: String,
    /// Owning merchant id.
    pub merchant_id: String,
    /// Lifecycle status as stored in `payouts.status`.
    pub status: String,
    /// Connector that handles the payout.
    pub connector_id: String,
    /// Execution that created the payout.
    pub workflow_execution_id: Option<String>,
    /// Execution that cancelled the payout, when one was started.
    pub cancel_execution_id: Option<String>,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last state change time.
    pub updated_at: DateTime<Utc>,
    /// Cancellation time, when canceled.
    pub canceled_at: Option<DateTime<Utc>>,
}
