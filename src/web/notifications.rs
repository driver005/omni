//! Notification inbox: read state, delivery status and filters.

use axum::extract::{Path, Query, State};
use axum::response::Html;
use maud::{html, Markup};
use serde::Deserialize;

use crate::db::repo::{NotificationRow, Repo};
use crate::error::AppError;
use crate::state::AppState;

use super::components::empty;
use super::format::ago;
use super::layout::shell;

/// Inbox filter.
#[derive(Debug, Default, Deserialize)]
pub struct InboxQuery {
    /// `unread` to hide read rows, anything else shows all.
    #[serde(default)]
    pub filter: String,
}

impl InboxQuery {
    fn unread_only(&self) -> bool {
        self.filter == "unread"
    }
}

/// Notifications page.
///
/// # Errors
///
/// Returns a storage error when the list query fails.
pub async fn page(
    State(state): State<AppState>,
    Query(query): Query<InboxQuery>,
) -> Result<Html<String>, AppError> {
    let rows = Repo::new(state.database())
        .notifications(100, None, Some(query.unread_only()))
        .await?;
    Ok(Html(
        shell(
            "notifications",
            "Benachrichtigungen",
            html! {
                section class="flex flex-wrap items-end justify-between gap-4" {
                    div {
                        p class="eyebrow" { "Benachrichtigungen" }
                        h1 class="display mt-2 text-4xl" { "Posteingang" }
                        p class="mt-2 max-w-xl text-sm text-muted" { "Neue Treffer und Preisänderungen aus deinen Crawls." }
                    }
                    div class="flex items-center gap-2" {
                        a href="/notifications" class=(chip(query.unread_only())) { "Alle" }
                        a href="/notifications?filter=unread" class=(chip(!query.unread_only())) { "Ungelesen" }
                        button type="button" class="btn-ghost h-9" hx-post="/notifications/read-all" hx-target="#notification-list" hx-swap="innerHTML" { "Alle als gelesen" }
                    }
                }
                div id="notification-list" class="mt-6" { (list(&rows, query.unread_only())) }
            },
        )
        .into_string(),
    ))
}

/// Marks one notification read and returns the refreshed list.
///
/// # Errors
///
/// Returns a storage error when the update or list query fails.
pub async fn mark_read(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<InboxQuery>,
) -> Result<Html<String>, AppError> {
    let repo = Repo::new(state.database());
    repo.mark_read(&id).await?;
    let rows = repo
        .notifications(100, None, Some(query.unread_only()))
        .await?;
    Ok(Html(list(&rows, query.unread_only()).into_string()))
}

/// Marks every notification read and returns the refreshed list.
///
/// # Errors
///
/// Returns a storage error when the update or list query fails.
pub async fn mark_all(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let repo = Repo::new(state.database());
    repo.mark_all_read().await?;
    let rows = repo.notifications(100, None, None).await?;
    Ok(Html(list(&rows, false).into_string()))
}

fn chip(active: bool) -> &'static str {
    if active {
        "chip chip-active"
    } else {
        "chip"
    }
}

fn list(rows: &[NotificationRow], unread_only: bool) -> Markup {
    if rows.is_empty() {
        return empty(
            if unread_only {
                "Nichts Ungelesenes"
            } else {
                "Noch keine Benachrichtigungen"
            },
            "Sobald ein Crawl neue Angebote oder Preisänderungen findet, landen sie hier.",
            Some(("/searches", "Suchen öffnen")),
        );
    }
    let filter = if unread_only { "?filter=unread" } else { "" };
    html! {
        ul class="divide-y divide-line" {
            @for row in rows {
                li class=(format!("flex flex-wrap items-start gap-4 py-4 {}", if row.read_at.is_none() { "" } else { "opacity-60" })) {
                    div class="min-w-0 flex-1" {
                        div class="flex flex-wrap items-center gap-2" {
                            @if row.kind == "price_drop" {
                                span class="tag-fair" { "↓ Preis gesunken" }
                            } @else {
                                span class="tag-good" { "✦ Neuer Treffer" }
                            }
                            @if row.read_at.is_none() {
                                span class="h-1.5 w-1.5 rounded-full bg-brand" title="Ungelesen" {}
                            }
                            h3 class="text-sm font-medium" { (row.title) }
                        }
                        p class="mt-1 text-sm text-muted" { (row.body) }
                        p class="mt-1 flex flex-wrap items-center gap-3 text-xs text-muted" {
                            span { (ago(&row.created_at)) }
                            @if let Some(product) = &row.product_id {
                                a href=(format!("/products/{product}")) class="btn-link text-xs" { "Produkt öffnen" }
                            }
                            @if row.sent_at.is_some() {
                                span { "gesendet" }
                            } @else {
                                span { "wartet auf Versand" }
                            }
                        }
                    }
                    @if row.read_at.is_none() {
                        button type="button" class="btn-ghost h-8 text-xs" hx-post=(format!("/notifications/{}/read{filter}", row.id)) hx-target="#notification-list" hx-swap="innerHTML" { "Gelesen" }
                    }
                }
            }
        }
    }
}
