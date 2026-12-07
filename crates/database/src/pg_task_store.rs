use async_trait::async_trait;
use contracts::ControlToken;
use contracts::TaskStatus;
use contracts::TaskView;
use entities::TaskInstance;
use errors::AppError;
use sea_orm::ConnectionTrait;
use sea_orm::DatabaseConnection;
use sea_orm::DbBackend;
use sea_orm::DbErr;
use sea_orm::QueryResult;
use sea_orm::Statement;
use sea_orm::Value;
use sea_orm::sea_query::ArrayType;
use uuid::Uuid;

use crate::database::Database;
use crate::id_parser::IdParser;
use crate::sea_error_map::SeaErrorMap;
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

    fn connection(&self) -> &DatabaseConnection {
        self.database.connection()
    }

    fn error(&self, error: DbErr) -> AppError {
        SeaErrorMap.map(error)
    }

    fn to_task_view(&self, row: &QueryResult) -> Result<TaskView, AppError> {
        let id: Uuid = row
            .try_get_by_index(0)
            .map_err(|error| self.error(error))?;
        let workflow_id: Uuid = row
            .try_get_by_index(1)
            .map_err(|error| self.error(error))?;
        let status_text: String = row
            .try_get_by_index(4)
            .map_err(|error| self.error(error))?;
        let status = TaskStatus::parse(&status_text)
            .ok_or_else(|| AppError::internal(format!("unknown task status: {status_text}")))?;
        let attempt: i32 = row
            .try_get_by_index(5)
            .map_err(|error| self.error(error))?;
        let attempt =
            u32::try_from(attempt).map_err(|_| AppError::internal("task attempt is negative"))?;
        let control_token: Option<serde_json::Value> = row
            .try_get_by_index(15)
            .map_err(|error| self.error(error))?;
        let control_token = match control_token {
            Some(value) => {
                Some(serde_json::from_value::<ControlToken>(value).map_err(AppError::internal)?)
            }
            None => None,
        };
        let max_attempts: i32 = row
            .try_get_by_index(6)
            .map_err(|error| self.error(error))?;
        let iteration: i32 = row
            .try_get_by_index(7)
            .map_err(|error| self.error(error))?;
        let branch_index: Option<i32> = row
            .try_get_by_index(8)
            .map_err(|error| self.error(error))?;
        Ok(TaskView {
            id: id.to_string(),
            workflow_id: workflow_id.to_string(),
            node_id: row
                .try_get_by_index(2)
                .map_err(|error| self.error(error))?,
            task_type: row
                .try_get_by_index(3)
                .map_err(|error| self.error(error))?,
            status,
            attempt,
            max_attempts: u32::try_from(max_attempts).unwrap_or(0),
            iteration: u32::try_from(iteration).unwrap_or(0),
            branch_index: branch_index.and_then(|value| u32::try_from(value).ok()),
            join_node_id: row
                .try_get_by_index(9)
                .map_err(|error| self.error(error))?,
            result_key_id: row
                .try_get_by_index(10)
                .map_err(|error| self.error(error))?,
            input_ciphertext: row
                .try_get_by_index(11)
                .map_err(|error| self.error(error))?,
            input_key_id: row
                .try_get_by_index(12)
                .map_err(|error| self.error(error))?,
            output_ciphertext: row
                .try_get_by_index(13)
                .map_err(|error| self.error(error))?,
            output_key_id: row
                .try_get_by_index(14)
                .map_err(|error| self.error(error))?,
            control_token,
            lease_until: row
                .try_get_by_index(16)
                .map_err(|error| self.error(error))?,
            created_at: row
                .try_get_by_index(17)
                .map_err(|error| self.error(error))?,
            updated_at: row
                .try_get_by_index(18)
                .map_err(|error| self.error(error))?,
        })
    }

    fn insert_values(&self, task: &TaskInstance) -> Vec<Value> {
        vec![
            task.id.into(),
            task.workflow_id.into(),
            task.workflow_execution_id.into(),
            task.node_id.clone().into(),
            task.task_type.clone().into(),
            task.status.clone().into(),
            task.attempt.into(),
            task.max_attempts.into(),
            task.input_ciphertext.clone().into(),
            task.input_key_id.clone().into(),
            task.output_ciphertext.clone().into(),
            task.output_key_id.clone().into(),
            task.control_token.clone().into(),
            task.lease_until.into(),
            task.worker_id.clone().into(),
            task.error_code.clone().into(),
            task.available_at.into(),
            task.created_at.into(),
            task.updated_at.into(),
            task.branch_index.into(),
            task.join_node_id.clone().into(),
            task.iteration.into(),
            task.result_key_id.clone().into(),
        ]
    }
}

#[async_trait]
impl TaskStore for PgTaskStore {
    async fn insert_task(&self, task: &TaskInstance) -> Result<(), AppError> {
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            INSERT_TASK_SQL,
            self.insert_values(task),
        );
        self.connection()
            .execute(statement)
            .await
            .map(|_| ())
            .map_err(|error| self.error(error))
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
        let task_types = Value::Array(
            ArrayType::String,
            Some(Box::new(
                task_types
                    .iter()
                    .map(|task_type| task_type.clone().into())
                    .collect(),
            )),
        );
        let values: Vec<Value> = vec![
            worker_id.to_owned().into(),
            lease_seconds.into(),
            task_types,
            limit.into(),
        ];
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, CLAIM_SQL, values);
        let rows = self
            .connection()
            .query_all(statement)
            .await
            .map_err(|error| self.error(error))?;
        rows.iter()
            .map(|row| self.to_task_view(row))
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
        let values: Vec<Value> = vec![
            id.into(),
            worker_id.to_owned().into(),
            output_ciphertext.to_owned().into(),
            output_key_id.to_owned().into(),
            control_token.into(),
        ];
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, COMPLETE_SQL, values);
        let result = self
            .connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("task is not leased by this worker"));
        }
        Ok(())
    }

    async fn fail(&self, task_id: &str, error_code: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(task_id)?;
        let values: Vec<Value> = vec![id.into(), error_code.to_owned().into()];
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, FAIL_SQL, values);
        let result = self
            .connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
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
        let values: Vec<Value> = vec![id.into(), worker_id.to_owned().into(), lease_seconds.into()];
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, RENEW_SQL, values);
        let result = self
            .connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        Ok(result.rows_affected() > 0)
    }

    async fn requeue_expired(&self) -> Result<u64, AppError> {
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, REQUEUE_EXPIRED_SQL, Vec::new());
        let result = self
            .connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        Ok(result.rows_affected())
    }

    async fn by_workflow(&self, workflow_id: &str) -> Result<Vec<TaskView>, AppError> {
        let id = IdParser.uuid(workflow_id)?;
        let sql = format!(
            "SELECT {SELECT_TASK_COLUMNS} FROM task_instances WHERE workflow_execution_id = $1 ORDER BY created_at"
        );
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, sql, vec![id.into()]);
        let rows = self
            .connection()
            .query_all(statement)
            .await
            .map_err(|error| self.error(error))?;
        rows.iter()
            .map(|row| self.to_task_view(row))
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
