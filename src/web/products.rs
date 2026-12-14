//! Product index with search, sorting and sparklines.

use axum::extract::{Query, State};
use axum::response::Html;
use maud::{html, Markup};
use serde::Deserialize;

use crate::db::repo::{ProductSummary, Repo};
use crate::error::AppError;
use crate::state::AppState;

use super::components::{empty, price, rating, sparkline, thumb};
use super::format::ago;
use super::layout::shell;

/// Index filters.
#[derive(Debug, Deserialize)]
pub struct ProductQuery {
    /// Free text over name and brand.
    #[serde(default)]
    pub q: String,
    /// `deals`, `listings`, `price` or `recent`.
    #[serde(default)]
    pub sort: String,
}

/// Product index page.
///
/// # Errors
///
/// Returns a storage error when the query fails.
pub async fn page(
    State(state): State<AppState>,
    Query(query): Query<ProductQuery>,
) -> Result<Html<String>, AppError> {
    let products = load(&state, &query).await?;
    Ok(Html(
        shell(
            "products",
            "Produkte",
            html! {
                section class="flex flex-wrap items-end justify-between gap-4" {
                    div {
                        p class="eyebrow" { "Produkte" }
                        h1 class="display mt-2 text-4xl" { "Preisvergleich" }
                        p class="mt-2 max-w-xl text-sm text-muted" { "Jedes Produkt bündelt seine Angebote und die eigene Preishistorie." }
                    }
                    p class="text-sm text-muted" { (products.len()) " Produkte" }
                }
                form class="mt-6 flex flex-wrap items-end gap-3 border-y border-line py-4" hx-get="/partials/products" hx-target="#product-list" hx-trigger="keyup changed delay:300ms, change from:select" {
                    label class="flex min-w-[16rem] flex-1 flex-col gap-1.5 text-sm" {
                        span class="font-medium" { "Suchen" }
                        input class="input" type="search" name="q" value=(query.q) placeholder="Produkt oder Marke";
                    }
                    label class="flex flex-col gap-1.5 text-sm" {
                        span class="font-medium" { "Sortierung" }
                        select class="input w-48" name="sort" {
                            option value="deals" selected[query.sort.is_empty() || query.sort == "deals"] { "Beste Deals" }
                            option value="listings" selected[query.sort == "listings"] { "Meiste Angebote" }
                            option value="price" selected[query.sort == "price"] { "Günstigster Preis" }
                            option value="recent" selected[query.sort == "recent"] { "Zuletzt gesehen" }
                        }
                    }
                }
                div id="product-list" class="mt-2" { (list(&products)) }
            },
        )
        .into_string(),
    ))
}

/// Product list fragment for htmx.
///
/// # Errors
///
/// Returns a storage error when the query fails.
pub async fn partial(
    State(state): State<AppState>,
    Query(query): Query<ProductQuery>,
) -> Result<Html<String>, AppError> {
    let products = load(&state, &query).await?;
    Ok(Html(list(&products).into_string()))
}

async fn load(state: &AppState, query: &ProductQuery) -> Result<Vec<ProductSummary>, AppError> {
    Repo::new(state.database())
        .product_summaries(&query.q, &query.sort, 200, 0)
        .await
}

fn list(products: &[ProductSummary]) -> Markup {
    if products.is_empty() {
        return empty(
            "Keine Produkte gefunden",
            "Passe die Suche an oder starte einen Crawl, um Produkte aufzubauen.",
            Some(("/searches", "Suche anlegen")),
        );
    }
    html! {
        ul class="divide-y divide-line" {
            @for product in products {
                li class="flex items-center gap-4 py-4" {
                    (thumb(&product.name, None))
                    div class="min-w-0 flex-1" {
                        a href=(format!("/products/{}", product.id)) class="display block truncate text-lg hover:underline" { (product.name) }
                        p class="mt-0.5 flex flex-wrap items-center gap-2 text-xs text-muted" {
                            span { (product.brand.clone().unwrap_or_else(|| "Ohne Marke".to_owned())) }
                            span { "·" }
                            span { (product.category_id.clone().unwrap_or_else(|| "ohne Kategorie".to_owned())) }
                            span { "·" }
                            span { (product.listings) " " (if product.listings == 1 { "Angebot" } else { "Angebote" }) }
                            @if let Some(seen) = &product.last_seen {
                                span { "·" }
                                span { (ago(seen)) }
                            }
                        }
                    }
                    div class="hidden md:block" { (sparkline(&product.series)) }
                    div class="w-24 shrink-0 text-right sm:w-32" {
                        p class="num whitespace-nowrap text-lg font-medium" { (price(product.min_price)) }
                        p class="mt-1 text-[11px] text-muted" { "günstigstes Angebot" }
                    }
                    div class="hidden w-28 justify-end lg:flex" { (rating(product.best_score)) }
                }
            }
        }
    }
}
