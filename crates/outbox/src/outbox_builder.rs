use std::sync::Arc;

use errors::AppError;

use crate::{Adapter, Outbox, OutboxStore};

/// Builder for [`Outbox`].
#[derive(Default)]
pub struct OutboxBuilder {
    store: Option<Arc<dyn OutboxStore>>,
    adapters: Vec<Arc<dyn Adapter>>,
    batch_size: Option<usize>,
}

impl OutboxBuilder {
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

    /// Caps how many events one drain pass handles. Defaults to 100.
    #[must_use]
    pub fn batch_size(mut self, size: usize) -> Self {
        self.batch_size = Some(size);
        self
    }

    /// Builds the drainer.
    pub fn build(self) -> Result<Outbox, AppError> {
        let store = self
            .store
            .ok_or_else(|| AppError::Configuration("outbox store is required".to_owned()))?;
        let mut outbox = Outbox::new(store, self.adapters);
        if let Some(size) = self.batch_size {
            outbox = outbox.with_batch_size(size);
        }
        Ok(outbox)
    }
}
