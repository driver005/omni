//! Router integration tests over a temporary SQLite database.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use kleinanzeigen::ai::{Analyst, HeuristicAnalyst, PriceAnalyst};
use kleinanzeigen::config::Config;
use kleinanzeigen::db;
use kleinanzeigen::db::repo::Repo;
use kleinanzeigen::scrape::model::{ListingDetail, Seller};
use kleinanzeigen::scrape::ScrapeClient;
use kleinanzeigen::state::AppState;
use tower::ServiceExt;

async fn state(dir: &tempfile::TempDir) -> AppState {
    let url = format!("sqlite://{}/routes.db?mode=rwc", dir.path().display());
    let database = db::connect(&url).await.expect("database");
    let config = Config::from_env().expect("config");
    let scraper = Arc::new(ScrapeClient::new(&config).expect("scraper"));
    let analyst: Arc<dyn PriceAnalyst> = Arc::new(Analyst::from_config(config.ai()));
    AppState::new(database, config, scraper, analyst)
}

fn detail() -> ListingDetail {
    ListingDetail {
        id: "42".to_owned(),
        title: "Sony KD-55XF9005 55 Zoll".to_owned(),
        url: "https://www.kleinanzeigen.de/s-anzeige/x/42-175-3433".to_owned(),
        description: Some("Sehr guter Zustand".to_owned()),
        price_cents: Some(34_900),
        price_text: None,
        negotiable: false,
        category_id: Some("175".to_owned()),
        category_name: Some("TV".to_owned()),
        images: Vec::new(),
        attributes: Vec::new(),
        seller: Seller::default(),
        location: Some("13595 Spandau".to_owned()),
        postal_code: Some("13595".to_owned()),
        posted_at: None,
        views: None,
    }
}

#[tokio::test]
async fn dashboard_and_product_page_render_stored_data() {
    let dir = tempfile::tempdir().expect("dir");
    let state = state(&dir).await;
    let repo = Repo::new(state.database());
    repo.upsert_listing(&detail()).await.expect("listing");
    let product = repo
        .ensure_product("Sony KD-55XF9005", "tv", Some("Sony"))
        .await
        .expect("product");
    repo.link(&product, "42", 0.9, "test").await.expect("link");
    repo.record_price(&product, "42", 34_900)
        .await
        .expect("price");
    let analysis = HeuristicAnalyst.analyse(
        &HeuristicAnalyst
            .extract(&detail().title, "Sehr guter Zustand")
            .await
            .expect("extract"),
        "Sehr guter Zustand",
        34_900,
        &[34_900, 40_000],
    );
    repo.record_analysis("42", &analysis, "test")
        .await
        .expect("analysis");

    let app = kleinanzeigen::api::router(state.clone()).merge(kleinanzeigen::web::router(state));

    let response = app
        .clone()
        .oneshot(Request::get("/").body(Body::empty()).expect("request"))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);

    let response = app
        .clone()
        .oneshot(
            Request::get(format!("/products/{product}"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);

    let response = app
        .oneshot(
            Request::get("/api/products")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn inbound_email_without_links_is_rejected() {
    let dir = tempfile::tempdir().expect("dir");
    let state = state(&dir).await;
    let app = kleinanzeigen::api::router(state);
    let response = app
        .oneshot(
            Request::post("/api/inbound/email")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"subject":"x","text":"kein link"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn unknown_product_returns_404() {
    let dir = tempfile::tempdir().expect("dir");
    let state = state(&dir).await;
    let app = kleinanzeigen::web::router(state);
    let response = app
        .oneshot(
            Request::get("/products/missing")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn suite_pages_render_and_forms_work() {
    let dir = tempfile::tempdir().expect("dir");
    let state = state(&dir).await;
    let router_state = state.clone();
    let repo = Repo::new(router_state.database());
    repo.upsert_listing(&detail()).await.expect("listing");
    repo.record_notification(
        "price_drop",
        None,
        None,
        "Preis gefallen",
        "50.00 € → 40.00 €",
    )
    .await
    .expect("notification");
    let app = kleinanzeigen::api::router(router_state.clone())
        .merge(kleinanzeigen::web::router(router_state.clone()));

    for (path, marker) in [
        ("/products", "Preisvergleich"),
        ("/listings", "Alle Angebote"),
        ("/searches", "Suchaufträge"),
        ("/notifications", "Posteingang"),
        ("/settings", "Lokal &amp; transparent"),
        ("/partials/products?q=sony", "Keine Produkte gefunden"),
        ("/partials/listings?q=sony", "Zeige 1"),
        ("/static/app.css", "--c-paper"),
    ] {
        let response = app
            .clone()
            .oneshot(Request::get(path).body(Body::empty()).expect("request"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let html = String::from_utf8_lossy(&bytes);
        assert!(html.contains(marker), "{path} missing {marker}");
    }

    let created = app
        .clone()
        .oneshot(
            Request::post("/searches")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(
                    "name=Fahrrad&query=fahrrad&interval_seconds=900",
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(created.status(), StatusCode::SEE_OTHER);
    let searches = repo.searches().await.expect("searches");
    assert_eq!(searches.len(), 1);
    assert_eq!(searches[0].name, "Fahrrad");

    let listed = app
        .clone()
        .oneshot(
            Request::get("/searches")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let html = String::from_utf8_lossy(
        &axum::body::to_bytes(listed.into_body(), usize::MAX)
            .await
            .expect("body"),
    )
    .into_owned();
    assert!(html.contains("Fahrrad"));
    assert!(html.contains("Jetzt crawlen"));

    let toggled = app
        .clone()
        .oneshot(
            Request::post(format!("/searches/{}/toggle", searches[0].id))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(toggled.status(), StatusCode::OK);
    assert!(!repo.searches().await.expect("searches")[0].enabled);

    let notification = repo
        .notifications(1, None, None)
        .await
        .expect("notifications")
        .remove(0);
    let read = app
        .clone()
        .oneshot(
            Request::post(format!("/notifications/{}/read", notification.id))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(read.status(), StatusCode::OK);
    assert!(repo
        .notifications(1, None, None)
        .await
        .expect("notifications")[0]
        .read_at
        .is_some());
}
