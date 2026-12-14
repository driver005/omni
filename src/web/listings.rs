//! Listing browser with a persistent filter rail and paginated results.

use axum::extract::{Query, State};
use axum::response::Html;
use maud::{html, Markup};
use serde::Deserialize;

use crate::db::repo::{ListingBrowseRow, ListingFilter, ProductSummary, Repo};
use crate::error::AppError;
use crate::state::AppState;

use super::components::{empty, price, rating, thumb};
use super::format::{ago, count};
use super::layout::shell;

const PER_PAGE: i64 = 25;

/// Browser query string.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct BrowseQuery {
    /// Free text.
    #[serde(default)]
    pub q: String,
    /// Product id.
    #[serde(default)]
    pub product: String,
    /// Minimum price in euros.
    #[serde(default)]
    pub min: String,
    /// Maximum price in euros.
    #[serde(default)]
    pub max: String,
    /// `good`, `fair` or `high`.
    #[serde(default)]
    pub band: String,
    /// Source key filter.
    #[serde(default)]
    pub source: String,
    /// One-based page.
    #[serde(default)]
    pub page: Option<i64>,
}

impl BrowseQuery {
    fn page_number(&self) -> i64 {
        self.page.unwrap_or(1).max(1)
    }

    fn filter(&self) -> ListingFilter {
        ListingFilter {
            query: self.q.trim().to_owned(),
            product: (!self.product.trim().is_empty()).then(|| self.product.trim().to_owned()),
            min_price: euros_to_cents(&self.min),
            max_price: euros_to_cents(&self.max),
            band: (!self.band.trim().is_empty()).then(|| self.band.trim().to_owned()),
            source: (!self.source.trim().is_empty()).then(|| self.source.trim().to_owned()),
            page: self.page_number(),
            per_page: PER_PAGE,
        }
    }

    fn query_string(&self, page: i64) -> String {
        let mut serializer = url::form_urlencoded::Serializer::new(String::new());
        if !self.q.trim().is_empty() {
            serializer.append_pair("q", self.q.trim());
        }
        if !self.product.trim().is_empty() {
            serializer.append_pair("product", self.product.trim());
        }
        if !self.min.trim().is_empty() {
            serializer.append_pair("min", self.min.trim());
        }
        if !self.max.trim().is_empty() {
            serializer.append_pair("max", self.max.trim());
        }
        if !self.band.trim().is_empty() {
            serializer.append_pair("band", self.band.trim());
        }
        if !self.source.trim().is_empty() {
            serializer.append_pair("source", self.source.trim());
        }
        serializer.append_pair("page", &page.to_string());
        serializer.finish()
    }
}

/// Parses `12,50` or `12.50` into cents.
#[must_use]
pub fn euros_to_cents(raw: &str) -> Option<i64> {
    let cleaned = raw.trim().replace(',', ".");
    if cleaned.is_empty() {
        return None;
    }
    let value: f64 = cleaned.parse().ok()?;
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Some((value * 100.0).round() as i64)
}

/// Listing browser page.
///
/// # Errors
///
/// Returns a storage error when a query fails.
pub async fn page(
    State(state): State<AppState>,
    Query(query): Query<BrowseQuery>,
) -> Result<Html<String>, AppError> {
    let repo = Repo::new(state.database());
    let products = repo.product_summaries("", "listings", 100, 0).await?;
    let body = results(&repo, &query, &products).await?;
    Ok(Html(
        shell(
            "listings",
            "Anzeigen",
            html! {
                section class="flex flex-wrap items-end justify-between gap-4" {
                    div {
                        p class="eyebrow" { "Anzeigen" }
                        h1 class="display mt-2 text-4xl" { "Alle Angebote" }
                    }
                }
                form class="mt-6 grid gap-8 lg:grid-cols-[240px_minmax(0,1fr)]" hx-get="/partials/listings" hx-target="#listing-results" hx-trigger="change, keyup changed delay:400ms from:input[type=search], submit" hx-push-url="false" {
                    aside class="flex min-w-0 flex-col gap-5" {
                        div class="flex flex-col gap-1.5 text-sm" {
                            label class="font-medium" for="listing-q" { "Suche" }
                            input id="listing-q" class="input" type="search" name="q" value=(query.q) placeholder="Titel, Produkt, Ort";
                        }
                        div class="flex flex-col gap-1.5 text-sm" {
                            label class="font-medium" for="listing-product" { "Produkt" }
                            select id="listing-product" class="input" name="product" {
                                option value="" { "Alle Produkte" }
                                @for product in &products {
                                    option value=(product.id) selected[query.product == product.id] { (product.name) }
                                }
                            }
                        }
                        div class="flex flex-col gap-1.5 text-sm" {
                            label class="font-medium" for="listing-source" { "Quelle" }
                            select id="listing-source" class="input" name="source" {
                                option value="" { "Alle Quellen" }
                                @for key in ["kleinanzeigen", "amazon", "ebay", "shopify"] {
                                    option value=(key) selected[query.source == key] { (super::sources_label(key)) }
                                }
                            }
                        }
                        div class="flex flex-col gap-1.5 text-sm" {
                            span class="font-medium" { "Preis (€)" }
                            div class="flex items-center gap-2" {
                                input class="input" type="number" min="0" step="1" name="min" value=(query.min) placeholder="min" aria-label="Mindestpreis";
                                span class="text-muted" { "–" }
                                input class="input" type="number" min="0" step="1" name="max" value=(query.max) placeholder="max" aria-label="Höchstpreis";
                            }
                        }
                        div class="flex flex-col gap-1.5 text-sm" {
                            span class="font-medium" { "Bewertung" }
                            div class="flex flex-wrap gap-1.5" {
                                @for (value, label) in [("", "Alle"), ("good", "Sehr gut"), ("fair", "Fair"), ("high", "Zu teuer")] {
                                    label class="chip cursor-pointer has-[:checked]:border-brand has-[:checked]:bg-brand-soft has-[:checked]:text-brand-strong" {
                                        input class="sr-only" type="radio" name="band" value=(value) checked[query.band == value];
                                        (label)
                                    }
                                }
                            }
                        }
                        a href="/listings" class="btn-link" { "Filter zurücksetzen" }
                    }
                    div id="listing-results" class="min-w-0" { (body) }
                }
            },
        )
        .into_string(),
    ))
}

/// Listing results fragment for htmx.
///
/// # Errors
///
/// Returns a storage error when a query fails.
pub async fn partial(
    State(state): State<AppState>,
    Query(query): Query<BrowseQuery>,
) -> Result<Html<String>, AppError> {
    let repo = Repo::new(state.database());
    let products: Vec<ProductSummary> = Vec::new();
    let body = results(&repo, &query, &products).await?;
    Ok(Html(body.into_string()))
}

async fn results(
    repo: &Repo<'_>,
    query: &BrowseQuery,
    _products: &[ProductSummary],
) -> Result<Markup, AppError> {
    let filter = query.filter();
    let (rows, total) = repo.listing_browser(&filter).await?;
    let pages = ((total + PER_PAGE - 1) / PER_PAGE).max(1);
    let page = query.page_number().min(pages);
    let from = if total == 0 {
        0
    } else {
        (page - 1) * PER_PAGE + 1
    };
    let to = ((page - 1) * PER_PAGE + rows.len() as i64).min(total);
    Ok(html! {
        div class="flex flex-wrap items-baseline justify-between gap-2" {
            p class="text-sm text-muted" { "Zeige " (from) "–" (to) " von " (count(total)) " Anzeigen" }
            @if !query.q.trim().is_empty() || !query.product.trim().is_empty() || !query.min.trim().is_empty() || !query.max.trim().is_empty() || !query.band.trim().is_empty() || !query.source.trim().is_empty() {
                a href="/listings" class="btn-link" { "Filter zurücksetzen" }
            }
        }
        @if rows.is_empty() {
            div class="mt-4" {
                (empty("Keine Anzeigen gefunden", "Die Filter passen auf keine gespeicherte Anzeige. Setze sie zurück oder starte einen Crawl.", Some(("/listings", "Filter zurücksetzen"))))
            }
        } @else {
            div class="mt-3 overflow-x-auto" {
                table class="w-full min-w-[44rem]" {
                    thead { tr {
                        th class="table-head py-2 pr-4" { "Anzeige" }
                        th class="table-head py-2 pr-4" { "Produkt" }
                        th class="table-head py-2 pr-4 text-right" { "Preis" }
                        th class="table-head py-2 pr-4" { "Bewertung" }
                    } }
                    tbody {
                        @for row in &rows {
                            (row_markup(row))
                        }
                    }
                }
            }
            nav class="mt-5 flex items-center justify-between gap-3" aria-label="Seiten" {
                @if page > 1 {
                    a class="btn-ghost" href=(format!("/listings?{}", query.query_string(page - 1))) hx-get=(format!("/partials/listings?{}", query.query_string(page - 1))) hx-target="#listing-results" hx-push-url=(format!("/listings?{}", query.query_string(page - 1))) { "← Zurück" }
                } @else {
                    span class="btn-ghost pointer-events-none opacity-40" { "← Zurück" }
                }
                span class="text-xs text-muted" { "Seite " (page) " von " (pages) }
                @if page < pages {
                    a class="btn-ghost" href=(format!("/listings?{}", query.query_string(page + 1))) hx-get=(format!("/partials/listings?{}", query.query_string(page + 1))) hx-target="#listing-results" hx-push-url=(format!("/listings?{}", query.query_string(page + 1))) { "Weiter →" }
                } @else {
                    span class="btn-ghost pointer-events-none opacity-40" { "Weiter →" }
                }
            }
        }
    })
}

fn row_markup(row: &ListingBrowseRow) -> Markup {
    html! {
        tr {
            td class="table-cell" {
                div class="flex items-center gap-3" {
                    (thumb(&row.title, row.image.as_deref()))
                    div class="min-w-0" {
                        a href=(row.url) target="_blank" rel="noopener" class="line-clamp-1 font-medium hover:underline" { (row.title) }
                        p class="mt-0.5 flex flex-wrap items-center gap-1.5 text-xs text-muted" {
                            span { (row.location.clone().unwrap_or_default()) }
                            " · "
                            span { (ago(&row.last_seen)) }
                            @if row.source != "kleinanzeigen" {
                                span class="rounded-full bg-brand-soft px-1.5 py-0.5 text-[10px] font-semibold text-brand-strong" { (super::sources_label(&row.source)) }
                            }
                        }
                    }
                }
            }
            td class="table-cell text-muted" {
                @if let Some(product) = &row.product_name {
                    (product)
                } @else {
                    (row.category_name.clone().unwrap_or_else(|| "—".to_owned()))
                }
            }
            td class="table-cell num whitespace-nowrap text-right font-medium" { (price(row.price_cents)) }
            td class="table-cell" { (rating(row.deal_score)) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::euros_to_cents;

    #[test]
    fn parses_euro_inputs() {
        assert_eq!(euros_to_cents("12,50"), Some(1250));
        assert_eq!(euros_to_cents("12.5"), Some(1250));
        assert_eq!(euros_to_cents(" 0 "), Some(0));
        assert_eq!(euros_to_cents(""), None);
        assert_eq!(euros_to_cents("-3"), None);
        assert_eq!(euros_to_cents("abc"), None);
    }
}
