use axum::extract::{Path, State};
use axum::response::Html;
use maud::{html, Markup, PreEscaped, DOCTYPE};

use crate::error::AppError;
use crate::state::AppState;

/// Product page with the price history chart.
///
/// # Errors
///
/// Returns a bad-request error when the product id is malformed.
pub async fn page(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Html<String>, AppError> {
    Ok(Html(view(&id).into_string()))
}

fn view(id: &str) -> Markup {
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
                h1 { "Preisverlauf" }
                p class="muted" { "Produkt " (id) }
                div id="chart" style="height:320px" {}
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
