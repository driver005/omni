//! Editorial dashboard: counters, best deals, price drops and the newest ads.

use axum::extract::State;
use axum::response::Html;
use maud::{html, Markup};

use crate::db::repo::{Dashboard, ListingRow, ProductSummary, Repo};
use crate::error::AppError;
use crate::state::AppState;

use super::components::{empty, kpi, price, rating, sparkline, thumb};
use super::format::{ago, count, date};
use super::layout::shell;

/// Dashboard page.
///
/// # Errors
///
/// Returns a storage error when a counter or feed query fails.
pub async fn page(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let repo = Repo::new(state.database());
    let data = repo.dashboard().await?;
    let recent = repo.recent(6).await?;
    Ok(Html(view(&data, &recent).into_string()))
}

fn view(data: &Dashboard, recent: &[ListingRow]) -> Markup {
    shell(
        "dashboard",
        "Übersicht",
        html! {
            section class="flex flex-wrap items-end justify-between gap-4" {
                div {
                    p class="eyebrow" { "Übersicht · " (date(&chrono::Utc::now().to_rfc3339())) }
                    h1 class="display mt-2 text-4xl sm:text-5xl" { "Deals der Woche" }
                    p class="mt-2 max-w-xl text-sm text-muted" { "Lokale Preisanalyse über deine eigene SQLite-Historie." }
                }
                p class="text-xs text-muted" { "Letzte Beobachtung " (data.best.first().and_then(|p| p.last_seen.as_deref()).map(ago).unwrap_or_else(|| "—".to_owned())) }
            }

            section class="mt-8 grid grid-cols-2 gap-x-8 gap-y-4 border-y border-line py-5 sm:grid-cols-4" {
                (kpi("Anzeigen", count(data.listings), "beobachtet"))
                (kpi("Produkte", count(data.products), "gruppiert"))
                (kpi("Gute Deals", count(data.great_deals), "Score ≤ 0,70"))
                (kpi("Offene Alerts", count(data.pending_alerts), "noch nicht gesendet"))
            }

            div class="mt-10 grid gap-10 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]" {
                section class="min-w-0" {
                    div class="flex items-baseline justify-between gap-4" {
                        h2 class="display text-2xl" { "Beste Deals" }
                        a href="/products" class="btn-link" { "Alle Produkte →" }
                    }
                    @if data.best.is_empty() {
                        div class="mt-4" {
                            (empty("Noch keine Produkte", "Starte einen Crawl, damit Ads gruppiert und gegen die eigene Historie bewertet werden.", Some(("/searches", "Suche anlegen"))))
                        }
                    } @else {
                        ul class="mt-2 divide-y divide-line" {
                            @for product in &data.best {
                                (deal_row(product))
                            }
                        }
                    }
                }

                aside class="flex min-w-0 flex-col gap-8" {
                    section {
                        h2 class="display text-xl" { "Letzte Preisänderungen" }
                        @if data.drops.is_empty() {
                            p class="mt-3 text-sm text-muted" { "Noch keine Preisänderungen erfasst." }
                        } @else {
                            ul class="mt-2 divide-y divide-line" {
                                @for drop in &data.drops {
                                    li class="py-3" {
                                        p class="text-sm" { (drop.title) }
                                        p class="mt-0.5 text-xs text-muted" { (drop.body) }
                                        p class="mt-1 text-[11px] text-muted" { (ago(&drop.created_at)) }
                                    }
                                }
                            }
                        }
                    }
                    section {
                        h2 class="display text-xl" { "Zuletzt gesehen" }
                        ul class="mt-2 divide-y divide-line" {
                            @for row in recent.iter().take(4) {
                                li class="flex items-baseline justify-between gap-3 py-2.5" {
                                    a href=(row.url) target="_blank" rel="noopener" class="line-clamp-1 text-sm hover:underline" { (row.title) }
                                    span class="num shrink-0 text-sm font-medium" { (price(row.price_cents)) }
                                }
                            }
                        }
                    }
                }
            }

            section class="mt-12" {
                div class="flex items-baseline justify-between gap-4" {
                    h2 class="display text-2xl" { "Neuste Anzeigen" }
                    a href="/listings" class="btn-link" { "Alle Anzeigen →" }
                }
                @if recent.is_empty() {
                    (empty("Noch keine Anzeigen", "Ein Crawl über den Button oben legt die ersten Zeilen an.", None))
                } @else {
                    div class="mt-3 overflow-x-auto" {
                        table class="w-full min-w-[36rem]" {
                            thead { tr {
                                th class="table-head py-2 pr-4" { "Anzeige" }
                                th class="table-head py-2 pr-4" { "Preis" }
                                th class="table-head py-2 pr-4" { "Kategorie" }
                                th class="table-head py-2 pr-4" { "Ort" }
                                th class="table-head py-2" { "Gesehen" }
                            } }
                            tbody {
                                @for row in recent {
                                    tr {
                                        td class="table-cell" { a href=(row.url) target="_blank" rel="noopener" class="line-clamp-1 hover:underline" { (row.title) } }
                                        td class="table-cell num whitespace-nowrap text-right font-medium" { (price(row.price_cents)) }
                                        td class="table-cell text-muted" { (row.category_name.clone().unwrap_or_default()) }
                                        td class="table-cell text-muted" { (row.location.clone().unwrap_or_default()) }
                                        td class="table-cell text-muted" { (ago(&row.last_seen)) }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
}

fn deal_row(product: &ProductSummary) -> Markup {
    html! {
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
                }
            }
            div class="hidden sm:block" { (sparkline(&product.series)) }
            div class="w-20 shrink-0 text-right sm:w-28" {
                p class="num whitespace-nowrap text-lg font-medium" { (price(product.min_price)) }
                div class="mt-1 hidden sm:block" { (rating(product.best_score)) }
            }
        }
    }
}
