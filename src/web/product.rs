use axum::extract::{Path, State};
use axum::response::Html;
use maud::{html, Markup, PreEscaped, DOCTYPE};

use crate::db::repo::{OfferRow, Repo};
use crate::error::AppError;
use crate::state::AppState;

use super::format::price;

/// Product page with the price chart and the best current offers.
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
    Ok(Html(
        view(&id, &product.name, &offers, points.len()).into_string(),
    ))
}

fn view(id: &str, name: &str, offers: &[OfferRow], observations: usize) -> Markup {
    html! {
        (DOCTYPE)
        html lang="de" {
            head {
                meta charset="utf-8";
                title { "Produkt " (id) }
                link rel="stylesheet" href="/static/uplot.min.css";
                script src="/static/uplot.iife.min.js" {}
                style { "body{font-family:system-ui,sans-serif;margin:2rem auto;max-width:60rem;padding:0 1rem}" }
            }
            body {
                p { a href="/" { "← Dashboard" } }
                h1 { (name) }
                p class="muted" { (observations) " Preisbeobachtungen" }
                div id="chart" style="height:320px" {}
                h2 { "Beste Angebote" }
                @if offers.is_empty() {
                    p class="muted" { "Noch keine Angebote verknüpft." }
                } @else {
                    table {
                        thead { tr { th { "Titel" } th { "Preis" } th { "Score" } th { "Ort" } th { "Analyse" } } }
                        tbody {
                            @for offer in offers {
                                tr {
                                    td { a href=(offer.url) target="_blank" rel="noopener" { (offer.title) } }
                                    td { (price(offer.price_cents)) }
                                    td { (offer.deal_score.map(|score| format!("{:.2}", score)).unwrap_or_else(|| "—".to_owned())) }
                                    td { (offer.location.clone().unwrap_or_default()) }
                                    td { (offer.summary.clone().unwrap_or_default()) }
                                }
                            }
                        }
                    }
                }
                script { (PreEscaped(SCRIPT)) }
            }
        }
    }
}

const SCRIPT: &str = r#"
const id = location.pathname.split('/').pop();
fetch('/api/products/' + encodeURIComponent(id) + '/history')
  .then(r => r.json())
  .then(data => {
    if (!data.values.length) {
      document.getElementById('chart').textContent = 'Noch keine Preisbeobachtungen.';
      return;
    }
    const times = data.labels.map(v => Date.parse(v) / 1000);
    new uPlot({
      width: document.getElementById('chart').clientWidth,
      height: 320,
      series: [{}, { label: 'EUR', stroke: '#2563eb', width: 2 }],
      axes: [{}, { label: 'Preis (EUR)' }],
    }, [times, data.values], document.getElementById('chart'));
  })
  .catch(() => { document.getElementById('chart').textContent = 'Verlauf konnte nicht geladen werden.'; });
"#;
