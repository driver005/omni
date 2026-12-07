use async_trait::async_trait;
use contracts::ControlToken;
use contracts::TaskStatus;
use contracts::TaskView;
use entities::TaskInstance;
use errors::AppError;
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use crate::database::Database;
use crate::id_parser::IdParser;
use crate::sql_error_map::SqlErrorMap;
use crate::task_store::TaskStore;

const INSERT_TASK_SQL: &str = "\
INSERT INTO task_instances (
    id, workflow_id, workflow_execution_id, node_id, task_type, status,
    attempt, max_attempts, input_ciphertext, input_key_id,
    output_ciphertext, output_key_id, control_token, lease_until,
    worker_id, error_code, available_at, created_at, updated_at,
    branch_index, join_node_id, iteration, result_key_id
) VALUES (
    $1, $2, $3, $4, $5, $6,
    $7, $8, $9, $10,
    $11, $12, $13, $14,
    $15, $16, $17, $18, $19,
    $20, $21, $22, $23
)";

const CLAIM_SQL: &str = "\
UPDATE task_instances
SET status = 'RUNNING',
    worker_id = $1,
    attempt = attempt + 1,
    lease_until = now() + ($2 * INTERVAL '1 second'),
    updated_at = now()
WHERE id IN (
    SELECT id FROM task_instances
    WHERE status IN ('PENDING', 'QUEUED')
      AND task_type = ANY($3::text[])
      AND (available_at IS NULL OR available_at <= now())
      AND (lease_until IS NULL OR lease_until < now())
    ORDER BY created_at
    FOR UPDATE SKIP LOCKED
    LIMIT $4
)
RETURNING id, workflow_id, node_id, task_type, status, attempt, max_attempts,
          iteration, branch_index, join_node_id, result_key_id,
          input_ciphertext, input_key_id, output_ciphertext, output_key_id,
          control_token, lease_until,
          created_at, updated_at";

const SELECT_TASK_COLUMNS: &str = "id, workflow_id, node_id, task_type, status, attempt, \
     max_attempts, iteration, branch_index, join_node_id, result_key_id, \
     input_ciphertext, input_key_id, output_ciphertext, output_key_id, control_token, lease_until, created_at, updated_at";

const COMPLETE_SQL: &str = "\
UPDATE task_instances
SET status = 'COMPLETED',
    output_ciphertext = $3,
    output_key_id = $4,
    control_token = $5,
    error_code = NULL,
    lease_until = NULL,
    worker_id = NULL,
    updated_at = now()
WHERE id = $1 AND worker_id = $2";

const FAIL_SQL: &str = "\
UPDATE task_instances
SET status = 'FAILED',
    error_code = $2,
    lease_until = NULL,
    worker_id = NULL,
    updated_at = now()
WHERE id = $1";

const RENEW_SQL: &str = "\
UPDATE task_instances
SET lease_until = now() + ($3 * INTERVAL '1 second'),
    updated_at = now()
WHERE id = $1 AND worker_id = $2 AND status = 'RUNNING'";

const REQUEUE_EXPIRED_SQL: &str = "\
UPDATE task_instances
SET status = 'QUEUED',
    lease_until = NULL,
    worker_id = NULL,
    updated_at = now()
WHERE status = 'RUNNING'
  AND lease_until IS NOT NULL
  AND lease_until < now()";

/// PostgreSQL-backed [`TaskStore`].
#[derive(Debug, Clone)]
pub struct PgTaskStore {
    database: Database,
}

impl PgTaskStore {
    /// Wraps a database handle.
    #[must_use]
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    /// The wrapped handle.
    #[must_use]
    pub fn database(&self) -> &Database {
        &self.database
    }

    fn row_to_task(&self, row: &PgRow) -> Result<TaskView, AppError> {
        let id: Uuid = row.try_get("id").map_err(|error| SqlErrorMap.map(error))?;
        let workflow_id: Uuid = row
            .try_get("workflow_id")
            .map_err(|error| SqlErrorMap.map(error))?;
        let status_text: String = row
            .try_get("status")
            .map_err(|error| SqlErrorMap.map(error))?;
        let status = TaskStatus::parse(&status_text)
            .ok_or_else(|| AppError::internal(format!("unknown task status: {status_text}")))?;
        let attempt: i32 = row
            .try_get("attempt")
            .map_err(|error| SqlErrorMap.map(error))?;
        let attempt =
            u32::try_from(attempt).map_err(|_| AppError::internal("task attempt is negative"))?;
        let control_token: Option<serde_json::Value> = row
            .try_get("control_token")
            .map_err(|error| SqlErrorMap.map(error))?;
        let control_token = match control_token {
            Some(value) => {
                Some(serde_json::from_value::<ControlToken>(value).map_err(AppError::internal)?)
            }
            None => None,
        };
        let max_attempts: i32 = row
            .try_get("max_attempts")
            .map_err(|error| SqlErrorMap.map(error))?;
        let iteration: i32 = row
            .try_get("iteration")
            .map_err(|error| SqlErrorMap.map(error))?;
        let branch_index: Option<i32> = row
            .try_get("branch_index")
            .map_err(|error| SqlErrorMap.map(error))?;
        Ok(TaskView {
            id: id.to_string(),
            workflow_id: workflow_id.to_string(),
            node_id: row
                .try_get("node_id")
                .map_err(|error| SqlErrorMap.map(error))?,
            task_type: row
                .try_get("task_type")
                .map_err(|error| SqlErrorMap.map(error))?,
            status,
            attempt,
            max_attempts: u32::try_from(max_attempts).unwrap_or(0),
            iteration: u32::try_from(iteration).unwrap_or(0),
            branch_index: branch_index.and_then(|value| u32::try_from(value).ok()),
            join_node_id: row
                .try_get("join_node_id")
                .map_err(|error| SqlErrorMap.map(error))?,
            result_key_id: row
                .try_get("result_key_id")
                .map_err(|error| SqlErrorMap.map(error))?,
            input_ciphertext: row
                .try_get("input_ciphertext")
                .map_err(|error| SqlErrorMap.map(error))?,
            input_key_id: row
                .try_get("input_key_id")
                .map_err(|error| SqlErrorMap.map(error))?,
            output_ciphertext: row
                .try_get("output_ciphertext")
                .map_err(|error| SqlErrorMap.map(error))?,
            output_key_id: row
                .try_get("output_key_id")
                .map_err(|error| SqlErrorMap.map(error))?,
            control_token,
            lease_until: row
                .try_get("lease_until")
                .map_err(|error| SqlErrorMap.map(error))?,
            created_at: row
                .try_get("created_at")
                .map_err(|error| SqlErrorMap.map(error))?,
            updated_at: row
                .try_get("updated_at")
                .map_err(|error| SqlErrorMap.map(error))?,
        })
    }
}

#[async_trait]
impl TaskStore for PgTaskStore {
    async fn insert_task(&self, task: &TaskInstance) -> Result<(), AppError> {
        sqlx::query(INSERT_TASK_SQL)
            .bind(task.id)
            .bind(task.workflow_id)
            .bind(task.workflow_execution_id)
            .bind(&task.node_id)
            .bind(&task.task_type)
            .bind(&task.status)
            .bind(task.attempt)
            .bind(task.max_attempts)
            .bind(&task.input_ciphertext)
            .bind(&task.input_key_id)
            .bind(&task.output_ciphertext)
            .bind(&task.output_key_id)
            .bind(&task.control_token)
            .bind(task.lease_until)
            .bind(&task.worker_id)
            .bind(&task.error_code)
            .bind(task.available_at)
            .bind(task.created_at)
            .bind(task.updated_at)
            .bind(task.branch_index)
            .bind(&task.join_node_id)
            .bind(task.iteration)
            .bind(&task.result_key_id)
            .execute(self.database.pool())
            .await
            .map(|_| ())
            .map_err(|error| SqlErrorMap.map(error))
    }

    async fn claim(
        &self,
        worker_id: &str,
        task_types: &[String],
        lease_seconds: i64,
        limit: i64,
    ) -> Result<Vec<TaskView>, AppError> {
        if task_types.is_empty() || limit <= 0 {
            return Ok(Vec::new());
        }
        let rows = sqlx::query(CLAIM_SQL)
            .bind(worker_id)
            .bind(lease_seconds)
            .bind(task_types)
            .bind(limit)
            .fetch_all(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        rows.iter()
            .map(|row| self.row_to_task(row))
            .collect::<Result<Vec<_>, _>>()
    }

    async fn complete(
        &self,
        task_id: &str,
        worker_id: &str,
        output_ciphertext: &str,
        output_key_id: &str,
        control_token: Option<&ControlToken>,
    ) -> Result<(), AppError> {
        let id = IdParser.uuid(task_id)?;
        let control_token = match control_token {
            Some(token) => Some(serde_json::to_value(token).map_err(AppError::internal)?),
            None => None,
        };
        let result = sqlx::query(COMPLETE_SQL)
            .bind(id)
            .bind(worker_id)
            .bind(output_ciphertext)
            .bind(output_key_id)
            .bind(control_token)
            .execute(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("task is not leased by this worker"));
        }
        Ok(())
    }

    async fn fail(&self, task_id: &str, error_code: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(task_id)?;
        let result = sqlx::query(FAIL_SQL)
            .bind(id)
            .bind(error_code)
            .execute(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("task not found"));
        }
        Ok(())
    }

    async fn renew(
        &self,
        task_id: &str,
        worker_id: &str,
        lease_seconds: i64,
    ) -> Result<bool, AppError> {
        let id = IdParser.uuid(task_id)?;
        let result = sqlx::query(RENEW_SQL)
            .bind(id)
            .bind(worker_id)
            .bind(lease_seconds)
            .execute(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        Ok(result.rows_affected() > 0)
    }

    async fn requeue_expired(&self) -> Result<u64, AppError> {
        let result = sqlx::query(REQUEUE_EXPIRED_SQL)
            .execute(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        Ok(result.rows_affected())
    }

    async fn by_workflow(&self, workflow_id: &str) -> Result<Vec<TaskView>, AppError> {
        let id = IdParser.uuid(workflow_id)?;
        let sql = format!(
            "SELECT {SELECT_TASK_COLUMNS} FROM task_instances WHERE workflow_execution_id = $1 ORDER BY created_at"
        );
        let rows = sqlx::query(&sql)
            .bind(id)
            .fetch_all(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        rows.iter()
            .map(|row| self.row_to_task(row))
            .collect::<Result<Vec<_>, _>>()
    }
}

#[cfg(test)]
mod tests {
    use contracts::TaskStatus;

    use super::CLAIM_SQL;
    use super::INSERT_TASK_SQL;
    use super::REQUEUE_EXPIRED_SQL;

    #[test]
    fn claim_uses_skip_locked_and_typed_filter() {
        assert!(CLAIM_SQL.contains("FOR UPDATE SKIP LOCKED"));
        assert!(CLAIM_SQL.contains("task_type = ANY($3::text[])"));
        assert!(CLAIM_SQL.contains("lease_until < now()"));
        assert!(CLAIM_SQL.contains("status = 'RUNNING'"));
    }

    #[test]
    fn insert_stores_ciphertext_plus_key_id() {
        assert!(INSERT_TASK_SQL.contains("input_ciphertext"));
        assert!(INSERT_TASK_SQL.contains("input_key_id"));
        assert!(INSERT_TASK_SQL.contains("control_token"));
        assert!(!INSERT_TASK_SQL.contains("payload"));
    }

    #[test]
    fn requeue_only_touches_expired_running_rows() {
        assert!(REQUEUE_EXPIRED_SQL.contains("status = 'RUNNING'"));
        assert!(REQUEUE_EXPIRED_SQL.contains("lease_until < now()"));
        assert!(REQUEUE_EXPIRED_SQL.contains("SET status = 'QUEUED'"));
    }

    #[test]
    fn status_text_roundtrips_for_every_state() {
        for status in [
            TaskStatus::Pending,
            TaskStatus::Queued,
            TaskStatus::Running,
            TaskStatus::Completed,
            TaskStatus::Failed,
            TaskStatus::Cancelled,
            TaskStatus::TimedOut,
        ] {
            assert_eq!(TaskStatus::parse(status.as_str()), Some(status));
        }
    }
}
