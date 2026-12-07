use async_trait::async_trait;
use contracts::{ControlToken, TaskStatus, TaskView};
use errors::AppError;
use orchestrator::{ChildCounts, NewTask, TaskRecord, TaskStore as EngineTaskStoreTrait};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::database::Database;
use crate::id_parser::IdParser;
use crate::pg_task_store::PgTaskStore;
use crate::sql_error_map::SqlErrorMap;
use crate::task_store::TaskStore as ControlTaskStore;

const SELECT_COLUMNS: &str = "\
id, workflow_execution_id, node_id, task_type, status, attempt, max_attempts, iteration, \
branch_index, join_node_id, result_key_id, input_ciphertext, input_key_id, output_ciphertext, output_key_id, \
control_token, error_code, lease_until, created_at, updated_at";

const INSERT_SQL: &str = "\
INSERT INTO task_instances (
    id, workflow_id, workflow_execution_id, node_id, task_type, status,
    attempt, max_attempts, iteration, branch_index, join_node_id,
    input_ciphertext, input_key_id, result_key_id, created_at, updated_at
) VALUES (
    $1, $2, $3, $4, $5, 'QUEUED',
    $6, $7, $8, $9, $10,
    $11, $12, $13, now(), now()
)";

const FINISH_SQL: &str = "\
UPDATE task_instances
SET status = $2, output_ciphertext = $3, output_key_id = $4, control_token = $5,
    error_code = NULL, lease_until = NULL, worker_id = NULL, updated_at = now()
WHERE id = $1";

const FAIL_SQL: &str = "\
UPDATE task_instances
SET status = 'FAILED', error_code = $2, lease_until = NULL, worker_id = NULL, updated_at = now()
WHERE id = $1";

const REQUEUE_SQL: &str = "\
UPDATE task_instances
SET status = 'QUEUED', attempt = attempt + 1, lease_until = NULL, worker_id = NULL, updated_at = now()
WHERE id = $1";

const RENEW_SQL: &str = "\
UPDATE task_instances
SET lease_until = now() + ($2 * INTERVAL '1 second'), updated_at = now()
WHERE id = $1 AND status = 'RUNNING'";

const COUNT_SQL: &str = "\
SELECT
    count(*) AS total,
    count(*) FILTER (WHERE status = 'COMPLETED') AS succeeded,
    count(*) FILTER (WHERE status IN ('COMPLETED', 'FAILED', 'CANCELLED', 'TIMED_OUT')) AS finished
FROM task_instances
WHERE workflow_execution_id = $1 AND join_node_id = $2";

/// Orchestrator task store backed by the control database.
///
/// The engine's `workflow_id` is the execution id; the definition id is resolved on insert.
#[derive(Debug, Clone)]
pub struct EngineTaskStore {
    tasks: PgTaskStore,
}

impl EngineTaskStore {
    /// Wraps a database handle.
    #[must_use]
    pub fn new(database: Database) -> Self {
        Self {
            tasks: PgTaskStore::new(database),
        }
    }

    fn pool(&self) -> &PgPool {
        self.tasks.database().pool()
    }

    fn to_u32(&self, value: i32, field: &str) -> Result<u32, AppError> {
        u32::try_from(value).map_err(|_| AppError::internal(format!("{field} is negative")))
    }

    fn record_from_row(&self, row: &sqlx::postgres::PgRow) -> Result<TaskRecord, AppError> {
        let id: Uuid = row.try_get("id").map_err(|error| SqlErrorMap.map(error))?;
        let execution: Uuid = row
            .try_get("workflow_execution_id")
            .map_err(|error| SqlErrorMap.map(error))?;
        let status_text: String = row
            .try_get("status")
            .map_err(|error| SqlErrorMap.map(error))?;
        let status = TaskStatus::parse(&status_text)
            .ok_or_else(|| AppError::internal(format!("unknown task status: {status_text}")))?;
        let attempt = self.to_u32(
            row.try_get("attempt")
                .map_err(|error| SqlErrorMap.map(error))?,
            "attempt",
        )?;
        let max_attempts = self.to_u32(
            row.try_get("max_attempts")
                .map_err(|error| SqlErrorMap.map(error))?,
            "max_attempts",
        )?;
        let iteration = self.to_u32(
            row.try_get("iteration")
                .map_err(|error| SqlErrorMap.map(error))?,
            "iteration",
        )?;
        let branch_index: Option<i32> = row
            .try_get("branch_index")
            .map_err(|error| SqlErrorMap.map(error))?;

        let mut record = TaskRecord::new(
            id.to_string(),
            execution.to_string(),
            row.try_get::<String, _>("node_id")
                .map_err(|error| SqlErrorMap.map(error))?,
            row.try_get::<String, _>("task_type")
                .map_err(|error| SqlErrorMap.map(error))?,
            row.try_get::<String, _>("input_ciphertext")
                .map_err(|error| SqlErrorMap.map(error))?,
            row.try_get::<String, _>("input_key_id")
                .map_err(|error| SqlErrorMap.map(error))?,
            max_attempts,
        )
        .with_attempt(attempt)
        .with_iteration(iteration);

        if let Some(branch) = branch_index.and_then(|value| u32::try_from(value).ok()) {
            record = record.with_branch_index(branch);
        }
        if let Some(join) = row
            .try_get::<Option<String>, _>("join_node_id")
            .map_err(|error| SqlErrorMap.map(error))?
        {
            record = record.with_join_node(join);
        }
        if let Some(output) = row
            .try_get::<Option<String>, _>("output_ciphertext")
            .map_err(|error| SqlErrorMap.map(error))?
        {
            let key = row
                .try_get::<Option<String>, _>("output_key_id")
                .map_err(|error| SqlErrorMap.map(error))?
                .unwrap_or_default();
            record.set_output(output, key);
        }
        if let Some(token) = row
            .try_get::<Option<serde_json::Value>, _>("control_token")
            .map_err(|error| SqlErrorMap.map(error))?
        {
            let token =
                serde_json::from_value::<ControlToken>(token).map_err(AppError::internal)?;
            record.set_control_token(Some(token));
        }
        if let Some(code) = row
            .try_get::<Option<String>, _>("error_code")
            .map_err(|error| SqlErrorMap.map(error))?
        {
            record.set_error_code(Some(code));
        }
        record.set_lease_until(
            row.try_get("lease_until")
                .map_err(|error| SqlErrorMap.map(error))?,
        );
        record.set_status(status);
        Ok(record)
    }

    fn record_from_view(&self, view: TaskView) -> Result<TaskRecord, AppError> {
        let mut record = TaskRecord::new(
            view.id,
            view.workflow_id,
            view.node_id,
            view.task_type,
            view.input_ciphertext,
            view.input_key_id,
            view.max_attempts.max(1),
        )
        .with_attempt(view.attempt)
        .with_iteration(view.iteration);
        if let Some(branch) = view.branch_index {
            record = record.with_branch_index(branch);
        }
        if let Some(join) = view.join_node_id {
            record = record.with_join_node(join);
        }
        record.set_status(view.status);
        if let Some(token) = view.control_token {
            record.set_control_token(Some(token));
        }
        record.set_lease_until(view.lease_until);
        Ok(record)
    }
}

#[async_trait]
impl EngineTaskStoreTrait for EngineTaskStore {
    async fn create_task(&self, task: &NewTask) -> Result<TaskRecord, AppError> {
        let execution = IdParser.uuid(task.workflow_id())?;
        let workflow_id: Uuid =
            sqlx::query_scalar("SELECT workflow_id FROM workflow_executions WHERE id = $1")
                .bind(execution)
                .fetch_one(self.pool())
                .await
                .map_err(|error| SqlErrorMap.map(error))?;
        let id = Uuid::now_v7();
        sqlx::query(INSERT_SQL)
            .bind(id)
            .bind(workflow_id)
            .bind(execution)
            .bind(task.node_id())
            .bind(task.task_type())
            .bind(i32::try_from(task.attempt()).unwrap_or(0))
            .bind(i32::try_from(task.max_attempts()).unwrap_or(1))
            .bind(i32::try_from(task.iteration()).unwrap_or(0))
            .bind(
                task.branch_index()
                    .and_then(|value| i32::try_from(value).ok()),
            )
            .bind(task.join_node_id())
            .bind(task.input_ciphertext())
            .bind(task.input_key_id())
            .bind(task.result_key_id())
            .execute(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;

        let mut record = TaskRecord::new(
            id.to_string(),
            execution.to_string(),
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
        Ok(record)
    }

    async fn get(&self, task_id: &str) -> Result<Option<TaskRecord>, AppError> {
        let id = IdParser.uuid(task_id)?;
        let sql = format!("SELECT {SELECT_COLUMNS} FROM task_instances WHERE id = $1");
        let row = sqlx::query(&sql)
            .bind(id)
            .fetch_optional(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        match row {
            Some(row) => Ok(Some(self.record_from_row(&row)?)),
            None => Ok(None),
        }
    }

    async fn claim(
        &self,
        worker_id: &str,
        task_types: &[String],
        lease_seconds: i64,
        limit: usize,
    ) -> Result<Vec<TaskRecord>, AppError> {
        let views = self
            .tasks
            .claim(
                worker_id,
                task_types,
                lease_seconds,
                i64::try_from(limit).unwrap_or(1),
            )
            .await?;
        views
            .into_iter()
            .map(|view| self.record_from_view(view))
            .collect()
    }

    async fn finish(
        &self,
        task_id: &str,
        success: bool,
        output_ciphertext: &str,
        output_key_id: &str,
        control_token: Option<&ControlToken>,
    ) -> Result<(), AppError> {
        let id = IdParser.uuid(task_id)?;
        let token = match control_token {
            Some(token) => Some(serde_json::to_value(token).map_err(AppError::internal)?),
            None => None,
        };
        let status = if success { "COMPLETED" } else { "FAILED" };
        let result = sqlx::query(FINISH_SQL)
            .bind(id)
            .bind(status)
            .bind(output_ciphertext)
            .bind(output_key_id)
            .bind(token)
            .execute(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("task not found"));
        }
        Ok(())
    }

    async fn fail(&self, task_id: &str, error_code: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(task_id)?;
        sqlx::query(FAIL_SQL)
            .bind(id)
            .bind(error_code)
            .execute(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        Ok(())
    }

    async fn requeue(&self, task_id: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(task_id)?;
        sqlx::query(REQUEUE_SQL)
            .bind(id)
            .execute(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        Ok(())
    }

    async fn renew(&self, task_id: &str, lease_seconds: i64) -> Result<bool, AppError> {
        let id = IdParser.uuid(task_id)?;
        let result = sqlx::query(RENEW_SQL)
            .bind(id)
            .bind(lease_seconds)
            .execute(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        Ok(result.rows_affected() > 0)
    }

    async fn list_by_workflow(&self, workflow_id: &str) -> Result<Vec<TaskRecord>, AppError> {
        let execution = IdParser.uuid(workflow_id)?;
        let sql = format!(
            "SELECT {SELECT_COLUMNS} FROM task_instances WHERE workflow_execution_id = $1 ORDER BY created_at"
        );
        let rows = sqlx::query(&sql)
            .bind(execution)
            .fetch_all(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        rows.iter().map(|row| self.record_from_row(row)).collect()
    }

    async fn count_children(
        &self,
        workflow_id: &str,
        join_node_id: &str,
    ) -> Result<ChildCounts, AppError> {
        let execution = IdParser.uuid(workflow_id)?;
        let row = sqlx::query(COUNT_SQL)
            .bind(execution)
            .bind(join_node_id)
            .fetch_one(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        let total: i64 = row
            .try_get("total")
            .map_err(|error| SqlErrorMap.map(error))?;
        let succeeded: i64 = row
            .try_get("succeeded")
            .map_err(|error| SqlErrorMap.map(error))?;
        let finished: i64 = row
            .try_get("finished")
            .map_err(|error| SqlErrorMap.map(error))?;
        Ok(ChildCounts::new(
            u32::try_from(total).unwrap_or(0),
            u32::try_from(succeeded).unwrap_or(0),
            u32::try_from(finished).unwrap_or(0),
        ))
    }
}
