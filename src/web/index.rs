use axum::extract::State;
use axum::response::Html;
use maud::{html, Markup, DOCTYPE};

use crate::db::repo::{ProductRow, Repo};
use crate::error::AppError;
use crate::state::AppState;

/// Dashboard shell.
///
/// # Errors
///
/// Returns a storage error when the counters cannot be read.
pub async fn index(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let listings = crate::db::query::scalar_i64(
        state.database(),
        "SELECT count(*) FROM listings",
        Vec::new(),
    )
    .await
    .unwrap_or(0);
    let products = crate::db::query::scalar_i64(
        state.database(),
        "SELECT count(*) FROM products",
        Vec::new(),
    )
    .await
    .unwrap_or(0);
    let alerts = crate::db::query::scalar_i64(
        state.database(),
        "SELECT count(*) FROM notifications WHERE sent_at IS NULL",
        Vec::new(),
    )
    .await
    .unwrap_or(0);
    let top = Repo::new(state.database())
        .products(10)
        .await
        .unwrap_or_default();
    Ok(Html(page(listings, products, alerts, &top).into_string()))
}

fn page(listings: i64, products: i64, alerts: i64, top: &[ProductRow]) -> Markup {
    html! {
        (DOCTYPE)
        html lang="de" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "Kleinanzeigen Deal Finder" }
                style { (maud::PreEscaped(STYLE)) }
                script src="/static/htmx.min.js" {}
                script src="/static/uplot.iife.min.js" defer {}
                link rel="stylesheet" href="/static/uplot.min.css";
            }
            body {
                header {
                    h1 { "Kleinanzeigen Deal Finder" }
                    p class="muted" { "Local AI pricing over your own SQLite history." }
                }
                main {
                    section class="cards" {
                        article { span class="value" { (listings) } span { "listings" } }
                        article { span class="value" { (products) } span { "products" } }
                        article { span class="value" { (alerts) } span { "pending alerts" } }
                    }
                    section {
                        h2 { "Produkte" }
                        @if top.is_empty() {
                            p class="muted" { "Noch keine Produkte. Starte einen Crawl über die API." }
                        } @else {
                            table {
                                thead { tr { th { "Produkt" } th { "Kategorie" } th { "Marke" } th { "Angebote" } } }
                                tbody {
                                    @for product in top {
                                        tr {
                                            td { a href=(format!("/products/{}", product.id)) { (product.name) } }
                                            td { (product.category_id.clone().unwrap_or_default()) }
                                            td { (product.brand.clone().unwrap_or_default()) }
                                            td { (product.listings) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    section {
                        h2 { "Recent listings" }
                        div id="recent" hx-get="/partials/recent" hx-trigger="load, every 30s" hx-swap="innerHTML" {
                            p class="muted" { "Loading..." }
                        }
                    }
                }
            }
        }
    }
}

const STYLE: &str = r#"
:root { color-scheme: light dark; font-family: system-ui, sans-serif; }
body { margin: 0; padding: 2rem; max-width: 70rem; margin-inline: auto; }
header h1 { margin: 0 0 .25rem; font-size: 1.6rem; }
.muted { opacity: .65; margin: 0; }
.cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr)); gap: 1rem; margin: 2rem 0; }
.cards article { border: 1px solid color-mix(in srgb, currentColor 15%, transparent); border-radius: .75rem; padding: 1rem; display: flex; flex-direction: column; gap: .25rem; }
.cards .value { font-size: 2rem; font-weight: 700; }
table { width: 100%; border-collapse: collapse; }
th, td { text-align: left; padding: .5rem; border-bottom: 1px solid color-mix(in srgb, currentColor 12%, transparent); }
td.price { font-variant-numeric: tabular-nums; }
"#;
