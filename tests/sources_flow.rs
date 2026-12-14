//! Cross-source flow: Shopify stores, Amazon/eBay saved searches and shared product history.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use kleinanzeigen::ai::{Analyst, HeuristicAnalyst, PriceAnalyst};
use kleinanzeigen::config::Config;
use kleinanzeigen::db;
use kleinanzeigen::db::repo::{ListingFilter, Repo};
use kleinanzeigen::jobs::store_listing_detail;
use kleinanzeigen::scrape::ScrapeClient;
use kleinanzeigen::sources::{amazon, ebay, shopify, SourceListing};
use kleinanzeigen::state::AppState;
use tower::ServiceExt;

async fn state(dir: &tempfile::TempDir) -> AppState {
    let url = format!("sqlite://{}/sources.db?mode=rwc", dir.path().display());
    let database = db::connect(&url).await.expect("database");
    let config = Config::from_env().expect("config");
    let scraper = Arc::new(ScrapeClient::new(&config).expect("scraper"));
    let analyst: Arc<dyn PriceAnalyst> = Arc::new(Analyst::from_config(config.ai()));
    AppState::new(database, config, scraper, analyst)
}

fn shopify_row() -> SourceListing {
    let json: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/sources/shopify_products.json")).expect("json");
    shopify::parse_products(&json, "www.ugmonk.com", "Ugmonk")
        .into_iter()
        .next()
        .expect("shopify row")
}

fn amazon_row() -> SourceListing {
    amazon::parse_search(
        include_str!("fixtures/sources/amazon_search.html"),
        "www.amazon.de",
    )
    .into_iter()
    .next()
    .expect("amazon row")
}

fn ebay_row() -> SourceListing {
    ebay::parse_search_html(include_str!("fixtures/sources/ebay_search.html"))
        .into_iter()
        .next()
        .expect("ebay row")
}

#[tokio::test]
async fn external_sources_share_products_and_keep_their_badge() {
    let dir = tempfile::tempdir().expect("dir");
    let state = state(&dir).await;
    let database = state.database().clone();
    let analyst = HeuristicAnalyst;

    let shopify = shopify_row();
    let amazon = amazon_row();
    let ebay = ebay_row();
    let mut amazon_detail = amazon.detail();
    // Same canonical product name as the Shopify item so both offers meet under one product.
    amazon_detail.title = shopify.title.clone();
    let mut ebay_detail = ebay.detail();
    ebay_detail.title = shopify.title.clone();

    let (created, _) = store_listing_detail(&database, &analyst, &shopify.detail(), "shopify")
        .await
        .expect("shopify ingest");
    assert!(created.inserted);
    let (_, _) = store_listing_detail(&database, &analyst, &amazon_detail, "amazon")
        .await
        .expect("amazon ingest");
    let (_, _) = store_listing_detail(&database, &analyst, &ebay_detail, "ebay")
        .await
        .expect("ebay ingest");

    let repo = Repo::new(&database);
    let filter = |source: &str| ListingFilter {
        source: Some(source.to_owned()),
        page: 1,
        per_page: 25,
        ..ListingFilter::default()
    };
    for (source, expected_price) in [
        ("shopify", shopify.price_cents),
        ("amazon", amazon.price_cents),
        ("ebay", ebay.price_cents),
    ] {
        let (rows, total) = repo.listing_browser(&filter(source)).await.expect("browse");
        assert_eq!(total, 1, "{source}");
        assert_eq!(rows[0].source, source);
        assert_eq!(rows[0].price_cents, expected_price);
    }

    let (all, total) = repo.listing_browser(&filter("")).await.expect("all");
    assert_eq!(total, 3);
    assert_eq!(all.len(), 3);

    assert!(all.iter().all(|row| row.product_name.is_some()));
    let products = repo.products(10).await.expect("products");
    assert_eq!(products.len(), 1, "all three offers share one product");
    let offers = repo.offers(&products[0].id).await.expect("offers");
    let mut sources: Vec<String> = offers.iter().map(|offer| offer.source.clone()).collect();
    sources.sort();
    assert_eq!(sources, vec!["amazon", "ebay", "shopify"]);

    let notifications = repo.notifications(10, None, None).await.expect("alerts");
    assert_eq!(notifications.len(), 3);
    assert!(notifications
        .iter()
        .any(|row| row.title.contains("bei Amazon")));
    assert!(notifications
        .iter()
        .any(|row| row.title.contains("bei eBay")));
    assert!(notifications
        .iter()
        .any(|row| row.title.contains("bei Shopify")));
}

#[tokio::test]
async fn store_api_and_search_sources_work_end_to_end() {
    let dir = tempfile::tempdir().expect("dir");
    let state = state(&dir).await;
    let router_state = state.clone();
    let app = kleinanzeigen::api::router(router_state.clone())
        .merge(kleinanzeigen::web::router(router_state));

    let created = app
        .clone()
        .oneshot(
            Request::post("/api/shopify-stores")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"domain":"https://Shop.Example.com/collections/all","name":"Example","interval_seconds":1800}"#,
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(created.status(), StatusCode::OK);
    let body = axum::body::to_bytes(created.into_body(), usize::MAX)
        .await
        .expect("body");
    let body: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(body["domain"], "shop.example.com");
    let store_id = body["id"].as_str().expect("id").to_owned();

    let stores = app
        .clone()
        .oneshot(
            Request::get("/api/shopify-stores")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let body = axum::body::to_bytes(stores.into_body(), usize::MAX)
        .await
        .expect("body");
    let stores: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(stores.as_array().expect("array").len(), 1);
    assert_eq!(stores[0]["name"], "Example");
    assert_eq!(stores[0]["interval_seconds"], 1800);

    let sources = app
        .clone()
        .oneshot(
            Request::get("/api/sources")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let body = axum::body::to_bytes(sources.into_body(), usize::MAX)
        .await
        .expect("body");
    let sources: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(sources["shopify"]["stores"], 1);
    assert_eq!(sources["ebay"]["marketplace"], "EBAY_DE");
    assert!(sources["sources"].as_array().expect("array").len() >= 4);

    let created_search = app
        .clone()
        .oneshot(
            Request::post("/api/searches")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"name":"Amazon Kopfhörer","query":"sony wh-1000xm4","interval_seconds":900,"source":"amazon"}"#,
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(created_search.status(), StatusCode::OK);
    let repo = Repo::new(state.database());
    let searches = repo.searches().await.expect("searches");
    assert_eq!(searches[0].source, "amazon");

    let bad_source = app
        .clone()
        .oneshot(
            Request::post("/api/searches")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"name":"Bad","query":"x","source":"myspace"}"#,
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(bad_source.status(), StatusCode::BAD_REQUEST);

    let bad_crawl = app
        .clone()
        .oneshot(
            Request::post("/api/crawl")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"keywords":"x","source":"shopify"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(bad_crawl.status(), StatusCode::BAD_REQUEST);

    let form_store = app
        .clone()
        .oneshot(
            Request::post("/stores")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(
                    "domain=shop.ugmonk.com&name=Ugmonk&interval_seconds=3600",
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(form_store.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        repo.shopify_stores().await.expect("stores").len(),
        2,
        "form adds a second store"
    );

    let settings = app
        .clone()
        .oneshot(
            Request::get("/settings")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let html = String::from_utf8_lossy(
        &axum::body::to_bytes(settings.into_body(), usize::MAX)
            .await
            .expect("body"),
    )
    .into_owned();
    assert!(html.contains("Weitere Quellen"));
    assert!(html.contains("shop.ugmonk.com"));
    assert!(html.contains("Jetzt syncen"));

    let removed = app
        .clone()
        .oneshot(
            Request::post(format!("/stores/{store_id}/remove"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(removed.status(), StatusCode::SEE_OTHER);
    assert_eq!(repo.shopify_stores().await.expect("stores").len(), 1);

    let delete_missing = app
        .oneshot(
            Request::delete("/api/shopify-stores/missing")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(delete_missing.status(), StatusCode::NOT_FOUND);
}
