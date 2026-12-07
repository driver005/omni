use async_trait::async_trait;
use contracts::ControlToken;
use contracts::TaskView;
use entities::TaskInstance;
use errors::AppError;

/// Scheduling port for task instances.
#[async_trait]
pub trait TaskStore: Send + Sync {
    /// Persists a freshly created task instance.
    async fn insert_task(&self, task: &TaskInstance) -> Result<(), AppError>;

    /// Leases up to `limit` claimable tasks of the requested types to `worker_id`.
    ///
    /// Only `PENDING`/`QUEUED` tasks whose availability window has opened are returned;
    /// concurrent claims never see the same row.
    async fn claim(
        &self,
        worker_id: &str,
        task_types: &[String],
        lease_seconds: i64,
        limit: i64,
    ) -> Result<Vec<TaskView>, AppError>;

    /// Marks a leased task completed and stores its ciphertext output.
    async fn complete(
        &self,
        task_id: &str,
        worker_id: &str,
        output_ciphertext: &str,
        output_key_id: &str,
        control_token: Option<&ControlToken>,
    ) -> Result<(), AppError>;

    /// Marks a task failed with a machine-readable error code.
    async fn fail(&self, task_id: &str, error_code: &str) -> Result<(), AppError>;

    /// Extends the lease of a task still owned by `worker_id`.
    async fn renew(
        &self,
        task_id: &str,
        worker_id: &str,
        lease_seconds: i64,
    ) -> Result<bool, AppError>;

    /// Returns expired leases to the queue and reports how many were requeued.
    async fn requeue_expired(&self) -> Result<u64, AppError>;

    /// Lists tasks belonging to one workflow execution's workflow.
    async fn by_workflow(&self, workflow_id: &str) -> Result<Vec<TaskView>, AppError>;
}

#[cfg(test)]
mod tests {
    use super::TaskStore;

    #[test]
    fn trait_is_object_safe_for_injection() {
        fn accepts(_: &dyn TaskStore) {}
        let _ = accepts;
    }
}
