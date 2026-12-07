use errors::AppError;

use crate::OutboxEvent;

/// Sink for drained outbox events.
///
/// A dispatch error means the event was *not* delivered; the drainer leaves it pending and
/// retries on the next pass. Errors may mention the event id and type but must never include
/// the payload.
#[async_trait::async_trait]
pub trait Adapter: Send + Sync {
    /// Delivers one event to the external system.
    async fn dispatch(&self, event: &OutboxEvent) -> Result<(), AppError>;
}
