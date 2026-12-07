use contracts::ControlToken;
use errors::AppError;

use crate::{ChildCounts, NewTask, TaskRecord};

/// Storage port for task instances.
///
/// The orchestrator only needs lifecycle transitions and join aggregation. Payload fields are
/// opaque strings; implementations must persist them verbatim and must never log them.
#[async_trait::async_trait]
pub trait TaskStore: Send + Sync {
    /// Persists a new queued task and returns the stored record.
    async fn create_task(&self, task: &NewTask) -> Result<TaskRecord, AppError>;

    /// Loads one task by id.
    async fn get(&self, task_id: &str) -> Result<Option<TaskRecord>, AppError>;

    /// Leases up to `limit` queued tasks of any of `task_types` to `worker_id`.
    async fn claim(
        &self,
        worker_id: &str,
        task_types: &[String],
        lease_seconds: i64,
        limit: usize,
    ) -> Result<Vec<TaskRecord>, AppError>;

    /// Records a terminal result. `success == false` stores a FAILED task.
    async fn finish(
        &self,
        task_id: &str,
        success: bool,
        output_ciphertext: &str,
        output_key_id: &str,
        control_token: Option<&ControlToken>,
    ) -> Result<(), AppError>;

    /// Marks a task FAILED with a machine error code.
    async fn fail(&self, task_id: &str, error_code: &str) -> Result<(), AppError>;

    /// Returns a task to the queue with `attempt + 1` and clears the lease.
    async fn requeue(&self, task_id: &str) -> Result<(), AppError>;

    /// Extends a live lease. Returns `false` when the task is unknown or terminal.
    async fn renew(&self, task_id: &str, lease_seconds: i64) -> Result<bool, AppError>;

    /// Every task belonging to one execution.
    async fn list_by_workflow(&self, workflow_id: &str) -> Result<Vec<TaskRecord>, AppError>;

    /// Aggregates the tasks created for one join node.
    async fn count_children(
        &self,
        workflow_id: &str,
        join_node_id: &str,
    ) -> Result<ChildCounts, AppError>;
}
