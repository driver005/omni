use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use errors::AppError;

use crate::{Adapter, OutboxEvent, OutboxStore};

/// Polling drainer for durable outboxes.
///
/// Unlike [`crate::Outbox`], this drainer is built for a long-running relay: it polls on an
/// interval, caps attempts per event and marks a batch of delivered ids in one store call.
/// Delivery stays ordered; a failing event is left pending and later events in the same pass
/// are not attempted, so nothing overtakes it.
///
/// An event that exhausts its attempt budget is skipped (not deleted) so one poison event
/// cannot stall the relay forever. It stays pending for an operator or a later policy.
pub struct OutboxDispatcher {
    store: Arc<dyn OutboxStore>,
    adapters: Vec<Arc<dyn Adapter>>,
    batch_size: usize,
    poll_interval: Duration,
    max_attempts: u32,
    attempts: Mutex<HashMap<String, u32>>,
}

impl OutboxDispatcher {
    /// Starts building a dispatcher.
    #[must_use]
    pub fn builder() -> crate::OutboxDispatcherBuilder {
        crate::OutboxDispatcherBuilder::new()
    }

    /// Wires the dispatcher from the builder.
    #[must_use]
    pub(crate) fn from_parts(
        store: Arc<dyn OutboxStore>,
        adapters: Vec<Arc<dyn Adapter>>,
        batch_size: usize,
        poll_interval: Duration,
        max_attempts: u32,
    ) -> Self {
        Self {
            store,
            adapters,
            batch_size: batch_size.max(1),
            poll_interval,
            max_attempts: max_attempts.max(1),
            attempts: Mutex::new(HashMap::new()),
        }
    }

    /// Drains one batch, returning how many events were delivered.
    ///
    /// An event is marked dispatched only after every adapter accepted it. On failure the
    /// pass stops, delivered ids collected so far are marked, and the failing event plus
    /// everything after it stay pending for the next pass.
    pub async fn drain_once(&self) -> Result<usize, AppError> {
        let events = self.store.pending(self.batch_size).await?;
        if events.is_empty() {
            return Ok(0);
        }

        let mut delivered = Vec::new();
        for event in events {
            let attempt = self.record_attempt(event.event_id())?;
            if attempt > self.max_attempts {
                tracing::warn!(
                    event_id = event.event_id(),
                    event_type = event.event_type(),
                    attempts = attempt,
                    "outbox event exhausted its attempt budget, leaving it pending"
                );
                continue;
            }

            match self.deliver(&event).await {
                Ok(()) => {
                    self.forget_attempts(event.event_id())?;
                    delivered.push(event.event_id().to_owned());
                }
                Err(error) => {
                    tracing::warn!(
                        event_id = event.event_id(),
                        event_type = event.event_type(),
                        attempt,
                        error = %error,
                        "outbox dispatch failed, event stays pending"
                    );
                    break;
                }
            }
        }

        if !delivered.is_empty() {
            self.store.mark_dispatched_many(&delivered).await?;
            tracing::debug!(delivered = delivered.len(), "outbox batch dispatched");
        }
        Ok(delivered.len())
    }

    /// Drains until `stop` resolves, sleeping `poll_interval` between passes.
    ///
    /// A failed pass is logged and retried; it does not end the loop. The stop future is
    /// polled between passes and while sleeping, so shutdown is prompt.
    pub async fn run_until_cancelled<F>(&self, stop: F) -> Result<(), AppError>
    where
        F: std::future::Future<Output = ()> + Send,
    {
        let stop = stop;
        tokio::pin!(stop);
        loop {
            tokio::select! {
                () = &mut stop => return Ok(()),
                outcome = self.drain_once() => {
                    match outcome {
                        Ok(0) => {}
                        Ok(delivered) => {
                            tracing::debug!(delivered, "outbox dispatcher pass complete");
                        }
                        Err(error) => {
                            tracing::warn!(error = %error, "outbox dispatcher pass failed");
                        }
                    }
                }
            }

            tokio::select! {
                () = &mut stop => return Ok(()),
                () = tokio::time::sleep(self.poll_interval) => {}
            }
        }
    }

    /// Configured batch size.
    #[must_use]
    pub fn batch_size(&self) -> usize {
        self.batch_size
    }

    /// Configured poll interval.
    #[must_use]
    pub fn poll_interval(&self) -> Duration {
        self.poll_interval
    }

    /// Configured per-event attempt budget.
    #[must_use]
    pub fn max_attempts(&self) -> u32 {
        self.max_attempts
    }

    /// Number of adapters wired into this dispatcher.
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

    fn record_attempt(&self, event_id: &str) -> Result<u32, AppError> {
        let mut attempts = self
            .attempts
            .lock()
            .map_err(|_| AppError::internal("outbox attempt lock poisoned"))?;
        let counter = attempts.entry(event_id.to_owned()).or_insert(0);
        *counter = counter.saturating_add(1);
        Ok(*counter)
    }

    fn forget_attempts(&self, event_id: &str) -> Result<(), AppError> {
        self.attempts
            .lock()
            .map_err(|_| AppError::internal("outbox attempt lock poisoned"))?
            .remove(event_id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use errors::AppError;

    use crate::{
        Adapter, InMemoryOutboxStore, OutboxDispatcher, OutboxEvent, OutboxEventBuilder,
        OutboxStore,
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

    fn dispatcher(
        store: Arc<InMemoryOutboxStore>,
        adapter: Arc<RecordingAdapter>,
    ) -> OutboxDispatcher {
        OutboxDispatcher::builder()
            .store(store)
            .adapter(adapter)
            .build()
            .expect("dispatcher builds")
    }

    #[tokio::test]
    async fn drain_once_dispatches_in_append_order() {
        let store = Arc::new(InMemoryOutboxStore::new());
        let adapter = Arc::new(RecordingAdapter::default());
        let dispatcher = dispatcher(store.clone(), adapter.clone());

        let events = vec![event("a"), event("b"), event("c")];
        for item in &events {
            store.append(item).await.expect("append");
        }

        assert_eq!(dispatcher.drain_once().await.expect("drain"), 3);
        let expected: Vec<String> = events.iter().map(|e| e.event_id().to_owned()).collect();
        assert_eq!(adapter.seen(), expected);
        assert!(store.pending(10).await.expect("pending").is_empty());
    }

    #[tokio::test]
    async fn partial_failure_leaves_failing_and_later_events_pending() {
        let store = Arc::new(InMemoryOutboxStore::new());
        let adapter = Arc::new(RecordingAdapter::with_failures(1));
        let dispatcher = dispatcher(store.clone(), adapter.clone());

        store.append(&event("a")).await.expect("append a");
        store.append(&event("b")).await.expect("append b");
        store.append(&event("c")).await.expect("append c");

        assert_eq!(dispatcher.drain_once().await.expect("first pass"), 0);
        assert_eq!(store.pending(10).await.expect("pending").len(), 3);
        assert!(adapter.seen().is_empty());
    }

    #[tokio::test]
    async fn retry_after_adapter_recovers_delivers_everything_once() {
        let store = Arc::new(InMemoryOutboxStore::new());
        let adapter = Arc::new(RecordingAdapter::with_failures(1));
        let dispatcher = dispatcher(store.clone(), adapter.clone());

        store.append(&event("a")).await.expect("append a");
        store.append(&event("b")).await.expect("append b");

        assert_eq!(dispatcher.drain_once().await.expect("failing pass"), 0);
        assert_eq!(dispatcher.drain_once().await.expect("retry pass"), 2);
        assert_eq!(adapter.seen().len(), 2);
        assert!(store.pending(10).await.expect("pending").is_empty());
        assert_eq!(dispatcher.drain_once().await.expect("empty pass"), 0);
    }

    #[tokio::test]
    async fn exhausted_event_is_skipped_without_being_deleted() {
        let store = Arc::new(InMemoryOutboxStore::new());
        let adapter = Arc::new(RecordingAdapter::with_failures(100));
        let dispatcher = OutboxDispatcher::builder()
            .store(store.clone())
            .adapter(adapter)
            .max_attempts(1)
            .build()
            .expect("dispatcher builds");

        store.append(&event("poison")).await.expect("append");
        assert_eq!(dispatcher.drain_once().await.expect("first pass"), 0);
        assert_eq!(dispatcher.drain_once().await.expect("second pass"), 0);
        assert_eq!(store.pending(10).await.expect("pending").len(), 1);
    }

    #[tokio::test]
    async fn run_until_cancelled_stops_on_the_future() {
        let store = Arc::new(InMemoryOutboxStore::new());
        let adapter = Arc::new(RecordingAdapter::default());
        let dispatcher = OutboxDispatcher::builder()
            .store(store.clone())
            .adapter(adapter)
            .poll_interval(Duration::from_millis(1))
            .build()
            .expect("dispatcher builds");

        store.append(&event("a")).await.expect("append");
        dispatcher
            .run_until_cancelled(std::future::ready(()))
            .await
            .expect("loop exits");
    }

    #[test]
    fn builder_defaults_are_relay_friendly() {
        let store = Arc::new(InMemoryOutboxStore::new());
        let dispatcher = OutboxDispatcher::builder()
            .store(store)
            .build()
            .expect("dispatcher builds");

        assert_eq!(dispatcher.batch_size(), 100);
        assert_eq!(dispatcher.poll_interval(), Duration::from_secs(1));
        assert_eq!(dispatcher.max_attempts(), 5);
        assert_eq!(dispatcher.adapter_count(), 0);
    }

    #[test]
    fn builder_requires_a_store() {
        assert!(OutboxDispatcher::builder().build().is_err());
    }
}
