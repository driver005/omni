//! End-to-end crawl against a local mock upstream.

use std::sync::Arc;

use axum::response::Html;
use axum::routing::get;
use axum::Router;
use kleinanzeigen::ai::{HeuristicAnalyst, PriceAnalyst};
use kleinanzeigen::config::Config;
use kleinanzeigen::db;
use kleinanzeigen::db::query::scalar_i64;
use kleinanzeigen::jobs::run_keyword_search;
use kleinanzeigen::scrape::ScrapeClient;
use tokio::net::TcpListener;

fn search_page(base: &str) -> String {
    format!(
        r#"<html><body><div id="srchresult">
            <div class="breadcrump-summary">1 Ergebnis</div>
            <article class="aditem" data-adid="777">
              <div class="aditem-main">
                <div class="aditem-main--top">
                  <div class="aditem-main--top--left">13595 Spandau</div>
                  <div class="aditem-main--top--right">Heute</div>
                </div>
                <a class="ellipsis" href="{base}/s-anzeige/sony-tv/777-175-3433">Sony KD-55XF9005 55 Zoll</a>
                <div class="aditem-main--middle--price-shipping--price">349 €</div>
              </div>
            </article>
            <div class="pagination"><a class="pagination-page" data-page="1">1</a></div>
        </div></body></html>"#
    )
}

async fn detail_page() -> Html<&'static str> {
    Html(
        r#"<html><body>
        <h1 id="viewad-title">Sony KD-55XF9005 55 Zoll 4K</h1>
        <h2 id="viewad-price">349 €</h2>
        <p id="viewad-locality">13595 Spandau</p>
        <div id="viewad-description-text">Sehr guter Zustand, Abholung.</div>
        <span id="viewad-cntr-num">12</span>
        <ul class="addetailslist">
          <li class="addetailslist--detail">Marke <span class="addetailslist--detail--value">Sony</span></li>
        </ul>
        <div id="viewad-contact"><span class="text-bold">Max</span></div>
        </body></html>"#,
    )
}

#[tokio::test]
async fn crawl_stores_listing_product_price_and_analysis() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = listener.local_addr().expect("addr");
    let upstream_base = format!("http://{address}");
    let base = upstream_base.clone();
    let app = Router::new()
        .route(
            "/s-suchanfrage.html",
            get(move || {
                let base = base.clone();
                async move { Html(search_page(&base)) }
            }),
        )
        .route("/s-anzeige/{*rest}", get(detail_page));
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("upstream");
    });

    let dir = tempfile::tempdir().expect("dir");
    let url = format!("sqlite://{}/crawl.db?mode=rwc", dir.path().display());
    let database = db::connect(&url).await.expect("database");
    let config = Config::from_env().expect("config");
    let client = ScrapeClient::with_base(&config, &upstream_base).expect("client");
    let analyst: Arc<dyn PriceAnalyst> = Arc::new(HeuristicAnalyst);

    let report = run_keyword_search(&database, &client, analyst.as_ref(), "sony tv", 1)
        .await
        .expect("crawl");

    assert_eq!(report.fetched, 1, "one card");
    assert_eq!(report.details, 1, "one detail");
    assert_eq!(report.inserted, 1, "new listing");
    assert!(report.errors.is_empty(), "errors: {:?}", report.errors);

    for (sql, expected, label) in [
        ("SELECT count(*) FROM listings", 1, "listings"),
        ("SELECT count(*) FROM products", 1, "products"),
        ("SELECT count(*) FROM price_points", 1, "price_points"),
        (
            "SELECT count(*) FROM listing_analyses",
            1,
            "listing_analyses",
        ),
        ("SELECT count(*) FROM crawl_runs", 1, "crawl_runs"),
        (
            "SELECT count(*) FROM notifications WHERE kind = 'new_listing'",
            1,
            "notifications",
        ),
    ] {
        let count = scalar_i64(&database, sql, Vec::new()).await.expect(label);
        assert_eq!(count, expected, "{label}");
    }
}
