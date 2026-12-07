use async_trait::async_trait;
use contracts::ControlToken;
use contracts::TaskStatus;
use contracts::TaskView;
use errors::AppError;
use orchestrator::{ChildCounts, NewTask, TaskRecord, TaskStore as EngineTaskStoreTrait};
use sea_orm::ConnectionTrait;
use sea_orm::DatabaseConnection;
use sea_orm::DbBackend;
use sea_orm::DbErr;
use sea_orm::QueryResult;
use sea_orm::Statement;
use sea_orm::Value;
use uuid::Uuid;

use crate::database::Database;
use crate::id_parser::IdParser;
use crate::pg_task_store::PgTaskStore;
use crate::sea_error_map::SeaErrorMap;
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

    fn connection(&self) -> &DatabaseConnection {
        self.tasks.database().connection()
    }

    fn error(&self, error: DbErr) -> AppError {
        SeaErrorMap.map(error)
    }

    fn to_u32(&self, value: i32, field: &str) -> Result<u32, AppError> {
        u32::try_from(value).map_err(|_| AppError::internal(format!("{field} is negative")))
    }

    fn record_from_row(&self, row: &QueryResult) -> Result<TaskRecord, AppError> {
        let id: Uuid = row
            .try_get_by_index(0)
            .map_err(|error| self.error(error))?;
        let execution: Uuid = row
            .try_get_by_index(1)
            .map_err(|error| self.error(error))?;
        let status_text: String = row
            .try_get_by_index(4)
            .map_err(|error| self.error(error))?;
        let status = TaskStatus::parse(&status_text)
            .ok_or_else(|| AppError::internal(format!("unknown task status: {status_text}")))?;
        let attempt = self.to_u32(
            row.try_get_by_index(5)
                .map_err(|error| self.error(error))?,
            "attempt",
        )?;
        let max_attempts = self.to_u32(
            row.try_get_by_index(6)
                .map_err(|error| self.error(error))?,
            "max_attempts",
        )?;
        let iteration = self.to_u32(
            row.try_get_by_index(7)
                .map_err(|error| self.error(error))?,
            "iteration",
        )?;
        let branch_index: Option<i32> = row
            .try_get_by_index(8)
            .map_err(|error| self.error(error))?;

        let node_id: String = row
            .try_get_by_index(2)
            .map_err(|error| self.error(error))?;
        let task_type: String = row
            .try_get_by_index(3)
            .map_err(|error| self.error(error))?;
        let input_ciphertext: String = row
            .try_get_by_index(11)
            .map_err(|error| self.error(error))?;
        let input_key_id: String = row
            .try_get_by_index(12)
            .map_err(|error| self.error(error))?;

        let mut record = TaskRecord::new(
            id.to_string(),
            execution.to_string(),
            node_id,
            task_type,
            input_ciphertext,
            input_key_id,
            max_attempts,
        )
        .with_attempt(attempt)
        .with_iteration(iteration);

        if let Some(branch) = branch_index.and_then(|value| u32::try_from(value).ok()) {
            record = record.with_branch_index(branch);
        }
        if let Some(join) = row
            .try_get_by_index::<Option<String>>(9)
            .map_err(|error| self.error(error))?
        {
            record = record.with_join_node(join);
        }
        if let Some(output) = row
            .try_get_by_index::<Option<String>>(13)
            .map_err(|error| self.error(error))?
        {
            let key = row
                .try_get_by_index::<Option<String>>(14)
                .map_err(|error| self.error(error))?
                .unwrap_or_default();
            record.set_output(output, key);
        }
        if let Some(token) = row
            .try_get_by_index::<Option<serde_json::Value>>(15)
            .map_err(|error| self.error(error))?
        {
            let token =
                serde_json::from_value::<ControlToken>(token).map_err(AppError::internal)?;
            record.set_control_token(Some(token));
        }
        if let Some(code) = row
            .try_get_by_index::<Option<String>>(16)
            .map_err(|error| self.error(error))?
        {
            record.set_error_code(Some(code));
        }
        record.set_lease_until(
            row.try_get_by_index(17)
                .map_err(|error| self.error(error))?,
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
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT workflow_id FROM workflow_executions WHERE id = $1",
            vec![execution.into()],
        );
        let workflow_id: Uuid = match self
            .connection()
            .query_one(statement)
            .await
            .map_err(|error| self.error(error))?
        {
            Some(row) => row
                .try_get_by_index(0)
                .map_err(|error| self.error(error))?,
            None => return Err(AppError::not_found("workflow execution not found")),
        };
        let id = Uuid::now_v7();
        let values: Vec<Value> = vec![
            id.into(),
            workflow_id.into(),
            execution.into(),
            task.node_id().to_owned().into(),
            task.task_type().to_owned().into(),
            i32::try_from(task.attempt()).unwrap_or(0).into(),
            i32::try_from(task.max_attempts()).unwrap_or(1).into(),
            i32::try_from(task.iteration()).unwrap_or(0).into(),
            task.branch_index()
                .and_then(|value| i32::try_from(value).ok())
                .into(),
            task.join_node_id().map(str::to_owned).into(),
            task.input_ciphertext().to_owned().into(),
            task.input_key_id().to_owned().into(),
            task.result_key_id().to_owned().into(),
        ];
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, INSERT_SQL, values);
        self.connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;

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
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, sql, vec![id.into()]);
        let row = self
            .connection()
            .query_one(statement)
            .await
            .map_err(|error| self.error(error))?;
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
        let values: Vec<Value> = vec![
            id.into(),
            status.to_owned().into(),
            output_ciphertext.to_owned().into(),
            output_key_id.to_owned().into(),
            token.into(),
        ];
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, FINISH_SQL, values);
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

    async fn fail(&self, task_id: &str, error_code: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(task_id)?;
        let values: Vec<Value> = vec![id.into(), error_code.to_owned().into()];
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, FAIL_SQL, values);
        self.connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        Ok(())
    }

    async fn requeue(&self, task_id: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(task_id)?;
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            REQUEUE_SQL,
            vec![id.into()],
        );
        self.connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        Ok(())
    }

    async fn renew(&self, task_id: &str, lease_seconds: i64) -> Result<bool, AppError> {
        let id = IdParser.uuid(task_id)?;
        let values: Vec<Value> = vec![id.into(), lease_seconds.into()];
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, RENEW_SQL, values);
        let result = self
            .connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        Ok(result.rows_affected() > 0)
    }

    async fn list_by_workflow(&self, workflow_id: &str) -> Result<Vec<TaskRecord>, AppError> {
        let execution = IdParser.uuid(workflow_id)?;
        let sql = format!(
            "SELECT {SELECT_COLUMNS} FROM task_instances WHERE workflow_execution_id = $1 ORDER BY created_at"
        );
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, sql, vec![execution.into()]);
        let rows = self
            .connection()
            .query_all(statement)
            .await
            .map_err(|error| self.error(error))?;
        rows.iter().map(|row| self.record_from_row(row)).collect()
    }

    async fn count_children(
        &self,
        workflow_id: &str,
        join_node_id: &str,
    ) -> Result<ChildCounts, AppError> {
        let execution = IdParser.uuid(workflow_id)?;
        let values: Vec<Value> = vec![execution.into(), join_node_id.to_owned().into()];
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, COUNT_SQL, values);
        let row = self
            .connection()
            .query_one(statement)
            .await
            .map_err(|error| self.error(error))?;
        let row = row.ok_or_else(|| AppError::internal("child count returned no row"))?;
        let total: i64 = row
            .try_get_by_index(0)
            .map_err(|error| self.error(error))?;
        let succeeded: i64 = row
            .try_get_by_index(1)
            .map_err(|error| self.error(error))?;
        let finished: i64 = row
            .try_get_by_index(2)
            .map_err(|error| self.error(error))?;
        Ok(ChildCounts::new(
            u32::try_from(total).unwrap_or(0),
            u32::try_from(succeeded).unwrap_or(0),
            u32::try_from(finished).unwrap_or(0),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::COUNT_SQL;
    use super::SELECT_COLUMNS;

    #[test]
    fn count_aggregates_join_children() {
        assert!(COUNT_SQL.contains("workflow_execution_id = $1"));
        assert!(COUNT_SQL.contains("join_node_id = $2"));
        assert!(COUNT_SQL.contains("FILTER (WHERE status = 'COMPLETED')"));
    }

    #[test]
    fn select_columns_are_ordered_for_row_mapping() {
        assert!(SELECT_COLUMNS.starts_with("id, workflow_execution_id"));
        assert!(SELECT_COLUMNS.contains("lease_until"));
        assert!(SELECT_COLUMNS.contains("updated_at"));
    }
}
