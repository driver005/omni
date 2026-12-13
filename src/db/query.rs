use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement, Value};

use crate::error::AppError;

/// Runs a statement with bound values and returns the first column of the first row.
///
/// # Errors
///
/// Returns a storage error when the query fails; not-found when no row is returned.
pub async fn scalar_i64(
    connection: &DatabaseConnection,
    sql: &str,
    values: Vec<Value>,
) -> Result<i64, AppError> {
    let row = connection
        .query_one(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            sql,
            values,
        ))
        .await?
        .ok_or_else(|| AppError::NotFound("query returned no row".to_owned()))?;
    Ok(row.try_get_by_index(0)?)
}

/// Runs a statement with bound values and returns how many rows changed.
///
/// # Errors
///
/// Returns a storage error when the statement fails.
pub async fn execute(
    connection: &DatabaseConnection,
    sql: &str,
    values: Vec<Value>,
) -> Result<u64, AppError> {
    let result = connection
        .execute(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            sql,
            values,
        ))
        .await?;
    Ok(result.rows_affected())
}
