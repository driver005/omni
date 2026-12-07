use async_trait::async_trait;
use contracts::TaskStatus;
use contracts::WorkflowDefinition;
use entities::WorkflowExecution;
use errors::AppError;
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

    fn connection(&self) -> &DatabaseConnection {
        self.database.connection()
    }

    fn error(&self, error: DbErr) -> AppError {
        SeaErrorMap.map(error)
    }

    fn is_terminal(status: &str) -> bool {
        TaskStatus::parse(status).is_some_and(|parsed| parsed.is_terminal())
    }

    fn to_execution(&self, row: &QueryResult) -> Result<WorkflowExecution, AppError> {
        Ok(WorkflowExecution {
            id: row
                .try_get_by_index(0)
                .map_err(|error| self.error(error))?,
            workflow_id: row
                .try_get_by_index(1)
                .map_err(|error| self.error(error))?,
            status: row
                .try_get_by_index(2)
                .map_err(|error| self.error(error))?,
            input_ciphertext: row
                .try_get_by_index(3)
                .map_err(|error| self.error(error))?,
            input_key_id: row
                .try_get_by_index(4)
                .map_err(|error| self.error(error))?,
            created_at: row
                .try_get_by_index(5)
                .map_err(|error| self.error(error))?,
            updated_at: row
                .try_get_by_index(6)
                .map_err(|error| self.error(error))?,
            finished_at: row
                .try_get_by_index(7)
                .map_err(|error| self.error(error))?,
            child_execution_id: row
                .try_get_by_index(8)
                .map_err(|error| self.error(error))?,
        })
    }
}

#[async_trait]
impl WorkflowStore for PgWorkflowStore {
    async fn upsert_definition(&self, definition: &WorkflowDefinition) -> Result<String, AppError> {
        let version = i32::try_from(definition.version)
            .map_err(|_| AppError::bad_request("workflow version out of range"))?;
        let payload = serde_json::to_string(definition).map_err(AppError::internal)?;
        let values: Vec<Value> = vec![
            Uuid::now_v7().into(),
            definition.name.clone().into(),
            version.into(),
            payload.into(),
        ];
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, UPSERT_DEFINITION_SQL, values);
        let row = self
            .connection()
            .query_one(statement)
            .await
            .map_err(|error| self.error(error))?;
        match row {
            Some(row) => {
                let id: Uuid = row
                    .try_get_by_index(0)
                    .map_err(|error| self.error(error))?;
                Ok(id.to_string())
            }
            None => Err(AppError::not_found("workflow definition not found")),
        }
    }

    async fn get_definition(
        &self,
        name: &str,
        version: u32,
    ) -> Result<WorkflowDefinition, AppError> {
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
                serde_json::from_str(&payload).map_err(AppError::internal)
            }
            None => Err(AppError::not_found("workflow definition not found")),
        }
    }

    async fn create_execution(
        &self,
        workflow_id: &str,
        input_ciphertext: &str,
        input_key_id: &str,
    ) -> Result<WorkflowExecution, AppError> {
        let workflow_id = IdParser.uuid(workflow_id)?;
        let values: Vec<Value> = vec![
            Uuid::now_v7().into(),
            workflow_id.into(),
            input_ciphertext.to_owned().into(),
            input_key_id.to_owned().into(),
        ];
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, INSERT_EXECUTION_SQL, values);
        let row = self
            .connection()
            .query_one(statement)
            .await
            .map_err(|error| self.error(error))?;
        match row {
            Some(row) => self.to_execution(&row),
            None => Err(AppError::not_found("workflow execution not found")),
        }
    }

    async fn set_execution_status(&self, execution_id: &str, status: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(execution_id)?;
        if TaskStatus::parse(status).is_none() {
            return Err(AppError::bad_request(format!(
                "unknown execution status: {status}"
            )));
        }
        let values: Vec<Value> = vec![
            id.into(),
            status.to_owned().into(),
            Self::is_terminal(status).into(),
        ];
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            UPDATE_EXECUTION_STATUS_SQL,
            values,
        );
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

    async fn get_execution(&self, execution_id: &str) -> Result<WorkflowExecution, AppError> {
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
            Some(row) => self.to_execution(&row),
            None => Err(AppError::not_found("workflow execution not found")),
        }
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
