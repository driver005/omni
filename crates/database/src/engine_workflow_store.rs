use async_trait::async_trait;
use contracts::WorkflowDefinition;
use errors::AppError;
use orchestrator::{ExecutionRecord, ExecutionStatus, NewExecution, WorkflowStore};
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
use crate::sea_error_map::SeaErrorMap;

const SELECT_DEFINITION_SQL: &str = "\
SELECT definition_ciphertext FROM workflows
WHERE name = $1 AND ($2 = 0 OR version = $2)
ORDER BY version DESC
LIMIT 1";

const SELECT_WORKFLOW_ID_SQL: &str = "\
SELECT id FROM workflows
WHERE name = $1 AND ($2 = 0 OR version = $2)
ORDER BY version DESC
LIMIT 1";

const INSERT_EXECUTION_SQL: &str = "\
INSERT INTO workflow_executions (id, workflow_id, status, input_ciphertext, input_key_id, created_at, updated_at)
VALUES ($1, $2, $3, $4, $5, now(), now())";

const UPDATE_STATUS_SQL: &str = "\
UPDATE workflow_executions
SET status = $2, updated_at = now(),
    finished_at = CASE WHEN $3 THEN now() ELSE finished_at END
WHERE id = $1";

const SELECT_EXECUTION_SQL: &str = "\
SELECT e.id, w.name, w.version, e.status, e.input_ciphertext, e.input_key_id,
       e.child_execution_id, e.created_at, e.updated_at
FROM workflow_executions e
JOIN workflows w ON w.id = e.workflow_id
WHERE e.id = $1";

const SET_CHILD_SQL: &str =
    "UPDATE workflow_executions SET child_execution_id = $2, updated_at = now() WHERE id = $1";

/// Orchestrator workflow store backed by the control database.
///
/// Definitions are stored as canonical JSON in `definition_ciphertext`; that column holds
/// routing metadata, not a payload, and the engine must read it to walk the DAG.
#[derive(Debug, Clone)]
pub struct EngineWorkflowStore {
    database: Database,
}

impl EngineWorkflowStore {
    /// Wraps a database handle.
    #[must_use]
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    fn connection(&self) -> &DatabaseConnection {
        self.database.connection()
    }

    fn error(&self, error: DbErr) -> AppError {
        SeaErrorMap.map(error)
    }

    fn record_from_row(&self, id: Uuid, row: &QueryResult) -> Result<ExecutionRecord, AppError> {
        let status_text: String = row
            .try_get_by_index(3)
            .map_err(|error| self.error(error))?;
        let status = ExecutionStatus::parse(&status_text).ok_or_else(|| {
            AppError::internal(format!("unknown execution status: {status_text}"))
        })?;
        let version: i32 = row
            .try_get_by_index(2)
            .map_err(|error| self.error(error))?;
        let input_ciphertext: Option<String> = row
            .try_get_by_index(4)
            .map_err(|error| self.error(error))?;
        let input_key_id: Option<String> = row
            .try_get_by_index(5)
            .map_err(|error| self.error(error))?;
        let name: String = row
            .try_get_by_index(1)
            .map_err(|error| self.error(error))?;
        let mut record = ExecutionRecord::new(
            id.to_string(),
            name,
            u32::try_from(version).unwrap_or(0),
            input_ciphertext.unwrap_or_default(),
            input_key_id.clone().unwrap_or_default(),
            input_key_id.unwrap_or_default(),
        );
        record.set_status(status);
        if let Some(child) = row
            .try_get_by_index::<Option<Uuid>>(6)
            .map_err(|error| self.error(error))?
        {
            record.set_child_execution(child.to_string());
        }
        Ok(record)
    }
}

#[async_trait]
impl WorkflowStore for EngineWorkflowStore {
    async fn definition(
        &self,
        name: &str,
        version: u32,
    ) -> Result<Option<WorkflowDefinition>, AppError> {
        let version = i32::try_from(version)
            .map_err(|_| AppError::bad_request("workflow version out of range"))?;
        let values: Vec<Value> = vec![name.to_owned().into(), version.into()];
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, SELECT_DEFINITION_SQL, values);
        let row = self
            .connection()
            .query_one(statement)
            .await
            .map_err(|error| self.error(error))?;
        match row {
            Some(row) => {
                let payload: String = row
                    .try_get_by_index(0)
                    .map_err(|error| self.error(error))?;
                let definition = serde_json::from_str(&payload).map_err(AppError::internal)?;
                Ok(Some(definition))
            }
            None => Ok(None),
        }
    }

    async fn create_execution(&self, execution: &NewExecution) -> Result<String, AppError> {
        let version = i32::try_from(execution.version())
            .map_err(|_| AppError::bad_request("workflow version out of range"))?;
        let values: Vec<Value> = vec![execution.name().to_owned().into(), version.into()];
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, SELECT_WORKFLOW_ID_SQL, values);
        let workflow_id: Uuid = match self
            .connection()
            .query_one(statement)
            .await
            .map_err(|error| self.error(error))?
        {
            Some(row) => row
                .try_get_by_index(0)
                .map_err(|error| self.error(error))?,
            None => return Err(AppError::not_found("workflow not found")),
        };
        let id = Uuid::now_v7();
        let values: Vec<Value> = vec![
            id.into(),
            workflow_id.into(),
            ExecutionStatus::Running.as_str().to_owned().into(),
            execution.input_ciphertext().to_owned().into(),
            execution.input_key_id().to_owned().into(),
        ];
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, INSERT_EXECUTION_SQL, values);
        self.connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        Ok(id.to_string())
    }

    async fn set_execution_status(
        &self,
        execution_id: &str,
        status: ExecutionStatus,
    ) -> Result<(), AppError> {
        let id = IdParser.uuid(execution_id)?;
        let values: Vec<Value> = vec![
            id.into(),
            status.as_str().to_owned().into(),
            status.is_terminal().into(),
        ];
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, UPDATE_STATUS_SQL, values);
        let result = self
            .connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("workflow execution not found"));
        }
        Ok(())
    }

    async fn execution(&self, execution_id: &str) -> Result<Option<ExecutionRecord>, AppError> {
        let id = IdParser.uuid(execution_id)?;
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            SELECT_EXECUTION_SQL,
            vec![id.into()],
        );
        let row = self
            .connection()
            .query_one(statement)
            .await
            .map_err(|error| self.error(error))?;
        match row {
            Some(row) => Ok(Some(self.record_from_row(id, &row)?)),
            None => Ok(None),
        }
    }

    async fn set_child_execution(
        &self,
        execution_id: &str,
        child_execution_id: &str,
    ) -> Result<(), AppError> {
        let id = IdParser.uuid(execution_id)?;
        let child = IdParser.uuid(child_execution_id)?;
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, SET_CHILD_SQL, vec![id.into(), child.into()]);
        self.connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        Ok(())
    }
}
