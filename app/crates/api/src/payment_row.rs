use chrono::{DateTime, Utc};

use crate::payment_view::PaymentView;

/// Internal row of `payment_intents`, including routing fields views do not expose.
#[derive(Debug, Clone)]
pub(crate) struct PaymentRow {
    pub(crate) id: uuid::Uuid,
    pub(crate) merchant_id: uuid::Uuid,
    pub(crate) status: String,
    pub(crate) attempt_count: i32,
    pub(crate) result_key_id: String,
    pub(crate) connector_id: String,
    pub(crate) capture_execution_id: Option<uuid::Uuid>,
    pub(crate) void_execution_id: Option<uuid::Uuid>,
    pub(crate) sync_execution_id: Option<uuid::Uuid>,
    pub(crate) workflow_execution_id: Option<uuid::Uuid>,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
}

impl PaymentRow {
    /// Projects the row onto the public view, dropping key ids.
    pub(crate) fn into_view(self) -> PaymentView {
        PaymentView {
            id: self.id.to_string(),
            merchant_id: self.merchant_id.to_string(),
            status: self.status,
            attempt_count: self.attempt_count,
            workflow_execution_id: self.workflow_execution_id.map(|id| id.to_string()),
            sync_execution_id: self.sync_execution_id.map(|id| id.to_string()),
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}
