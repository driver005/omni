use axum::extract::{Path, Query, State};
use axum::Json;
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::db::repo::Repo;
use crate::error::AppError;
use crate::state::AppState;

/// Query for the recent listing feed.
#[derive(Debug, Deserialize)]
pub struct RecentQuery {
    /// Max rows, capped at 200.
    #[serde(default = "default_limit")]
    pub limit: i64,
}

fn default_limit() -> i64 {
    50
}

/// Lists the most recent listings.
///
/// # Errors
///
/// Returns a storage error when the query fails.
pub async fn recent(
    State(state): State<AppState>,
    Query(query): Query<RecentQuery>,
) -> Result<Json<Value>, AppError> {
    let rows = Repo::new(state.database())
        .recent(query.limit.clamp(1, 200))
        .await?;
    Ok(Json(json!(rows)))
}

/// Returns the stored raw JSON for one listing.
///
/// # Errors
///
/// Returns not-found when the listing is unknown.
pub async fn detail(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = state
        .database()
        .query_one(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            "SELECT raw_json FROM listings WHERE id = ?1",
            [id.clone().into()],
        ))
        .await?
        .ok_or_else(|| AppError::NotFound(format!("listing {id}")))?;
    let raw: Option<String> = row.try_get_by_index(0)?;
    let value: Value = match raw {
        Some(text) => serde_json::from_str(&text)?,
        None => Value::Null,
    };
    Ok(Json(value))
}
