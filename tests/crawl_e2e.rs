//! End-to-end crawl against a local mock of the app JSON API.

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

const SEARCH: &str = include_str!("fixtures/upstream/search.json");
const LISTING: &str = include_str!("fixtures/upstream/listing.json");

async fn search_page() -> Html<&'static str> {
    Html(SEARCH)
}

async fn listing_page() -> Html<&'static str> {
    Html(LISTING)
}

#[tokio::test]
async fn crawl_reads_the_api_and_stores_products_prices_and_alerts() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = listener.local_addr().expect("addr");
    let base = format!("http://{address}");
    let app = Router::new()
        .route("/api/ads.json", get(search_page))
        .route("/api/ads/{*rest}", get(listing_page));
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("upstream");
    });

    let dir = tempfile::tempdir().expect("dir");
    let url = format!("sqlite://{}/crawl.db?mode=rwc", dir.path().display());
    let database = db::connect(&url).await.expect("database");
    let config = Config::from_env().expect("config");
    let client = ScrapeClient::with_base(&config, &base).expect("client");
    let analyst: Arc<dyn PriceAnalyst> = Arc::new(HeuristicAnalyst);

    let report = run_keyword_search(&database, &client, analyst.as_ref(), "fahrrad", 1)
        .await
        .expect("crawl");

    assert_eq!(report.fetched, 2, "two ads in the fixture page");
    assert_eq!(report.details, 2, "both detail calls succeeded");
    assert_eq!(
        report.inserted + report.updated,
        2,
        "both rows were written (the fixture detail repeats one id)"
    );
    assert!(report.errors.is_empty(), "errors: {:?}", report.errors);

    for (sql, label) in [
        ("SELECT count(*) FROM listings", "listings"),
        ("SELECT count(*) FROM products", "products"),
        ("SELECT count(*) FROM price_points", "price_points"),
        ("SELECT count(*) FROM listing_analyses", "listing_analyses"),
        ("SELECT count(*) FROM crawl_runs", "crawl_runs"),
        (
            "SELECT count(*) FROM notifications WHERE kind = 'new_listing'",
            "notifications",
        ),
    ] {
        let count = scalar_i64(&database, sql, Vec::new()).await.expect(label);
        assert!(count >= 1, "{label} should be populated, got {count}");
    }
}
