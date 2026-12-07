use std::sync::Arc;

use errors::AppError;

use crate::{Adapter, OutboxEvent, OutboxStore};

/// Drains pending events into a set of adapters.
///
/// Delivery is strictly ordered: the drain stops at the first failing event so later events
/// cannot overtake it. A failing event stays pending and is retried on the next call.
pub struct Outbox {
    store: Arc<dyn OutboxStore>,
    adapters: Vec<Arc<dyn Adapter>>,
    batch_size: usize,
}

impl Outbox {
    /// Creates a drainer.
    #[must_use]
    pub fn new(store: Arc<dyn OutboxStore>, adapters: Vec<Arc<dyn Adapter>>) -> Self {
        Self {
            store,
            adapters,
            batch_size: 100,
        }
    }

    /// Starts building a drainer.
    #[must_use]
    pub fn builder() -> crate::OutboxBuilder {
        crate::OutboxBuilder::new()
    }

    /// Appends one event through the store.
    pub async fn emit(&self, event: &OutboxEvent) -> Result<(), AppError> {
        self.store.append(event).await
    }

    /// Drains up to the configured batch size, returning how many events were delivered.
    ///
    /// Every adapter must accept an event before it is marked dispatched.
    pub async fn drain(&self) -> Result<usize, AppError> {
        let events = self.store.pending(self.batch_size).await?;
        let mut delivered = 0usize;

        for event in events {
            if let Err(error) = self.deliver(&event).await {
                tracing::warn!(
                    event_id = event.event_id(),
                    event_type = event.event_type(),
                    error = %error,
                    "outbox dispatch failed, event stays pending"
                );
                break;
            }
            self.store.mark_dispatched(event.event_id()).await?;
            delivered += 1;
        }

        if delivered > 0 {
            tracing::debug!(delivered, "outbox drained");
        }
        Ok(delivered)
    }

    /// Overrides how many events one drain pass handles.
    #[must_use]
    pub fn with_batch_size(mut self, size: usize) -> Self {
        self.batch_size = size.max(1);
        self
    }

    /// Number of adapters wired into this drainer.
    #[must_use]
    pub fn adapter_count(&self) -> usize {
        self.adapters.len()
    }

    async fn deliver(&self, event: &OutboxEvent) -> Result<(), AppError> {
        for adapter in &self.adapters {
            adapter.dispatch(event).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use errors::AppError;

    use crate::{
        Adapter, InMemoryOutboxStore, Outbox, OutboxEvent, OutboxEventBuilder, OutboxStore,
    };

    #[derive(Default)]
    struct RecordingAdapter {
        seen: Mutex<Vec<String>>,
        failures_left: Mutex<usize>,
    }

    impl RecordingAdapter {
        fn with_failures(count: usize) -> Self {
            Self {
                seen: Mutex::new(Vec::new()),
                failures_left: Mutex::new(count),
            }
        }

        fn seen(&self) -> Vec<String> {
            self.seen
                .lock()
                .map(|guard| guard.clone())
                .unwrap_or_default()
        }
    }

    #[async_trait::async_trait]
    impl Adapter for RecordingAdapter {
        async fn dispatch(&self, event: &OutboxEvent) -> Result<(), AppError> {
            let mut failures = self
                .failures_left
                .lock()
                .map_err(|_| AppError::internal("failure counter poisoned"))?;
            if *failures > 0 {
                *failures -= 1;
                return Err(AppError::internal("adapter unavailable"));
            }
            drop(failures);
            self.seen
                .lock()
                .map_err(|_| AppError::internal("recording lock poisoned"))?
                .push(event.event_id().to_owned());
            Ok(())
        }
    }

    fn event(event_type: &str) -> OutboxEvent {
        OutboxEventBuilder::new()
            .event_type(event_type)
            .payload("opaque")
            .aggregate_id("agg")
            .build()
            .expect("event builds")
    }

    #[tokio::test]
    async fn drain_preserves_append_order() {
        let store = Arc::new(InMemoryOutboxStore::new());
        let adapter = Arc::new(RecordingAdapter::default());
        let adapters: Vec<Arc<dyn Adapter>> = vec![adapter.clone()];
        let outbox = Outbox::new(store.clone(), adapters);

        let events = vec![event("a"), event("b"), event("c")];
        for item in &events {
            outbox.emit(item).await.expect("append");
        }

        assert_eq!(outbox.drain().await.expect("drain"), 3);
        let expected: Vec<String> = events.iter().map(|e| e.event_id().to_owned()).collect();
        assert_eq!(adapter.seen(), expected);
    }

    #[tokio::test]
    async fn dispatched_events_are_removed() {
        let store = Arc::new(InMemoryOutboxStore::new());
        let adapter = Arc::new(RecordingAdapter::default());
        let outbox = Outbox::new(store.clone(), vec![adapter]);

        outbox.emit(&event("a")).await.expect("append");
        outbox.drain().await.expect("drain");

        assert!(store.pending(10).await.expect("pending").is_empty());
        assert_eq!(outbox.drain().await.expect("second drain"), 0);
    }

    #[tokio::test]
    async fn failure_leaves_event_pending_and_retries() {
        let store = Arc::new(InMemoryOutboxStore::new());
        let adapter = Arc::new(RecordingAdapter::with_failures(1));
        let outbox = Outbox::new(store.clone(), vec![adapter.clone()]);

        outbox.emit(&event("a")).await.expect("append");

        assert_eq!(outbox.drain().await.expect("failing drain"), 0);
        assert_eq!(store.pending(10).await.expect("pending").len(), 1);

        assert_eq!(outbox.drain().await.expect("retry drain"), 1);
        assert!(store.pending(10).await.expect("pending").is_empty());
        assert_eq!(adapter.seen().len(), 1);
    }

    #[tokio::test]
    async fn partial_failure_stops_before_later_events() {
        let store = Arc::new(InMemoryOutboxStore::new());
        let adapter = Arc::new(RecordingAdapter::with_failures(1));
        let outbox = Outbox::new(store.clone(), vec![adapter.clone()]);

        outbox.emit(&event("a")).await.expect("append");
        outbox.emit(&event("b")).await.expect("append");

        assert_eq!(outbox.drain().await.expect("drain"), 0);
        assert_eq!(store.pending(10).await.expect("pending").len(), 2);
    }
}
