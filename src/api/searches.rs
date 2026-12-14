use axum::extract::{Path, State};
use axum::Json;
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::error::AppError;
use crate::state::AppState;

/// Saved search creation body.
#[derive(Debug, Deserialize)]
pub struct CreateSearch {
    /// Display name.
    pub name: String,
    /// Keywords sent upstream.
    pub query: String,
    /// Seconds between runs, defaulting to one hour.
    #[serde(default = "default_interval")]
    pub interval_seconds: u32,
    /// Source key: `kleinanzeigen` (default), `amazon` or `ebay`.
    #[serde(default)]
    pub source: Option<String>,
}

fn default_interval() -> u32 {
    3600
}

/// Registers a saved search that the scheduler will pull periodically.
///
/// # Errors
///
/// Returns a bad-request error for blank fields.
pub async fn create(
    State(state): State<AppState>,
    Json(request): Json<CreateSearch>,
) -> Result<Json<Value>, AppError> {
    if request.name.trim().is_empty() || request.query.trim().is_empty() {
        return Err(AppError::BadRequest(
            "name and query are required".to_owned(),
        ));
    }
    let source = request.source.as_deref().unwrap_or("kleinanzeigen").trim();
    if !crate::sources::is_search_source(source) {
        return Err(AppError::BadRequest(format!(
            "unsupported source '{source}': use kleinanzeigen, amazon or ebay"
        )));
    }
    let id = Uuid::now_v7().to_string();
    state
        .database()
        .execute(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            "INSERT INTO searches (id, name, query, interval_seconds, enabled, created_at, source) \
             VALUES (?1, ?2, ?3, ?4, 1, datetime('now'), ?5)",
            vec![
                id.clone().into(),
                request.name.trim().to_owned().into(),
                request.query.trim().to_owned().into(),
                i64::from(request.interval_seconds.max(60)).into(),
                source.to_owned().into(),
            ],
        ))
        .await?;
    Ok(Json(
        json!({ "id": id, "status": "created", "source": source }),
    ))
}

/// Lists saved searches with their last run time.
///
/// # Errors
///
/// Returns a storage error when the query fails.
pub async fn list(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let rows = state
        .database()
        .query_all(Statement::from_string(
            DbBackend::Sqlite,
            "SELECT s.id, s.name, s.query, s.interval_seconds, s.enabled, \
                    (SELECT max(started_at) FROM crawl_runs r WHERE r.search_id = s.id), s.source \
             FROM searches s ORDER BY s.created_at DESC"
                .to_owned(),
        ))
        .await?;
    let mut items = Vec::new();
    for row in rows {
        items.push(json!({
            "id": row.try_get_by_index::<String>(0)?,
            "name": row.try_get_by_index::<String>(1)?,
            "query": row.try_get_by_index::<String>(2)?,
            "interval_seconds": row.try_get_by_index::<i64>(3)?,
            "enabled": row.try_get_by_index::<i64>(4)? == 1,
            "last_run": row.try_get_by_index::<Option<String>>(5)?,
            "source": row.try_get_by_index::<String>(6)?,
        }));
    }
    Ok(Json(json!(items)))
}

/// Disables a saved search.
///
/// # Errors
///
/// Returns not-found when the id is unknown.
pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let updated = state
        .database()
        .execute(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            "UPDATE searches SET enabled = 0 WHERE id = ?1",
            [id.clone().into()],
        ))
        .await?;
    if updated.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("search {id}")));
    }
    Ok(Json(json!({ "id": id, "status": "disabled" })))
}
