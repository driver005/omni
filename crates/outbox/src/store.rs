use errors::AppError;

use crate::OutboxEvent;

/// Durable storage for outbox events.
///
/// Implementations keep append order so a drain observes events in the order they were
/// produced, and only `mark_dispatched` removes an event from the pending set.
#[async_trait::async_trait]
pub trait OutboxStore: Send + Sync {
    /// Appends one event. Called inside the caller's transaction in SQL-backed stores.
    async fn append(&self, event: &OutboxEvent) -> Result<(), AppError>;

    /// Returns undelivered events in append order, up to `limit`.
    async fn pending(&self, limit: usize) -> Result<Vec<OutboxEvent>, AppError>;

    /// Marks an event delivered. Returns `false` when the id is unknown.
    async fn mark_dispatched(&self, event_id: &str) -> Result<bool, AppError>;

    /// Marks several events delivered, returning how many ids were recognized.
    ///
    /// The default implementation calls [`OutboxStore::mark_dispatched`] once per id. SQL
    /// stores override it with a single statement.
    async fn mark_dispatched_many(&self, event_ids: &[String]) -> Result<u64, AppError> {
        let mut marked = 0u64;
        for event_id in event_ids {
            if self.mark_dispatched(event_id).await? {
                marked = marked.saturating_add(1);
            }
        }
        Ok(marked)
    }
}
