use database::Database;
use errors::AppError;
use sea_orm::{ConnectionTrait, DbBackend, JsonValue, Statement, Value as DbValue};
use serde_json::Value;
use uuid::Uuid;

use crate::crud_query::{CrudSql, ListQuery};
use crate::generated_tables::{GeneratedColumn, GeneratedTable};

/// SQL-backed CRUD over one generated table.
///
/// Table and column names come exclusively from generated metadata; values are bound with
/// explicit Postgres casts so no JSON text reaches the database as SQL.
pub struct CrudService {
    database: Database,
}

impl CrudService {
    /// Wraps a database handle.
    #[must_use]
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    /// Lists rows ordered by primary key.
    pub async fn list(
        &self,
        table: &GeneratedTable,
        query: &ListQuery,
    ) -> Result<Vec<Value>, AppError> {
        let (sql, values) = CrudSql.list(table, query)?;
        let mut bound: Vec<DbValue> = values.into_iter().map(DbValue::from).collect();
        bound.push(query.limit().into());
        bound.push(query.offset().into());
        let rows = self
            .database
            .connection()
            .query_all(Statement::from_sql_and_values(
                DbBackend::Postgres,
                sql.as_str(),
                bound,
            ))
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?;
        rows.iter()
            .map(|row| {
                row.try_get_by_index::<JsonValue>(0)
                    .map_err(|error| AppError::Storage(error.to_string()))
            })
            .collect()
    }

    /// Loads one row by primary key.
    pub async fn get(&self, table: &GeneratedTable, primary_key: &str) -> Result<Value, AppError> {
        let sql = format!(
            "SELECT to_jsonb(t) FROM \"{}\" AS t WHERE \"{}\" = $1::{}",
            table.name,
            table.primary_key,
            self.primary_type(table)?
        );
        self.database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                sql.as_str(),
                [primary_key.into()],
            ))
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("{} not found", table.name)))?
            .try_get_by_index::<JsonValue>(0)
            .map_err(|error| AppError::Storage(error.to_string()))
    }

    /// Inserts a row from a JSON body and returns the stored row.
    pub async fn create(&self, table: &GeneratedTable, body: &Value) -> Result<Value, AppError> {
        let mut columns = Vec::new();
        let mut placeholders = Vec::new();
        let mut values = Vec::new();
        for column in self.writable_columns(table) {
            let mut value = body.get(column.name).cloned();
            if column.primary_key && value.is_none() && column.type_tag == "uuid" {
                value = Some(Value::String(Uuid::now_v7().to_string()));
            }
            if let Some(value) = value {
                columns.push(format!("\"{}\"", column.name));
                placeholders.push(format!("${}::{}", values.len() + 1, column.type_tag));
                values.push(self.text_value(value));
            } else if !column.nullable && !column.primary_key {
                return Err(AppError::bad_request(format!(
                    "missing required column {}",
                    column.name
                )));
            }
        }
        if columns.is_empty() {
            return Err(AppError::bad_request("body has no writable columns"));
        }
        let sql = format!(
            "INSERT INTO \"{}\" ({}) VALUES ({}) RETURNING to_jsonb(\"{}\")",
            table.name,
            columns.join(", "),
            placeholders.join(", "),
            table.name
        );
        self.database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                sql.as_str(),
                values.into_iter().map(DbValue::from),
            ))
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?
            .ok_or_else(|| AppError::Storage("insert returned no row".to_owned()))?
            .try_get_by_index::<JsonValue>(0)
            .map_err(|error| AppError::Storage(error.to_string()))
    }

    /// Updates the supplied columns of one row.
    pub async fn patch(
        &self,
        table: &GeneratedTable,
        primary_key: &str,
        body: &Value,
    ) -> Result<Value, AppError> {
        let mut assignments = Vec::new();
        let mut values = Vec::new();
        for column in self.writable_columns(table) {
            if column.primary_key {
                continue;
            }
            if let Some(value) = body.get(column.name) {
                assignments.push(format!(
                    "\"{}\" = ${}::{}",
                    column.name,
                    values.len() + 1,
                    column.type_tag
                ));
                values.push(self.text_value(value.clone()));
            }
        }
        if assignments.is_empty() {
            return Err(AppError::bad_request("body has no writable columns"));
        }
        let pk_placeholder = values.len() + 1;
        let sql = format!(
            "UPDATE \"{}\" SET {} WHERE \"{}\" = ${}::{} RETURNING to_jsonb(\"{}\")",
            table.name,
            assignments.join(", "),
            table.primary_key,
            pk_placeholder,
            self.primary_type(table)?,
            table.name
        );
        let mut bound: Vec<DbValue> = values.into_iter().map(DbValue::from).collect();
        bound.push(primary_key.into());
        self.database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                sql.as_str(),
                bound,
            ))
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("{} not found", table.name)))?
            .try_get_by_index::<JsonValue>(0)
            .map_err(|error| AppError::Storage(error.to_string()))
    }

    /// Deletes one row by primary key.
    pub async fn delete(&self, table: &GeneratedTable, primary_key: &str) -> Result<(), AppError> {
        let sql = format!(
            "DELETE FROM \"{}\" WHERE \"{}\" = $1::{}",
            table.name,
            table.primary_key,
            self.primary_type(table)?
        );
        let result = self
            .database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                sql.as_str(),
                [primary_key.into()],
            ))
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found(format!("{} not found", table.name)));
        }
        Ok(())
    }

    fn writable_columns(&self, table: &GeneratedTable) -> Vec<&GeneratedColumn> {
        table
            .columns
            .iter()
            .filter(|column| !matches!(column.name, "created_at" | "updated_at" | "finished_at"))
            .collect()
    }

    fn primary_type(&self, table: &GeneratedTable) -> Result<&'static str, AppError> {
        table
            .columns
            .iter()
            .find(|column| column.primary_key)
            .map(|column| column.type_tag)
            .ok_or_else(|| AppError::internal(format!("{} has no primary key", table.name)))
    }

    fn text_value(&self, value: Value) -> Option<String> {
        match value {
            Value::Null => None,
            Value::String(text) => Some(text),
            Value::Bool(flag) => Some(flag.to_string()),
            Value::Number(number) => Some(number.to_string()),
            other => Some(other.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use database::DatabaseBuilder;
    use serde_json::json;

    use super::CrudService;
    use crate::generated_tables::tables;

    fn clients() -> &'static crate::generated_tables::GeneratedTable {
        tables()
            .iter()
            .find(|table| table.name == "clients")
            .expect("clients table")
    }

    #[test]
    fn every_table_has_a_primary_key_column() {
        for table in tables() {
            assert!(
                table.columns.iter().any(|column| column.primary_key),
                "{}",
                table.name
            );
        }
    }

    #[tokio::test]
    #[ignore = "requires APP_DATABASE_URL"]
    async fn crud_roundtrip_against_postgres() {
        let url = std::env::var("APP_DATABASE_URL").expect("APP_DATABASE_URL");
        let database = DatabaseBuilder::new(url).build().expect("database");
        database.migrate().await.expect("migrate");
        let service = Arc::new(CrudService::new(database));
        let table = clients();
        let row = service
            .create(table, &json!({"name": "crud-test"}))
            .await
            .expect("create");
        let id = row["id"].as_str().expect("id").to_owned();
        let loaded = service.get(table, &id).await.expect("get");
        assert_eq!(loaded["name"], "crud-test");
        let patched = service
            .patch(table, &id, &json!({"name": "crud-patched"}))
            .await
            .expect("patch");
        assert_eq!(patched["name"], "crud-patched");
        let listed = service
            .list(
                table,
                &crate::crud_query::ListQuery::new(table, Vec::new(), None, 10, 0).expect("query"),
            )
            .await
            .expect("list");
        assert!(listed.iter().any(|row| row["id"] == id));
        service.delete(table, &id).await.expect("delete");
        assert!(service.get(table, &id).await.is_err());
    }
}
