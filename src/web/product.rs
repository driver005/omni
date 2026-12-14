//! Product detail: price history, stats, ranked offers and product data.

use axum::extract::{Path, State};
use axum::response::Html;
use maud::{html, Markup, PreEscaped};
use serde_json::json;

use crate::ai::FairPrice;
use crate::db::repo::{OfferRow, Repo};
use crate::error::AppError;
use crate::state::AppState;

use super::components::{empty, price, rating};
use super::format::ago;
use super::layout::shell;

/// Product page.
///
/// # Errors
///
/// Returns not-found for an unknown product and a storage error when a query fails.
pub async fn page(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Html<String>, AppError> {
    let repo = Repo::new(state.database());
    let product = repo
        .product(&id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("product {id}")))?;
    let offers = repo.offers(&id).await?;
    let points = repo.history(&id).await?;
    let prices: Vec<i64> = points.iter().map(|point| point.price_cents).collect();
    let fair = FairPrice::from_prices(&prices);
    let best = prices.iter().copied().min().unwrap_or(0);
    let chart = json!({
        "labels": points.iter().map(|point| point.observed_at.clone()).collect::<Vec<_>>(),
        "values": prices.iter().map(|cents| *cents as f64 / 100.0).collect::<Vec<_>>(),
        "median": fair.median_cents as f64 / 100.0,
    });
    Ok(Html(
        shell(
            "products",
            &product.name,
            html! {
                nav class="text-xs text-muted" aria-label="Brotkrumen" {
                    a href="/products" class="hover:text-ink" { "Produkte" }
                    span class="px-2" { "/" }
                    span class="text-ink" { (product.name) }
                }
                section class="mt-4 flex flex-wrap items-end justify-between gap-4" {
                    div {
                        p class="eyebrow" { (product.category_id.clone().unwrap_or_else(|| "Produkt".to_owned())) }
                        h1 class="display mt-2 text-4xl" { (product.name) }
                        p class="mt-2 text-sm text-muted" { (product.listings) " verknüpfte Angebote · " (points.len()) " Preisbeobachtungen" }
                    }
                    div class="flex items-center gap-2" {
                        a href=(format!("/listings?product={}", product.id)) class="btn-ghost" { "Angebote ansehen" }
                        a href="#offers" class="btn-primary" { "Beste Angebote" }
                    }
                }

                section class="mt-8 grid grid-cols-2 gap-x-8 gap-y-6 border-y border-line py-6 sm:grid-cols-4" {
                    div { p class="kpi-label" { "Bestpreis" } p class="kpi-value" { (price(if best > 0 { Some(best) } else { None })) } }
                    div { p class="kpi-label" { "Median" } p class="kpi-value" { (price((fair.median_cents > 0).then_some(fair.median_cents))) } }
                    div { p class="kpi-label" { "Spanne" } p class="mt-1 display text-2xl num" {
                        (price((fair.low_cents > 0).then_some(fair.low_cents))) " – " (price((fair.high_cents > 0).then_some(fair.high_cents)))
                    } }
                    div { p class="kpi-label" { "Bewertung" } div class="mt-2" { (rating(best_score(&offers))) } }
                }

                div class="mt-10 grid gap-10 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]" {
                    section class="min-w-0" {
                        div class="flex flex-wrap items-center justify-between gap-3" {
                            h2 class="display text-2xl" { "Preisverlauf" }
                            div class="flex gap-1" role="group" aria-label="Zeitraum" {
                                button type="button" class="chip" data-range="30" { "30 Tage" }
                                button type="button" class="chip" data-range="90" { "90 Tage" }
                                button type="button" class="chip chip-active" data-range="all" { "Alles" }
                            }
                        }
                        div id="price-chart" class="mt-3 h-80 w-full" data-chart=(chart.to_string()) data-product=(product.id) {
                            p class="text-sm text-muted" { "Verlauf wird geladen …" }
                        }
                        p class="mt-2 text-xs text-muted" { "Median als gestrichelte Linie; Beobachtungen aus eigenen Crawls." }
                        section id="offers" class="mt-10" {
                            h2 class="display text-2xl" { "Beste Angebote" }
                            @if offers.is_empty() {
                                (empty("Noch keine Angebote", "Sobald ein Crawl dieses Produkt erneut findet, erscheinen hier die Angebote.", None))
                            } @else {
                                ul class="mt-2 divide-y divide-line" {
                                    @for offer in &offers {
                                        (offer_row(offer))
                                    }
                                }
                            }
                        }
                    }
                    aside class="flex min-w-0 flex-col gap-8" {
                        section {
                            h2 class="display text-xl" { "Produktdaten" }
                            dl class="mt-3 divide-y divide-line text-sm" {
                                div class="flex justify-between gap-4 py-2.5" { dt class="text-muted" { "Marke" } dd { (product.brand.clone().unwrap_or_else(|| "—".to_owned())) } }
                                div class="flex justify-between gap-4 py-2.5" { dt class="text-muted" { "Kategorie" } dd { (product.category_id.clone().unwrap_or_else(|| "—".to_owned())) } }
                                div class="flex justify-between gap-4 py-2.5" { dt class="text-muted" { "Beobachtungen" } dd class="num" { (points.len()) } }
                                div class="flex justify-between gap-4 py-2.5" { dt class="text-muted" { "Aktualisiert" } dd { (points.last().map(|point| ago(&point.observed_at)).unwrap_or_else(|| "—".to_owned())) } }
                            }
                        }
                        section class="rounded-xl border border-line bg-surface p-5" {
                            h2 class="display text-xl" { "Preisalarm" }
                            p class="mt-2 text-sm text-muted" { "Alerts laufen über den Scheduler und die Kanäle aus den Einstellungen." }
                            a href="/notifications" class="btn-ghost mt-4" { "Benachrichtigungen" }
                        }
                    }
                }
                script { (PreEscaped(CHART_SCRIPT)) }
            },
        )
        .into_string(),
    ))
}

fn best_score(offers: &[OfferRow]) -> Option<f64> {
    offers
        .iter()
        .filter_map(|offer| offer.deal_score)
        .fold(None, |best: Option<f64>, score| {
            Some(best.map_or(score, |value| value.min(score)))
        })
}

fn offer_row(offer: &OfferRow) -> Markup {
    html! {
        li class="flex flex-wrap items-center gap-4 py-4" {
            div class="min-w-0 flex-1" {
                a href=(offer.url) target="_blank" rel="noopener" class="block truncate text-sm font-medium hover:underline" { (offer.title) }
                p class="mt-0.5 flex flex-wrap items-center gap-1.5 text-xs text-muted" {
                    (offer.location.clone().unwrap_or_else(|| "Ort unbekannt".to_owned()))
                    @if offer.source != "kleinanzeigen" {
                        span class="rounded-full bg-brand-soft px-1.5 py-0.5 text-[10px] font-semibold text-brand-strong" { (super::sources_label(&offer.source)) }
                    }
                    @if let Some(summary) = &offer.summary {
                        " · " (summary)
                    }
                }
            }
            div class="w-24 text-right num text-base font-medium" { (price(offer.price_cents)) }
            div class="hidden w-28 justify-end sm:flex" { (rating(offer.deal_score)) }
            a href=(offer.url) target="_blank" rel="noopener" class="btn-ghost h-8 w-8 px-0" aria-label="Anzeige öffnen" { "↗" }
        }
    }
}

const CHART_SCRIPT: &str = r#"
document.addEventListener('DOMContentLoaded', () => {
  const host = document.getElementById('price-chart');
  if (!host || !window.uPlot) return;
  const data = JSON.parse(host.dataset.chart || '{}');
  const labels = data.labels || [];
  const values = data.values || [];
  const median = Number(data.median || 0);
  if (!labels.length) {
    host.innerHTML = '<p class="text-sm text-muted">Noch keine Preisbeobachtungen.</p>';
    return;
  }
  const times = labels.map(v => Date.parse(v) / 1000);
  const style = getComputedStyle(document.documentElement);
  const brand = style.getPropertyValue('--c-brand').trim() || '#0e7a3d';
  const muted = style.getPropertyValue('--c-muted').trim() || '#6f7a6e';
  const line = style.getPropertyValue('--c-line').trim() || '#e5e2dd';
  host.innerHTML = '';
  const plot = new uPlot({
    width: host.clientWidth, height: 320,
    padding: [12, 8, 0, 8],
    cursor: { y: false },
    legend: { show: false },
    scales: { x: { time: true } },
    series: [
      {},
      { label: 'Preis', stroke: brand, width: 2, fill: brand + '14' },
      { label: 'Median', stroke: muted, width: 1, dash: [5, 4], points: { show: false } }
    ],
    axes: [
      { stroke: muted, grid: { stroke: line, width: 1 }, ticks: { stroke: line }, size: 28,
        values: (u, splits) => splits.map(t => new Date(t * 1000).toLocaleDateString('de-DE', { day: '2-digit', month: '2-digit' })) },
      { stroke: muted, grid: { stroke: line, width: 1 }, ticks: { stroke: line }, size: 56 }
    ]
  }, [times, values, values.map(() => median)], host);
  let active = 'all';
  const draw = () => {
    const days = active === 'all' ? Infinity : Number(active);
    const cutoff = active === 'all' ? -Infinity : Date.now() / 1000 - days * 86400;
    const idx = times.map((t, i) => t >= cutoff ? i : -1).filter(i => i >= 0);
    const from = idx.length ? idx[0] : 0;
    plot.setData([times.slice(from), values.slice(from), values.slice(from).map(() => median)]);
    plot.setScale('x', { min: times[from], max: times[times.length - 1] });
  };
  host.closest('section').querySelectorAll('[data-range]').forEach(button => {
    button.addEventListener('click', () => {
      active = button.dataset.range;
      host.closest('section').querySelectorAll('[data-range]').forEach(other => other.classList.toggle('chip-active', other === button));
      draw();
    });
  });
  new ResizeObserver(() => plot.setSize({ width: host.clientWidth, height: 320 })).observe(host);
});
"#;
