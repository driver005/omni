use std::collections::HashSet;
use std::sync::Mutex;

use errors::AppError;

use crate::{OutboxEvent, OutboxStore};

/// Reference outbox store kept in memory.
///
/// Used by tests and by single-process deployments that accept losing undrained events on
/// restart. Order is append order.
#[derive(Debug, Default)]
pub struct InMemoryOutboxStore {
    events: Mutex<Vec<OutboxEvent>>,
    dispatched: Mutex<HashSet<String>>,
}

impl InMemoryOutboxStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn events(&self) -> Result<std::sync::MutexGuard<'_, Vec<OutboxEvent>>, AppError> {
        self.events
            .lock()
            .map_err(|_| AppError::internal("outbox store lock poisoned"))
    }

    fn dispatched(&self) -> Result<std::sync::MutexGuard<'_, HashSet<String>>, AppError> {
        self.dispatched
            .lock()
            .map_err(|_| AppError::internal("outbox dispatch lock poisoned"))
    }
}

#[async_trait::async_trait]
impl OutboxStore for InMemoryOutboxStore {
    async fn append(&self, event: &OutboxEvent) -> Result<(), AppError> {
        let mut events = self.events()?;
        if events
            .iter()
            .any(|known| known.event_id() == event.event_id())
        {
            return Ok(());
        }
        events.push(event.clone());
        Ok(())
    }

    async fn pending(&self, limit: usize) -> Result<Vec<OutboxEvent>, AppError> {
        let dispatched = self.dispatched()?;
        let events = self.events()?;
        Ok(events
            .iter()
            .filter(|event| !dispatched.contains(event.event_id()))
            .take(limit)
            .cloned()
            .collect())
    }

    async fn mark_dispatched(&self, event_id: &str) -> Result<bool, AppError> {
        let known = self
            .events()?
            .iter()
            .any(|event| event.event_id() == event_id);
        if !known {
            return Ok(false);
        }
        self.dispatched()?.insert(event_id.to_owned());
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::InMemoryOutboxStore;
    use crate::{OutboxEventBuilder, OutboxStore};

    fn event(event_type: &str) -> crate::OutboxEvent {
        OutboxEventBuilder::new()
            .event_type(event_type)
            .build()
            .expect("event builds")
    }

    #[tokio::test]
    async fn append_is_idempotent_by_event_id() {
        let store = InMemoryOutboxStore::new();
        let item = event("a");

        store.append(&item).await.expect("first append");
        store.append(&item).await.expect("duplicate append");

        assert_eq!(store.pending(10).await.expect("pending").len(), 1);
    }

    #[tokio::test]
    async fn mark_dispatched_reports_unknown_ids() {
        let store = InMemoryOutboxStore::new();
        assert!(!store.mark_dispatched("missing").await.expect("mark"));
    }
}
