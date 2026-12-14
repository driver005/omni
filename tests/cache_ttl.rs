//! The upstream source memoises answers; empty searches must still reach the API.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use axum::routing::get;
use axum::Router;
use kleinanzeigen::config::Config;
use kleinanzeigen::scrape::ScrapeClient;
use kleinanzeigen::upstream::normalize::{as_list, field, unwrap};
use kleinanzeigen::upstream::source::{ApiSource, ClientSource};
use tokio::net::TcpListener;

const SEARCH: &str = include_str!("fixtures/upstream/search.json");

/// Ads of a search answer, after unwrapping the JAXB envelope.
fn rows(value: &serde_json::Value) -> Vec<serde_json::Value> {
    let data = unwrap(value);
    as_list(field(field(&data, "ads"), "ad"))
}

#[derive(Clone, Default)]
struct Hits {
    categories: Arc<AtomicUsize>,
    search: Arc<AtomicUsize>,
}

#[tokio::test]
async fn reference_data_is_cached_and_empty_searches_are_not() {
    let hits = Hits::default();
    let category_hits = hits.categories.clone();
    let search_hits = hits.search.clone();
    let app = Router::new()
        .route(
            "/api/categories.json",
            get(move || {
                let hits = category_hits.clone();
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    r#"{"value":{"category":[]}}"#
                }
            }),
        )
        .route(
            "/api/ads.json",
            get(move || {
                let hits = search_hits.clone();
                async move {
                    // First answer is empty, every later answer carries the fixture page.
                    if hits.fetch_add(1, Ordering::SeqCst) == 0 {
                        r#"{"value":{"ads":{"ad":[]}}}"#
                    } else {
                        SEARCH
                    }
                }
            }),
        );
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("upstream");
    });

    let config = Config::from_env().expect("config");
    let client = ScrapeClient::with_base(&config, &base).expect("client");
    let source = ClientSource::new(Arc::new(client));

    let first = source
        .api_json("categories.json", Vec::new())
        .await
        .expect("first");
    let second = source
        .api_json("categories.json", Vec::new())
        .await
        .expect("second");
    assert_eq!(first, second);
    assert_eq!(
        hits.categories.load(Ordering::SeqCst),
        1,
        "the second categories call must come from the cache"
    );

    let empty = source
        .api_json("ads.json", vec![("q".to_owned(), "x".to_owned())])
        .await
        .expect("empty search");
    assert!(rows(&empty).is_empty());
    assert_eq!(
        hits.search.load(Ordering::SeqCst),
        1,
        "the empty page came from the API"
    );

    let page = source
        .api_json("ads.json", vec![("q".to_owned(), "x".to_owned())])
        .await
        .expect("page");
    assert!(
        !rows(&page).is_empty(),
        "the retry must not replay the empty page"
    );
    assert_eq!(
        hits.search.load(Ordering::SeqCst),
        2,
        "the empty page was not cached, so the retry hit the API"
    );

    let cached = source
        .api_json("ads.json", vec![("q".to_owned(), "x".to_owned())])
        .await
        .expect("cached page");
    assert_eq!(cached, page);
    assert_eq!(
        hits.search.load(Ordering::SeqCst),
        2,
        "the non-empty page is served from the cache"
    );
}
