use axum::extract::State;
use axum::response::Html;
use maud::{html, Markup};

use crate::db::repo::Repo;
use crate::error::AppError;
use crate::state::AppState;

use super::format::price;

/// Recent listings table fragment polled by htmx.
///
/// # Errors
///
/// Returns a storage error when the query fails.
pub async fn recent(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let rows = Repo::new(state.database()).recent(25).await?;
    Ok(Html(table(&rows).into_string()))
}

fn table(rows: &[crate::db::repo::ListingRow]) -> Markup {
    html! {
        @if rows.is_empty() {
            p class="muted" { "No listings yet. Run a crawl from the API or the form above." }
        } @else {
            table {
                thead { tr { th { "Titel" } th { "Preis" } th { "Ort" } th { "Kategorie" } th { "Gesehen" } } }
                tbody {
                    @for row in rows {
                        tr {
                            td { a href=(row.url) target="_blank" rel="noopener" { (row.title) } }
                            td class="price" { (price(row.price_cents)) }
                            td { (row.location.clone().unwrap_or_default()) }
                            td { (row.category_name.clone().unwrap_or_default()) }
                            td { (row.first_seen.get(0..16).unwrap_or(&row.first_seen)) }
                        }
                    }
                }
            }
        }
    }
}
