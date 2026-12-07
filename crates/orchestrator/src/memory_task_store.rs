use std::collections::HashMap;
use std::sync::Mutex;

use chrono::{DateTime, Duration, Utc};
use contracts::{ControlToken, TaskStatus};
use errors::AppError;

use crate::{ChildCounts, NewTask, TaskRecord, TaskStore};

/// Reference task store kept in memory.
///
/// Used by the engine tests and by single-process deployments. Claim order is creation order.
#[derive(Debug, Default)]
pub struct InMemoryTaskStore {
    tasks: Mutex<HashMap<String, TaskRecord>>,
}

impl InMemoryTaskStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, HashMap<String, TaskRecord>>, AppError> {
        self.tasks
            .lock()
            .map_err(|_| AppError::internal("task store lock poisoned"))
    }

    fn find<'a>(
        tasks: &'a mut HashMap<String, TaskRecord>,
        task_id: &str,
    ) -> Result<&'a mut TaskRecord, AppError> {
        tasks
            .get_mut(task_id)
            .ok_or_else(|| AppError::not_found(format!("task not found: {task_id}")))
    }
}

#[async_trait::async_trait]
impl TaskStore for InMemoryTaskStore {
    async fn create_task(&self, task: &NewTask) -> Result<TaskRecord, AppError> {
        let mut record = TaskRecord::new(
            uuid::Uuid::now_v7().to_string(),
            task.workflow_id(),
            task.node_id(),
            task.task_type(),
            task.input_ciphertext(),
            task.input_key_id(),
            task.max_attempts(),
        )
        .with_attempt(task.attempt())
        .with_iteration(task.iteration());
        if let Some(branch) = task.branch_index() {
            record = record.with_branch_index(branch);
        }
        if let Some(join) = task.join_node_id() {
            record = record.with_join_node(join);
        }

        let mut tasks = self.lock()?;
        tasks.insert(record.id().to_owned(), record.clone());
        Ok(record)
    }

    async fn get(&self, task_id: &str) -> Result<Option<TaskRecord>, AppError> {
        Ok(self.lock()?.get(task_id).cloned())
    }

    async fn claim(
        &self,
        _worker_id: &str,
        task_types: &[String],
        lease_seconds: i64,
        limit: usize,
    ) -> Result<Vec<TaskRecord>, AppError> {
        let mut tasks = self.lock()?;
        let now = Utc::now();
        let mut claimable: Vec<(DateTime<Utc>, String)> = tasks
            .iter()
            .filter(|(_, task)| task.status() == TaskStatus::Queued)
            .filter(|(_, task)| {
                task_types.is_empty() || task_types.iter().any(|kind| kind == task.task_type())
            })
            .map(|(id, task)| (task.created_at(), id.clone()))
            .collect();
        claimable.sort_by_key(|(created_at, _)| *created_at);

        let mut claimed = Vec::new();
        for (_, id) in claimable.into_iter().take(limit) {
            let Some(task) = tasks.get_mut(&id) else {
                continue;
            };
            task.set_status(TaskStatus::Running);
            task.set_lease_until(Some(now + Duration::seconds(lease_seconds.max(0))));
            claimed.push(task.clone());
        }
        Ok(claimed)
    }

    async fn finish(
        &self,
        task_id: &str,
        success: bool,
        output_ciphertext: &str,
        output_key_id: &str,
        control_token: Option<&ControlToken>,
    ) -> Result<(), AppError> {
        let mut tasks = self.lock()?;
        let task = Self::find(&mut tasks, task_id)?;
        task.set_control_token(control_token.cloned());
        task.set_output(output_ciphertext.to_owned(), output_key_id.to_owned());
        task.set_lease_until(None);
        task.set_status(if success {
            TaskStatus::Completed
        } else {
            TaskStatus::Failed
        });
        Ok(())
    }

    async fn fail(&self, task_id: &str, error_code: &str) -> Result<(), AppError> {
        let mut tasks = self.lock()?;
        let task = Self::find(&mut tasks, task_id)?;
        task.set_error_code(Some(error_code.to_owned()));
        task.set_lease_until(None);
        task.set_status(TaskStatus::Failed);
        Ok(())
    }

    async fn requeue(&self, task_id: &str) -> Result<(), AppError> {
        let mut tasks = self.lock()?;
        let task = Self::find(&mut tasks, task_id)?;
        task.set_attempt(task.attempt().saturating_add(1));
        task.set_lease_until(None);
        task.set_status(TaskStatus::Queued);
        Ok(())
    }

    async fn renew(&self, task_id: &str, lease_seconds: i64) -> Result<bool, AppError> {
        let mut tasks = self.lock()?;
        let Some(task) = tasks.get_mut(task_id) else {
            return Ok(false);
        };
        if task.status().is_terminal() {
            return Ok(false);
        }
        task.set_lease_until(Some(Utc::now() + Duration::seconds(lease_seconds.max(0))));
        Ok(true)
    }

    async fn list_by_workflow(&self, workflow_id: &str) -> Result<Vec<TaskRecord>, AppError> {
        let tasks = self.lock()?;
        let mut matching: Vec<TaskRecord> = tasks
            .values()
            .filter(|task| task.workflow_id() == workflow_id)
            .cloned()
            .collect();
        matching.sort_by_key(TaskRecord::created_at);
        Ok(matching)
    }

    async fn count_children(
        &self,
        workflow_id: &str,
        join_node_id: &str,
    ) -> Result<ChildCounts, AppError> {
        let tasks = self.lock()?;
        let children: Vec<&TaskRecord> = tasks
            .values()
            .filter(|task| task.workflow_id() == workflow_id)
            .filter(|task| task.join_node_id() == Some(join_node_id))
            .collect();

        let total = u32::try_from(children.len()).unwrap_or(u32::MAX);
        let succeeded = u32::try_from(
            children
                .iter()
                .filter(|task| task.status().is_success())
                .count(),
        )
        .unwrap_or(u32::MAX);
        let finished = u32::try_from(
            children
                .iter()
                .filter(|task| task.status().is_terminal())
                .count(),
        )
        .unwrap_or(u32::MAX);
        Ok(ChildCounts::new(total, succeeded, finished))
    }
}

#[cfg(test)]
mod tests {
    use contracts::TaskStatus;

    use super::InMemoryTaskStore;
    use crate::{NewTask, TaskStore};

    fn task(node: &str) -> NewTask {
        NewTask::builder()
            .workflow_id("exec-1")
            .node_id(node)
            .task_type("resize")
            .input_ciphertext("cipher")
            .input_key_id("key-1")
            .max_attempts(2)
            .build()
            .expect("task builds")
    }

    #[tokio::test]
    async fn claim_moves_task_to_running_with_lease() {
        let store = InMemoryTaskStore::new();
        store.create_task(&task("a")).await.expect("create");

        let claimed = store
            .claim("worker-1", &["resize".to_owned()], 30, 10)
            .await
            .expect("claim");

        assert_eq!(claimed.len(), 1);
        assert_eq!(claimed[0].status(), TaskStatus::Running);
        assert!(claimed[0].lease_until().is_some());
    }

    #[tokio::test]
    async fn claim_filters_by_task_type() {
        let store = InMemoryTaskStore::new();
        store.create_task(&task("a")).await.expect("create");

        let claimed = store
            .claim("worker-1", &["other".to_owned()], 30, 10)
            .await
            .expect("claim");

        assert!(claimed.is_empty());
    }

    #[tokio::test]
    async fn count_children_splits_success_from_failure() {
        let store = InMemoryTaskStore::new();
        let first_spec = NewTask::builder()
            .workflow_id("exec-1")
            .node_id("a")
            .task_type("resize")
            .input_ciphertext("cipher")
            .input_key_id("key-1")
            .join_node_id("join")
            .build()
            .expect("task builds");
        let second_spec = NewTask::builder()
            .workflow_id("exec-1")
            .node_id("b")
            .task_type("resize")
            .input_ciphertext("cipher")
            .input_key_id("key-1")
            .join_node_id("join")
            .build()
            .expect("task builds");

        let first = store.create_task(&first_spec).await.expect("create");
        store.create_task(&second_spec).await.expect("create");

        store
            .finish(first.id(), true, "out", "key", None)
            .await
            .expect("finish");

        let counts = store.count_children("exec-1", "join").await.expect("count");
        assert_eq!(counts.total(), 2);
        assert_eq!(counts.succeeded(), 1);
        assert_eq!(counts.finished(), 1);
    }

    #[tokio::test]
    async fn requeue_clears_lease_and_bumps_attempt() {
        let store = InMemoryTaskStore::new();
        let created = store.create_task(&task("a")).await.expect("create");
        store
            .claim("worker-1", &["resize".to_owned()], 30, 1)
            .await
            .expect("claim");

        store.requeue(created.id()).await.expect("requeue");

        let reloaded = store
            .get(created.id())
            .await
            .expect("get")
            .expect("task exists");
        assert_eq!(reloaded.status(), TaskStatus::Queued);
        assert_eq!(reloaded.attempt(), 1);
        assert!(reloaded.lease_until().is_none());
    }
}
