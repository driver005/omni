//! Saved search management: list, create, toggle and crawl now.

use axum::extract::{Path, State};
use axum::response::{Html, IntoResponse, Redirect};
use axum::Form;
use maud::{html, Markup};
use serde::Deserialize;

use crate::db::repo::{Repo, SearchRow};
use crate::error::AppError;
use crate::jobs::run_search;
use crate::state::AppState;

use super::components::empty;
use super::format::ago;
use super::layout::{shell, toast};

/// New search form body.
#[derive(Debug, Deserialize)]
pub struct NewSearch {
    /// Display name.
    #[serde(default)]
    pub name: String,
    /// Upstream keywords.
    #[serde(default)]
    pub query: String,
    /// Seconds between runs.
    #[serde(default = "default_interval")]
    pub interval_seconds: i64,
    /// Source key: kleinanzeigen, amazon or ebay.
    #[serde(default = "default_source")]
    pub source: String,
}

fn default_source() -> String {
    "kleinanzeigen".to_owned()
}

fn default_interval() -> i64 {
    3600
}

/// Searches page.
///
/// # Errors
///
/// Returns a storage error when the list query fails.
pub async fn page(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let searches = Repo::new(state.database()).searches().await?;
    Ok(Html(
        shell(
            "searches",
            "Suchen",
            html! {
                section class="flex flex-wrap items-end justify-between gap-4" {
                    div {
                        p class="eyebrow" { "Suchen" }
                        h1 class="display mt-2 text-4xl" { "Suchaufträge" }
                        p class="mt-2 max-w-xl text-sm text-muted" { "Gespeicherte Suchen crawlen automatisch im Intervall und respektieren die Rate des Crawlers." }
                    }
                }
                div class="mt-8 grid gap-10 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]" {
                    div id="search-list" class="min-w-0" { (list(&searches)) }
                    aside class="min-w-0 rounded-xl border border-line bg-surface p-6" {
                        h2 class="display text-2xl" { "Neue Suche" }
                        form method="post" action="/searches" class="mt-4 flex flex-col gap-4" {
                            label class="flex flex-col gap-1.5 text-sm" {
                                span class="font-medium" { "Name" }
                                input class="input" name="name" required placeholder="Sony OLED 55 Zoll";
                            }
                            label class="flex flex-col gap-1.5 text-sm" {
                                span class="font-medium" { "Suchbegriff" }
                                input class="input" name="query" required placeholder="sony oled 55";
                            }
                            label class="flex flex-col gap-1.5 text-sm" {
                                span class="font-medium" { "Quelle" }
                                select class="input" name="source" {
                                    option value="kleinanzeigen" selected { "Kleinanzeigen" }
                                    option value="amazon" { "Amazon" }
                                    option value="ebay" { "eBay" }
                                }
                            }
                            label class="flex flex-col gap-1.5 text-sm" {
                                span class="font-medium" { "Intervall" }
                                select class="input" name="interval_seconds" {
                                    option value="900" { "alle 15 Minuten" }
                                    option value="1800" { "alle 30 Minuten" }
                                    option value="3600" selected { "stündlich" }
                                    option value="21600" { "alle 6 Stunden" }
                                    option value="86400" { "täglich" }
                                }
                            }
                            button type="submit" class="btn-primary mt-1" { "Suche speichern" }
                        }
                        p class="mt-4 text-xs text-muted" { "Benachrichtigungen laufen über ntfy oder Telegram, sobald ein Kanal in den Einstellungen konfiguriert ist." }
                    }
                }
            },
        )
        .into_string(),
    ))
}

/// Creates a saved search and returns to the list.
///
/// # Errors
///
/// Returns a bad-request error for blank fields.
pub async fn create(
    State(state): State<AppState>,
    Form(form): Form<NewSearch>,
) -> Result<impl IntoResponse, AppError> {
    if form.name.trim().is_empty() || form.query.trim().is_empty() {
        return Err(AppError::BadRequest(
            "Name und Suchbegriff sind nötig".to_owned(),
        ));
    }
    let source = if form.source.trim().is_empty() {
        "kleinanzeigen"
    } else {
        form.source.trim()
    };
    if !crate::sources::is_search_source(source) {
        return Err(AppError::BadRequest(format!(
            "unsupported search source '{source}'"
        )));
    }
    Repo::new(state.database())
        .create_search(
            form.name.trim(),
            form.query.trim(),
            form.interval_seconds,
            source,
        )
        .await?;
    Ok(Redirect::to("/searches"))
}

/// Flips one search on or off and returns the refreshed list.
///
/// # Errors
///
/// Returns not-found for an unknown id and a storage error otherwise.
pub async fn toggle(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Html<String>, AppError> {
    let repo = Repo::new(state.database());
    repo.toggle_search(&id).await?;
    let searches = repo.searches().await?;
    Ok(Html(list(&searches).into_string()))
}

/// Runs one saved search immediately and answers a toast.
///
/// # Errors
///
/// Returns not-found for an unknown id and an upstream error when the crawl fails.
pub async fn crawl(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Html<String>, AppError> {
    let (query, source) = Repo::new(state.database()).search_target(&id).await?;
    let context = crate::jobs::SearchContext {
        client: state.scraper(),
        analyst: state.analyst().as_ref(),
        config: state.config().sources(),
    };
    let report = run_search(state.database(), &context, &source, &query, 1, Some(&id)).await?;
    let kind = if report.errors.is_empty() {
        "good"
    } else {
        "bad"
    };
    Ok(Html(
        toast(
            kind,
            &format!(
                "{} Anzeigen gelesen, {} neu, {} aktualisiert, {} Fehler.",
                report.fetched,
                report.inserted,
                report.updated,
                report.errors.len()
            ),
        )
        .into_string(),
    ))
}

fn list(searches: &[SearchRow]) -> Markup {
    if searches.is_empty() {
        return empty(
            "Noch keine Suchen",
            "Lege rechts eine Suche an; der Scheduler crawlt sie danach automatisch.",
            None,
        );
    }
    html! {
        ul class="divide-y divide-line" {
            @for search in searches {
                li class="py-5" {
                    div class="flex flex-wrap items-start justify-between gap-3" {
                        div class="min-w-0" {
                            div class="flex flex-wrap items-center gap-2" {
                                h3 class="display text-xl" { (search.name) }
                                @if search.enabled {
                                    span class="tag-good" { "aktiv" }
                                } @else {
                                    span class="tag-neutral" { "pausiert" }
                                }
                            }
                            p class="mt-1 text-sm text-muted" {
                                "„" (search.query) "“ · " (interval_label(search.interval_seconds))
                                @if search.source != "kleinanzeigen" {
                                    " · " (super::sources_label(&search.source))
                                }
                            }
                            p class="mt-1 text-xs text-muted" {
                                @if let Some(last) = &search.last_run {
                                    "Letzter Lauf " (ago(last))
                                    @if search.last_finished.is_none() {
                                        " (läuft)"
                                    }
                                } @else {
                                    "Noch nicht gelaufen"
                                }
                            }
                        }
                        div class="flex items-center gap-2" {
                            button type="button" class="btn-ghost h-9" hx-post=(format!("/searches/{}/crawl", search.id)) hx-target="#toast" hx-swap="innerHTML" hx-disabled-elt="this" {
                                "Jetzt crawlen"
                            }
                            button type="button" class="btn-ghost h-9" hx-post=(format!("/searches/{}/toggle", search.id)) hx-target="#search-list" hx-swap="innerHTML" aria-pressed=(search.enabled.to_string()) {
                                @if search.enabled { "Pausieren" } @else { "Aktivieren" }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn interval_label(seconds: i64) -> String {
    match seconds {
        value if value < 3600 => format!("alle {} Min.", (value / 60).max(1)),
        value if value < 86_400 => format!("alle {} Std.", (value / 3600).max(1)),
        value => format!("alle {} Tage", (value / 86_400).max(1)),
    }
}
