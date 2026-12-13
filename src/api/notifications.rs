use axum::extract::{Query, State};
use axum::Json;
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::error::AppError;
use crate::state::AppState;

/// Query for the notification feed.
#[derive(Debug, Deserialize)]
pub struct NotificationQuery {
    /// Max rows, capped at 200.
    #[serde(default = "default_limit")]
    pub limit: i64,
    /// When true, only rows that were not delivered yet.
    #[serde(default)]
    pub pending: bool,
}

fn default_limit() -> i64 {
    50
}

/// Lists notifications, newest first.
///
/// # Errors
///
/// Returns a storage error when the query fails.
pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<NotificationQuery>,
) -> Result<Json<Value>, AppError> {
    let limit = query.limit.clamp(1, 200);
    let sql = if query.pending {
        "SELECT id, kind, product_id, listing_id, title, body, created_at, sent_at FROM notifications WHERE sent_at IS NULL ORDER BY created_at DESC LIMIT ?1"
    } else {
        "SELECT id, kind, product_id, listing_id, title, body, created_at, sent_at FROM notifications ORDER BY created_at DESC LIMIT ?1"
    };
    let rows = state
        .database()
        .query_all(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            sql,
            [limit.into()],
        ))
        .await?;
    let mut items = Vec::new();
    for row in rows {
        items.push(json!({
            "id": row.try_get_by_index::<String>(0)?,
            "kind": row.try_get_by_index::<String>(1)?,
            "product_id": row.try_get_by_index::<Option<String>>(2)?,
            "listing_id": row.try_get_by_index::<Option<String>>(3)?,
            "title": row.try_get_by_index::<String>(4)?,
            "body": row.try_get_by_index::<String>(5)?,
            "created_at": row.try_get_by_index::<String>(6)?,
            "sent_at": row.try_get_by_index::<Option<String>>(7)?,
        }));
    }
    Ok(Json(json!(items)))
}
