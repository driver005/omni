use async_trait::async_trait;
use contracts::TaskStatus;
use contracts::WorkflowDefinition;
use entities::WorkflowExecution;
use errors::AppError;
use uuid::Uuid;

use crate::database::Database;
use crate::id_parser::IdParser;
use crate::sql_error_map::SqlErrorMap;
use crate::workflow_store::WorkflowStore;

const UPSERT_DEFINITION_SQL: &str = "\
INSERT INTO workflows (id, name, version, definition_ciphertext, definition_key_id, created_at, updated_at)
VALUES ($1, $2, $3, $4, NULL, now(), now())
ON CONFLICT (name, version)
DO UPDATE SET definition_ciphertext = EXCLUDED.definition_ciphertext, updated_at = now()
RETURNING id";

const SELECT_DEFINITION_SQL: &str =
    "SELECT definition_ciphertext FROM workflows WHERE name = $1 AND version = $2";

const INSERT_EXECUTION_SQL: &str = "\
INSERT INTO workflow_executions (id, workflow_id, status, input_ciphertext, input_key_id, created_at, updated_at, child_execution_id)
VALUES ($1, $2, 'PENDING', $3, $4, now(), now(), NULL)
RETURNING id, workflow_id, status, input_ciphertext, input_key_id, created_at, updated_at, finished_at, child_execution_id";

const UPDATE_EXECUTION_STATUS_SQL: &str = "\
UPDATE workflow_executions
SET status = $2,
    updated_at = now(),
    finished_at = CASE WHEN $3 THEN now() ELSE finished_at END
WHERE id = $1";

const SELECT_EXECUTION_SQL: &str = "\
SELECT id, workflow_id, status, input_ciphertext, input_key_id, created_at, updated_at, finished_at, child_execution_id
FROM workflow_executions
WHERE id = $1";

/// PostgreSQL-backed [`WorkflowStore`].
///
/// `definition_ciphertext` is an opaque envelope: this store serializes the definition
/// into it and reads it back, leaving sealing to the layer that owns the key.
#[derive(Debug, Clone)]
pub struct PgWorkflowStore {
    database: Database,
}

impl PgWorkflowStore {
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

    fn is_terminal(status: &str) -> bool {
        TaskStatus::parse(status).is_some_and(|parsed| parsed.is_terminal())
    }
}

#[async_trait]
impl WorkflowStore for PgWorkflowStore {
    async fn upsert_definition(&self, definition: &WorkflowDefinition) -> Result<String, AppError> {
        let version = i32::try_from(definition.version)
            .map_err(|_| AppError::bad_request("workflow version out of range"))?;
        let payload = serde_json::to_string(definition).map_err(AppError::internal)?;
        let id: Uuid = sqlx::query_scalar(UPSERT_DEFINITION_SQL)
            .bind(Uuid::now_v7())
            .bind(&definition.name)
            .bind(version)
            .bind(payload)
            .fetch_one(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        Ok(id.to_string())
    }

    async fn get_definition(
        &self,
        name: &str,
        version: u32,
    ) -> Result<WorkflowDefinition, AppError> {
        let version = i32::try_from(version)
            .map_err(|_| AppError::bad_request("workflow version out of range"))?;
        let payload: String = sqlx::query_scalar(SELECT_DEFINITION_SQL)
            .bind(name)
            .bind(version)
            .fetch_one(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        serde_json::from_str(&payload).map_err(AppError::internal)
    }

    async fn create_execution(
        &self,
        workflow_id: &str,
        input_ciphertext: &str,
        input_key_id: &str,
    ) -> Result<WorkflowExecution, AppError> {
        let workflow_id = IdParser.uuid(workflow_id)?;
        sqlx::query_as::<_, WorkflowExecution>(INSERT_EXECUTION_SQL)
            .bind(Uuid::now_v7())
            .bind(workflow_id)
            .bind(input_ciphertext)
            .bind(input_key_id)
            .fetch_one(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))
    }

    async fn set_execution_status(&self, execution_id: &str, status: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(execution_id)?;
        if TaskStatus::parse(status).is_none() {
            return Err(AppError::bad_request(format!(
                "unknown execution status: {status}"
            )));
        }
        let terminal = Self::is_terminal(status);
        let result = sqlx::query(UPDATE_EXECUTION_STATUS_SQL)
            .bind(id)
            .bind(status)
            .bind(terminal)
            .execute(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("workflow execution not found"));
        }
        Ok(())
    }

    async fn get_execution(&self, execution_id: &str) -> Result<WorkflowExecution, AppError> {
        let id = IdParser.uuid(execution_id)?;
        sqlx::query_as::<_, WorkflowExecution>(SELECT_EXECUTION_SQL)
            .bind(id)
            .fetch_one(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))
    }
}

#[cfg(test)]
mod tests {
    use super::PgWorkflowStore;
    use super::UPSERT_DEFINITION_SQL;

    #[test]
    fn upsert_is_scoped_to_name_and_version() {
        assert!(UPSERT_DEFINITION_SQL.contains("ON CONFLICT (name, version)"));
        assert!(UPSERT_DEFINITION_SQL.contains("definition_ciphertext"));
    }

    #[test]
    fn terminal_states_are_recognised() {
        assert!(PgWorkflowStore::is_terminal("COMPLETED"));
        assert!(PgWorkflowStore::is_terminal("FAILED"));
        assert!(PgWorkflowStore::is_terminal("CANCELLED"));
        assert!(PgWorkflowStore::is_terminal("TIMED_OUT"));
        assert!(!PgWorkflowStore::is_terminal("RUNNING"));
        assert!(!PgWorkflowStore::is_terminal("PENDING"));
        assert!(!PgWorkflowStore::is_terminal("not-a-status"));
    }
}
