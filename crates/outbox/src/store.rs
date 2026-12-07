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
}
