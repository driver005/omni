use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Public projection of one `payment_attempts` row.
///
/// Never carries ciphertext, key ids or provider payloads: only routing metadata and timestamps a
/// merchant needs to reconcile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentAttemptView {
    /// Attempt id.
    pub id: String,
    /// Connector that handled the attempt.
    pub connector: String,
    /// One-based attempt index per intent.
    pub attempt_index: i32,
    /// Attempt status as stored in `payment_attempts.status`.
    pub status: String,
    /// Provider reference, when the connector returned one.
    pub provider_reference: Option<String>,
    /// Provider error code, when the attempt failed.
    pub error_code: Option<String>,
    /// End-to-end latency in milliseconds, when measured.
    pub latency_ms: Option<i32>,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change time.
    pub updated_at: DateTime<Utc>,
    /// Authorization time.
    pub authorized_at: Option<DateTime<Utc>>,
    /// Capture time.
    pub captured_at: Option<DateTime<Utc>>,
    /// Void time.
    pub voided_at: Option<DateTime<Utc>>,
}
