use async_trait::async_trait;
use contracts::WorkflowDefinition;
use errors::AppError;
use orchestrator::{ExecutionRecord, ExecutionStatus, NewExecution, WorkflowStore};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::database::Database;
use crate::id_parser::IdParser;
use crate::sql_error_map::SqlErrorMap;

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

    fn pool(&self) -> &PgPool {
        self.database.pool()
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
        let payload: Option<String> = sqlx::query_scalar(SELECT_DEFINITION_SQL)
            .bind(name)
            .bind(version)
            .fetch_optional(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        match payload {
            Some(text) => {
                let definition = serde_json::from_str(&text).map_err(AppError::internal)?;
                Ok(Some(definition))
            }
            None => Ok(None),
        }
    }

    async fn create_execution(&self, execution: &NewExecution) -> Result<String, AppError> {
        let version = i32::try_from(execution.version())
            .map_err(|_| AppError::bad_request("workflow version out of range"))?;
        let workflow_id: Uuid = sqlx::query_scalar(SELECT_WORKFLOW_ID_SQL)
            .bind(execution.name())
            .bind(version)
            .fetch_one(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        let id = Uuid::now_v7();
        sqlx::query(INSERT_EXECUTION_SQL)
            .bind(id)
            .bind(workflow_id)
            .bind(ExecutionStatus::Running.as_str())
            .bind(execution.input_ciphertext())
            .bind(execution.input_key_id())
            .execute(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        Ok(id.to_string())
    }

    async fn set_execution_status(
        &self,
        execution_id: &str,
        status: ExecutionStatus,
    ) -> Result<(), AppError> {
        let id = IdParser.uuid(execution_id)?;
        let result = sqlx::query(UPDATE_STATUS_SQL)
            .bind(id)
            .bind(status.as_str())
            .bind(status.is_terminal())
            .execute(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("workflow execution not found"));
        }
        Ok(())
    }

    async fn execution(&self, execution_id: &str) -> Result<Option<ExecutionRecord>, AppError> {
        let id = IdParser.uuid(execution_id)?;
        let row = sqlx::query(SELECT_EXECUTION_SQL)
            .bind(id)
            .fetch_optional(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        let Some(row) = row else {
            return Ok(None);
        };
        let status_text: String = row
            .try_get("status")
            .map_err(|error| SqlErrorMap.map(error))?;
        let status = ExecutionStatus::parse(&status_text).ok_or_else(|| {
            AppError::internal(format!("unknown execution status: {status_text}"))
        })?;
        let version: i32 = row
            .try_get("version")
            .map_err(|error| SqlErrorMap.map(error))?;
        let input_ciphertext: Option<String> = row
            .try_get("input_ciphertext")
            .map_err(|error| SqlErrorMap.map(error))?;
        let input_key_id: Option<String> = row
            .try_get("input_key_id")
            .map_err(|error| SqlErrorMap.map(error))?;
        let mut record = ExecutionRecord::new(
            id.to_string(),
            row.try_get::<String, _>("name")
                .map_err(|error| SqlErrorMap.map(error))?,
            u32::try_from(version).unwrap_or(0),
            input_ciphertext.unwrap_or_default(),
            input_key_id.clone().unwrap_or_default(),
            input_key_id.unwrap_or_default(),
        );
        record.set_status(status);
        if let Some(child) = row
            .try_get::<Option<Uuid>, _>("child_execution_id")
            .map_err(|error| SqlErrorMap.map(error))?
        {
            record.set_child_execution(child.to_string());
        }
        Ok(Some(record))
    }

    async fn set_child_execution(
        &self,
        execution_id: &str,
        child_execution_id: &str,
    ) -> Result<(), AppError> {
        let id = IdParser.uuid(execution_id)?;
        let child = IdParser.uuid(child_execution_id)?;
        sqlx::query(SET_CHILD_SQL)
            .bind(id)
            .bind(child)
            .execute(self.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        Ok(())
    }
}
