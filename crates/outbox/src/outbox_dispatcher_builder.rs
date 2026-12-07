use std::sync::Arc;
use std::time::Duration;

use errors::AppError;

use crate::{Adapter, OutboxDispatcher, OutboxStore};

/// Builder for [`OutboxDispatcher`].
///
/// Defaults: batch size 100, poll interval 1s, attempt budget 5, no adapters.
#[derive(Default)]
pub struct OutboxDispatcherBuilder {
    store: Option<Arc<dyn OutboxStore>>,
    adapters: Vec<Arc<dyn Adapter>>,
    batch_size: Option<usize>,
    poll_interval: Option<Duration>,
    max_attempts: Option<u32>,
}

impl OutboxDispatcherBuilder {
    /// Starts an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the backing store.
    #[must_use]
    pub fn store(mut self, store: Arc<dyn OutboxStore>) -> Self {
        self.store = Some(store);
        self
    }

    /// Appends one adapter.
    #[must_use]
    pub fn adapter(mut self, adapter: Arc<dyn Adapter>) -> Self {
        self.adapters.push(adapter);
        self
    }

    /// Caps how many events one pass fetches. Zero is raised to one.
    #[must_use]
    pub fn batch_size(mut self, size: usize) -> Self {
        self.batch_size = Some(size.max(1));
        self
    }

    /// Sets the delay between passes of [`OutboxDispatcher::run_until_cancelled`].
    #[must_use]
    pub fn poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = Some(interval.max(Duration::from_millis(1)));
        self
    }

    /// Sets how many times one event may be attempted before it is skipped.
    #[must_use]
    pub fn max_attempts(mut self, attempts: u32) -> Self {
        self.max_attempts = Some(attempts.max(1));
        self
    }

    /// Builds the dispatcher. A store is required.
    pub fn build(self) -> Result<OutboxDispatcher, AppError> {
        let store = self
            .store
            .ok_or_else(|| AppError::Configuration("outbox store is required".to_owned()))?;
        Ok(OutboxDispatcher::from_parts(
            store,
            self.adapters,
            self.batch_size.unwrap_or(100),
            self.poll_interval.unwrap_or(Duration::from_secs(1)),
            self.max_attempts.unwrap_or(5),
        ))
    }
}
