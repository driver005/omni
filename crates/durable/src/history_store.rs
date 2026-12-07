use errors::AppError;
use uuid::Uuid;

use crate::ExecutionEvent;

/// Durable storage for execution history events.
///
/// Implementations keep one strictly increasing sequence per execution. `read` returns events
/// ordered by sequence and `latest_sequence` returns `0` when the history is empty.
#[async_trait::async_trait]
pub trait HistoryStore: Send + Sync {
    /// Appends one event, rejecting an already used or non-increasing sequence.
    async fn append(&self, event: &ExecutionEvent) -> Result<(), AppError>;

    /// Returns every event for an execution, ordered by sequence.
    async fn read(&self, execution_id: Uuid) -> Result<Vec<ExecutionEvent>, AppError>;

    /// Returns the highest sequence written for an execution, or `0` when empty.
    async fn latest_sequence(&self, execution_id: Uuid) -> Result<i64, AppError>;
}
