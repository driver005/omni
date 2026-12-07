use std::collections::BTreeMap;
use std::sync::Mutex;

use errors::AppError;
use uuid::Uuid;

use crate::{ExecutionEvent, HistoryStore};

/// In-memory [`HistoryStore`] used by tests and single-process runs.
///
/// Events are grouped by execution and kept in append order, which is also sequence order
/// because appends must increase the sequence.
#[derive(Debug, Default)]
pub struct InMemoryHistoryStore {
    events: Mutex<BTreeMap<Uuid, Vec<ExecutionEvent>>>,
}

impl InMemoryHistoryStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn events(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, BTreeMap<Uuid, Vec<ExecutionEvent>>>, AppError> {
        self.events
            .lock()
            .map_err(|_| AppError::internal("execution history lock poisoned"))
    }
}

#[async_trait::async_trait]
impl HistoryStore for InMemoryHistoryStore {
    async fn append(&self, event: &ExecutionEvent) -> Result<(), AppError> {
        let mut histories = self.events()?;
        let history = histories.entry(event.execution_id()).or_default();

        if history
            .iter()
            .any(|known| known.sequence() == event.sequence())
        {
            return Err(AppError::conflict(format!(
                "execution event sequence {} already exists",
                event.sequence()
            )));
        }
        if history
            .last()
            .is_some_and(|last| event.sequence() <= last.sequence())
        {
            return Err(AppError::conflict(format!(
                "execution event sequence {} must increase past {}",
                event.sequence(),
                history.last().map_or(0, |last| last.sequence())
            )));
        }

        history.push(event.clone());
        Ok(())
    }

    async fn read(&self, execution_id: Uuid) -> Result<Vec<ExecutionEvent>, AppError> {
        Ok(self
            .events()?
            .get(&execution_id)
            .cloned()
            .unwrap_or_default())
    }

    async fn latest_sequence(&self, execution_id: Uuid) -> Result<i64, AppError> {
        Ok(self
            .events()?
            .get(&execution_id)
            .and_then(|history| history.last())
            .map_or(0, ExecutionEvent::sequence))
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::InMemoryHistoryStore;
    use crate::{EventKind, ExecutionEvent, HistoryStore};

    fn event(execution_id: Uuid, sequence: i64) -> ExecutionEvent {
        ExecutionEvent::builder()
            .execution_id(execution_id)
            .sequence(sequence)
            .kind(EventKind::TaskScheduled)
            .build()
            .expect("event builds")
    }

    #[tokio::test]
    async fn append_and_read_preserve_sequence_order() {
        let store = InMemoryHistoryStore::new();
        let execution_id = Uuid::now_v7();

        store
            .append(&event(execution_id, 1))
            .await
            .expect("first append");
        store
            .append(&event(execution_id, 2))
            .await
            .expect("second append");

        let history = store.read(execution_id).await.expect("read");
        let sequences: Vec<i64> = history.iter().map(ExecutionEvent::sequence).collect();
        assert_eq!(sequences, vec![1, 2]);
        assert_eq!(
            store.latest_sequence(execution_id).await.expect("latest"),
            2
        );
    }

    #[tokio::test]
    async fn unknown_execution_reads_empty_and_zero_latest() {
        let store = InMemoryHistoryStore::new();
        let execution_id = Uuid::now_v7();

        assert!(store.read(execution_id).await.expect("read").is_empty());
        assert_eq!(
            store.latest_sequence(execution_id).await.expect("latest"),
            0
        );
    }

    #[tokio::test]
    async fn duplicate_sequence_is_rejected() {
        let store = InMemoryHistoryStore::new();
        let execution_id = Uuid::now_v7();

        store
            .append(&event(execution_id, 1))
            .await
            .expect("first append");
        let error = store
            .append(&event(execution_id, 1))
            .await
            .expect_err("duplicate sequence must be rejected");

        assert!(error.to_string().contains("already exists"));
    }

    #[tokio::test]
    async fn non_increasing_sequence_is_rejected() {
        let store = InMemoryHistoryStore::new();
        let execution_id = Uuid::now_v7();

        store
            .append(&event(execution_id, 2))
            .await
            .expect("first append");
        let error = store
            .append(&event(execution_id, 1))
            .await
            .expect_err("lower sequence must be rejected");

        assert!(error.to_string().contains("must increase"));
    }
}
