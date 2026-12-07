use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Public projection of one mandate.
///
/// Ciphertext and key material never appear here; only routing metadata and lifecycle state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MandateView {
    /// Mandate id.
    pub id: String,
    /// Owning merchant id.
    pub merchant_id: String,
    /// Customer the mandate belongs to.
    pub customer_id: String,
    /// Connector that stores the mandate.
    pub connector: String,
    /// Lifecycle status as stored in `mandates.status`.
    pub status: String,
    /// Mandate type as stored in `mandates.mandate_type`.
    pub mandate_type: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last state change time.
    pub updated_at: DateTime<Utc>,
    /// Revocation time, when revoked.
    pub revoked_at: Option<DateTime<Utc>>,
}
