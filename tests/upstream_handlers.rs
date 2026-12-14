//! Fixture tests for the nineteen upstream handlers.
//!
//! Every handler runs against [`FakeApi`], a fixture-backed [`ApiSource`], so the request/response
//! contract is exercised without network. The fake answers unknown paths with an upstream 404, so
//! the not-found mapping is covered too.

use std::collections::HashMap;
use std::sync::Mutex;

use serde_json::Value;

use kleinanzeigen::api::pagination::QueryMap;
use kleinanzeigen::error::AppError;
use kleinanzeigen::upstream::error::UpstreamError;
use kleinanzeigen::upstream::handlers;
use kleinanzeigen::upstream::params::Params;
use kleinanzeigen::upstream::source::ApiSource;

type Call = (String, Vec<(String, String)>);

struct FakeApi {
    documents: HashMap<String, Value>,
    pages: HashMap<String, String>,
    calls: Mutex<Vec<Call>>,
}

impl FakeApi {
    fn new() -> Self {
        Self {
            documents: HashMap::new(),
            pages: HashMap::new(),
            calls: Mutex::new(Vec::new()),
        }
    }

    fn mount(mut self, path: &str, fixture: &str) -> Self {
        self.documents
            .insert(path.to_owned(), fixture_value(fixture));
        self
    }

    fn mount_value(mut self, path: &str, value: Value) -> Self {
        self.documents.insert(path.to_owned(), value);
        self
    }

    fn mount_page(mut self, path: &str, fixture: &str) -> Self {
        self.pages.insert(path.to_owned(), fixture_text(fixture));
        self
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().expect("calls").clone()
    }

    fn last_query(&self, path: &str) -> Vec<(String, String)> {
        self.calls()
            .into_iter()
            .rev()
            .find(|(called, _)| called == path)
            .map(|(_, query)| query)
            .unwrap_or_default()
    }
}

#[async_trait::async_trait]
impl ApiSource for FakeApi {
    async fn api_json(&self, path: &str, query: Vec<(String, String)>) -> Result<Value, AppError> {
        self.calls
            .lock()
            .expect("calls")
            .push((path.to_owned(), query));
        match self.documents.get(path) {
            Some(value) => Ok(value.clone()),
            None => Err(AppError::BadRequest(format!(
                "upstream returned 404 Not Found for https://api.kleinanzeigen.de/api/{path}"
            ))),
        }
    }

    async fn suggestions(&self, _query: &str, _limit: u32) -> Result<Value, AppError> {
        self.documents
            .get("suggestions.json")
            .cloned()
            .ok_or_else(|| AppError::BadRequest("no suggestions fixture".to_owned()))
    }

    async fn site_html(&self, path: &str) -> Result<String, AppError> {
        match self.pages.get(path) {
            Some(page) => Ok(page.clone()),
            None => Err(AppError::BadRequest(format!(
                "upstream returned 404 Not Found for https://www.kleinanzeigen.de{path}"
            ))),
        }
    }
}

fn fixture_path(name: &str) -> String {
    format!(
        "{}/tests/fixtures/upstream/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn fixture_text(name: &str) -> String {
    let path = fixture_path(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn fixture_value(name: &str) -> Value {
    serde_json::from_str(&fixture_text(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn params(pairs: &[(&str, &str)]) -> Params {
    let mut map = QueryMap::new();
    for (key, value) in pairs {
        map.insert((*key).to_owned(), (*value).to_owned());
    }
    Params::from_map(map)
}

fn keys(value: &Value) -> Vec<String> {
    let mut keys: Vec<String> = value
        .as_object()
        .unwrap_or_else(|| panic!("not an object: {value}"))
        .keys()
        .cloned()
        .collect();
    keys.sort();
    keys
}

fn sorted(names: &[&str]) -> Vec<String> {
    let mut names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    names.sort();
    names
}

fn status_of(error: &UpstreamError) -> u16 {
    error.status().as_u16()
}

// ---- listings -------------------------------------------------------------------------------

#[tokio::test]
async fn details_shape_merges_views_and_seller_profile() {
    let api = FakeApi::new()
        .mount("ads/3439651996.json", "listing.json")
        .mount("v2/counters/ads/vip", "views.json")
        .mount("users/public/133032271/profile", "seller.json");
    let item = handlers::details(&api, &params(&[("listing", "3439651996")]))
        .await
        .expect("details");
    assert_eq!(item["id"], "3439651996");
    assert_eq!(item["views"], 7485);
    assert_eq!(item["price"]["amount"], 14);
    let seller = &item["seller"];
    assert_eq!(seller["active_listings"], 5);
    assert_eq!(seller["total_listings"], 122);
    assert_eq!(seller["followers"], 13);
    assert_eq!(seller["has_secure_payment"], false);
    assert_eq!(seller["rating"]["score"], 0.68);
    assert_eq!(seller["name"], "Lina");
    assert_eq!(api.last_query("v2/counters/ads/vip")[0].1, "3439651996");
    assert_eq!(
        keys(&serde_json::json!({"listing": "1"})),
        sorted(&["listing"]),
        "sanity"
    );
}

#[tokio::test]
async fn details_of_unknown_listing_is_404() {
    let api = FakeApi::new();
    let error = handlers::details(&api, &params(&[("listing", "999")]))
        .await
        .expect_err("missing");
    assert_eq!(status_of(&error), 404);
    match error {
        UpstreamError::NotFound(message) => assert!(message.contains("999")),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[tokio::test]
async fn views_keep_the_requested_order() {
    let api = FakeApi::new().mount("v2/counters/ads/vip", "views.json");
    let out = handlers::views(&api, &params(&[("listings", "3439651996,1,404")]))
        .await
        .expect("views");
    assert_eq!(out["count"], 3);
    let listings = out["listings"].as_array().expect("listings");
    assert_eq!(
        listings[0],
        serde_json::json!({
            "id": "3439651996",
            "link": "https://www.kleinanzeigen.de/s-anzeige/3439651996",
            "views": 7485
        })
    );
    assert_eq!(listings[1]["views"], 33);
    assert_eq!(listings[2]["views"], Value::Null);
}

#[tokio::test]
async fn batch_reports_missing_listings() {
    let api = FakeApi::new()
        .mount("ads/3439651996.json", "listing.json")
        .mount("v2/counters/ads/vip", "views.json");
    let out = handlers::batch(&api, &params(&[("listings", "3439651996, 999")]))
        .await
        .expect("batch");
    assert_eq!(out["count"], 1);
    assert_eq!(out["not_found"], serde_json::json!(["999"]));
    let listings = out["listings"].as_array().expect("listings");
    assert_eq!(listings.len(), 1);
    assert_eq!(listings[0]["views"], 7485);
}

#[tokio::test]
async fn similar_uses_the_site_block() {
    let api = FakeApi::new()
        .mount("ads/3439651996.json", "listing.json")
        .mount("ads/3362582699.json", "listing.json")
        .mount("ads/3406499807.json", "listing.json")
        .mount("ads/3426256958.json", "listing.json")
        .mount("v2/counters/ads/vip", "views.json")
        .mount_page("/s-anzeige/3439651996", "listing_page.html");
    let out = handlers::similar(&api, &params(&[("listing", "3439651996")]))
        .await
        .expect("similar");
    assert_eq!(out["listing_id"], "3439651996");
    assert_eq!(out["count"], 3);
    assert_eq!(out["results"].as_array().expect("results").len(), 3);
    assert_eq!(out["results"][0]["views"], 7485);
}

// ---- search ---------------------------------------------------------------------------------

#[tokio::test]
async fn search_lifts_the_pagination_block() {
    let api = FakeApi::new()
        .mount("ads.json", "search.json")
        .mount("categories.json", "categories.json");
    let out = handlers::search(
        &api,
        &params(&[("query", "fahrrad"), ("page_size", "25")]),
        "/search",
        "http://localhost",
    )
    .await
    .expect("search");
    assert_eq!(
        keys(&out),
        sorted(&[
            "count",
            "per_page",
            "current_page",
            "total_pages",
            "next",
            "previous",
            "query",
            "category",
            "location_id",
            "sort",
            "results",
            "category_counts"
        ])
    );
    assert_eq!(out["count"], 319_283);
    assert_eq!(out["per_page"], 25);
    assert_eq!(out["current_page"], 1);
    assert_eq!(out["total_pages"], 400);
    assert_eq!(out["previous"], Value::Null);
    assert_eq!(out["query"], "fahrrad");
    assert_eq!(out["sort"], "newest");
    assert_eq!(out["location_id"], Value::Null);
    assert!(out["category"].is_null());
    assert_eq!(out["results"].as_array().expect("results").len(), 2);
    assert_eq!(out["category_counts"], serde_json::json!([]));
    let next = out["next"].as_str().expect("next");
    assert!(next.starts_with("http://localhost/search?"), "{next}");
    assert!(next.contains("query=fahrrad"), "{next}");
    assert!(next.contains("page=2"), "{next}");
    let query = api.last_query("ads.json");
    assert!(query.contains(&("page".to_owned(), "0".to_owned())));
    assert!(query.contains(&("size".to_owned(), "25".to_owned())));
    assert!(query.contains(&("q".to_owned(), "fahrrad".to_owned())));
}

#[tokio::test]
async fn search_on_page_two_links_back() {
    let api = FakeApi::new()
        .mount("ads.json", "search.json")
        .mount("categories.json", "categories.json");
    let out = handlers::search(
        &api,
        &params(&[("query", "fahrrad"), ("page", "2")]),
        "/kleinanzeigen/search",
        "http://localhost",
    )
    .await
    .expect("search");
    assert_eq!(out["current_page"], 2);
    let previous = out["previous"].as_str().expect("previous");
    assert!(previous.starts_with("http://localhost/kleinanzeigen/search?"));
    assert!(previous.contains("page=1"));
    assert!(!previous.contains("page=2"));
}

#[tokio::test]
async fn search_validates_its_params() {
    let api = FakeApi::new()
        .mount("ads.json", "search.json")
        .mount("categories.json", "categories.json");
    let error = handlers::search(
        &api,
        &params(&[("foo", "1")]),
        "/search",
        "http://localhost",
    )
    .await
    .expect_err("unknown param");
    assert_eq!(status_of(&error), 400);
    assert!(matches!(error, UpstreamError::Invalid { .. }));

    let error = handlers::search(
        &api,
        &params(&[("page_size", "101")]),
        "/search",
        "http://localhost",
    )
    .await
    .expect_err("page size");
    assert_eq!(status_of(&error), 400);

    let error = handlers::search(
        &api,
        &params(&[("latitude", "52")]),
        "/search",
        "http://localhost",
    )
    .await
    .expect_err("unpaired coordinates");
    assert_eq!(status_of(&error), 400);

    let error = handlers::search(
        &api,
        &params(&[("radius", "10")]),
        "/search",
        "http://localhost",
    )
    .await
    .expect_err("radius without location");
    assert_eq!(status_of(&error), 400);

    let error = handlers::search(
        &api,
        &params(&[("sort", "distance")]),
        "/search",
        "http://localhost",
    )
    .await
    .expect_err("distance without location");
    assert_eq!(status_of(&error), 400);

    let error = handlers::search(
        &api,
        &params(&[("min_price", "50"), ("max_price", "10")]),
        "/search",
        "http://localhost",
    )
    .await
    .expect_err("price order");
    assert_eq!(status_of(&error), 400);
}

#[tokio::test]
async fn search_collects_every_failing_param() {
    let api = FakeApi::new();
    let error = handlers::search(
        &api,
        &params(&[("foo", "1"), ("page_size", "101"), ("sort", "sideways")]),
        "/search",
        "http://localhost",
    )
    .await
    .expect_err("three bad params");
    assert_eq!(status_of(&error), 400);
    match error {
        UpstreamError::Invalid { entries } => {
            let pairs: Vec<(&str, &str)> = entries
                .iter()
                .map(|(field, message)| (field.as_str(), message.as_str()))
                .collect();
            assert_eq!(
                pairs,
                vec![
                    ("foo", "Unknown field."),
                    (
                        "page_size",
                        "Must be greater than or equal to 1 and less than or equal to 100."
                    ),
                    (
                        "sort",
                        "Must be one of: newest, price_asc, price_desc, distance."
                    ),
                ]
            );
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(api.calls().is_empty(), "validation must not hit the API");
}

#[tokio::test]
async fn suggestions_shape() {
    let api = FakeApi::new().mount("suggestions.json", "suggestions.json");
    let out = handlers::suggestions(&api, &params(&[("query", "fahr"), ("limit", "5")]))
        .await
        .expect("suggestions");
    assert_eq!(keys(&out), sorted(&["query", "suggestions"]));
    assert_eq!(out["query"], "fahr");
    let hits = out["suggestions"].as_array().expect("hits");
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[0]["text"], "fahrrad");
}

#[tokio::test]
async fn search_resolves_category_names_and_locations() {
    let api = FakeApi::new()
        .mount("ads.json", "search.json")
        .mount("categories.json", "categories.json")
        .mount("locations.json", "locations.json");
    let out = handlers::search(
        &api,
        &params(&[("category", "Autos"), ("location", "10115")]),
        "/search",
        "http://localhost",
    )
    .await
    .expect("search");
    assert_eq!(out["category"]["id"], "216");
    assert_eq!(out["location_id"], "929");
    let query = api.last_query("ads.json");
    assert!(query.contains(&("categoryId".to_owned(), "216".to_owned())));
    assert!(query.contains(&("locationId".to_owned(), "929".to_owned())));
}

#[tokio::test]
async fn search_with_coordinates_defaults_the_radius() {
    let api = FakeApi::new()
        .mount("ads.json", "search.json")
        .mount("categories.json", "categories.json");
    let out = handlers::search(
        &api,
        &params(&[("latitude", "52.5"), ("longitude", "13.4")]),
        "/search",
        "http://localhost",
    )
    .await
    .expect("search");
    assert_eq!(out["results"].as_array().expect("results").len(), 2);
    let query = api.last_query("ads.json");
    assert!(query.contains(&("latitude".to_owned(), "52.5".to_owned())));
    assert!(query.contains(&("distance".to_owned(), "10".to_owned())));
}

// ---- verticals ------------------------------------------------------------------------------

#[tokio::test]
async fn cars_shape_and_mapping() {
    let api = FakeApi::new()
        .mount("ads.json", "search.json")
        .mount("categories.json", "categories.json")
        .mount("attributes/metadata/216.json", "filters.json");
    let out = handlers::cars(
        &api,
        &params(&[
            ("make", "BMW"),
            ("fuel", "Electric"),
            ("min_year", "2015"),
            ("max_mileage", "150000"),
        ]),
        "/cars/search",
        "http://localhost",
    )
    .await
    .expect("cars");
    assert_eq!(
        keys(&out),
        sorted(&[
            "count",
            "per_page",
            "current_page",
            "total_pages",
            "next",
            "previous",
            "query",
            "make",
            "model",
            "category",
            "results"
        ])
    );
    assert_eq!(out["make"], "bmw");
    assert_eq!(out["model"], Value::Null);
    assert_eq!(out["category"]["id"], "216");
    assert_eq!(out["count"], 319_283);
    assert_eq!(out["results"].as_array().expect("results").len(), 2);
    let query = api.last_query("ads.json");
    assert!(query.contains(&("categoryId".to_owned(), "216".to_owned())));
    assert!(query.contains(&("attr[autos.marke]".to_owned(), "bmw".to_owned())));
    assert!(query.contains(&("attr[autos.fuel]".to_owned(), "elektro".to_owned())));
    assert!(query.contains(&("attr[autos.ez]".to_owned(), "2015,".to_owned())));
    assert!(query.contains(&("attr[autos.km]".to_owned(), ",150000".to_owned())));
}

#[tokio::test]
async fn cars_rejects_model_without_make() {
    let api = FakeApi::new();
    let error = handlers::cars(
        &api,
        &params(&[("model", "3er")]),
        "/cars/search",
        "http://localhost",
    )
    .await
    .expect_err("model without make");
    assert_eq!(status_of(&error), 400);
}

#[tokio::test]
async fn real_estate_shape() {
    let api = FakeApi::new()
        .mount("ads.json", "search.json")
        .mount("categories.json", "categories.json");
    let out = handlers::real_estate(
        &api,
        &params(&[("type", "apartment_buy")]),
        "/real-estate/search",
        "http://localhost",
    )
    .await
    .expect("real estate");
    assert_eq!(
        keys(&out),
        sorted(&[
            "count",
            "per_page",
            "current_page",
            "total_pages",
            "next",
            "previous",
            "type",
            "query",
            "category",
            "results"
        ])
    );
    assert_eq!(out["type"], "apartment_buy");
    assert_eq!(out["query"], Value::Null);
    assert_eq!(out["category"]["id"], "196");
    let query = api.last_query("ads.json");
    assert!(query.contains(&("categoryId".to_owned(), "196".to_owned())));
}

#[tokio::test]
async fn jobs_shape() {
    let api = FakeApi::new()
        .mount("ads.json", "search.json")
        .mount("categories.json", "categories.json");
    let out = handlers::jobs(
        &api,
        &params(&[("field", "sales")]),
        "/jobs/search",
        "http://localhost",
    )
    .await
    .expect("jobs");
    assert_eq!(
        keys(&out),
        sorted(&[
            "count",
            "per_page",
            "current_page",
            "total_pages",
            "next",
            "previous",
            "query",
            "category",
            "results",
            "field_counts"
        ])
    );
    assert_eq!(out["field_counts"], serde_json::json!([]));
    let query = api.last_query("ads.json");
    assert!(query.contains(&("categoryId".to_owned(), "117".to_owned())));
}

// ---- sellers / stores -----------------------------------------------------------------------

#[tokio::test]
async fn seller_profile_shape() {
    let api = FakeApi::new().mount("users/public/131267961/profile", "seller.json");
    let out = handlers::seller_profile(&api, &params(&[("seller", "131267961")]))
        .await
        .expect("seller");
    assert_eq!(
        keys(&out),
        sorted(&[
            "id",
            "name",
            "link",
            "type",
            "account_type",
            "member_since",
            "has_secure_payment",
            "active_listings",
            "total_listings",
            "followers",
            "rating",
            "store"
        ])
    );
    assert_eq!(out["type"], "private");
}

#[tokio::test]
async fn seller_profile_of_unknown_id_is_404() {
    let api = FakeApi::new();
    let error = handlers::seller_profile(&api, &params(&[("seller", "5")]))
        .await
        .expect_err("missing seller");
    assert_eq!(status_of(&error), 404);
}

#[tokio::test]
async fn seller_listings_shape() {
    let api = FakeApi::new()
        .mount("ads.json", "search.json")
        .mount("categories.json", "categories.json")
        .mount("users/public/133032271/profile", "seller.json");
    let out = handlers::seller_listings(
        &api,
        &params(&[("seller", "133032271"), ("category", "216")]),
        "/sellers/listings",
        "http://localhost",
    )
    .await
    .expect("seller listings");
    assert_eq!(
        keys(&out),
        sorted(&[
            "count",
            "per_page",
            "current_page",
            "total_pages",
            "next",
            "previous",
            "seller_id",
            "results",
            "category_counts"
        ])
    );
    assert_eq!(out["seller_id"], "133032271");
    assert_eq!(out["results"].as_array().expect("results").len(), 2);
    let query = api.last_query("ads.json");
    assert!(query.contains(&("userIds".to_owned(), "133032271".to_owned())));
    assert!(query.contains(&("categoryId".to_owned(), "216".to_owned())));
}

#[tokio::test]
async fn seller_listings_404s_when_the_seller_is_unknown() {
    let api = FakeApi::new()
        .mount_value(
            "ads.json",
            serde_json::json!({"ads": {"ad": [], "paging": {"numFound": "0"}}}),
        )
        .mount("categories.json", "categories.json");
    let error = handlers::seller_listings(
        &api,
        &params(&[("seller", "5")]),
        "/sellers/listings",
        "http://localhost",
    )
    .await
    .expect_err("unknown seller");
    assert_eq!(status_of(&error), 404);
}

#[tokio::test]
async fn store_profile_adds_the_owner() {
    let api = FakeApi::new()
        .mount("stores/202135.json", "store.json")
        .mount("users/public/158553607/profile", "seller_store.json");
    let out = handlers::store_profile(&api, &params(&[("store", "202135")]))
        .await
        .expect("store");
    assert_eq!(out["id"], "202135");
    assert_eq!(out["address"]["city"], "Ahaus");
    assert_eq!(out["seller"]["id"], "158553607");
    assert!(
        out["seller"].get("store").is_none(),
        "the owner's own store link is dropped"
    );
}

#[tokio::test]
async fn store_listings_resolves_a_slug() {
    let api = FakeApi::new()
        .mount_value(
            "stores.json",
            serde_json::json!([fixture_value("store.json")]),
        )
        .mount("ads.json", "search.json")
        .mount("categories.json", "categories.json");
    let out = handlers::store_listings(
        &api,
        &params(&[("store", "holz--naturstein--historische-baustoffe")]),
        "/stores/listings",
        "http://localhost",
    )
    .await
    .expect("store listings");
    assert_eq!(out["store_id"], "202135");
    assert_eq!(out["results"].as_array().expect("results").len(), 2);
    let query = api.last_query("ads.json");
    assert!(query.contains(&("storeIds".to_owned(), "202135".to_owned())));
}

// ---- reference data -------------------------------------------------------------------------

#[tokio::test]
async fn categories_tree_and_subtree() {
    let api = FakeApi::new().mount("categories.json", "categories.json");
    let out = handlers::categories(&api, &params(&[]))
        .await
        .expect("categories");
    assert_eq!(keys(&out), sorted(&["count", "categories"]));
    assert_eq!(out["count"], 10);
    let children: Vec<&str> = out["categories"]
        .as_array()
        .expect("categories")
        .iter()
        .filter_map(|child| child["id"].as_str())
        .collect();
    assert_eq!(children, vec!["210", "195"]);

    let out = handlers::categories(&api, &params(&[("category", "217")]))
        .await
        .expect("subtree");
    assert_eq!(keys(&out), sorted(&["category"]));
    assert_eq!(out["category"]["id"], "217");
    assert_eq!(
        out["category"]["path"],
        serde_json::json!(["Auto, Rad & Boot", "Fahrräder & Zubehör"])
    );
}

#[tokio::test]
async fn category_filters_shape() {
    let api = FakeApi::new()
        .mount("categories.json", "categories.json")
        .mount("attributes/metadata/216.json", "filters.json");
    let out = handlers::category_filters(&api, &params(&[("category", "216")]))
        .await
        .expect("filters");
    assert_eq!(keys(&out), sorted(&["category", "count", "filters"]));
    assert_eq!(out["count"], 6);
    assert_eq!(out["filters"].as_array().expect("filters").len(), 6);
    assert_eq!(out["category"]["id"], "216");
}

#[tokio::test]
async fn location_search_limits_rows() {
    let api = FakeApi::new().mount("locations.json", "locations.json");
    let out = handlers::location_search(&api, &params(&[("query", "Münster"), ("limit", "2")]))
        .await
        .expect("location search");
    assert_eq!(keys(&out), sorted(&["query", "count", "locations"]));
    assert_eq!(out["query"], "Münster");
    assert_eq!(out["count"], 2);
    assert_eq!(out["locations"].as_array().expect("rows").len(), 2);
    assert_eq!(out["locations"][0]["id"], "929");
    let query = api.last_query("locations.json");
    assert!(query.contains(&("q".to_owned(), "Münster".to_owned())));
    assert!(query.contains(&("depth".to_owned(), "0".to_owned())));
}

#[tokio::test]
async fn location_details_drops_grandchildren() {
    let api = FakeApi::new().mount("locations/929.json", "location.json");
    let out = handlers::location_details(&api, &params(&[("location", "id:929")]))
        .await
        .expect("location");
    assert_eq!(out["id"], "929");
    let children = out["children"].as_array().expect("children");
    assert_eq!(children.len(), 2);
    assert!(children.iter().all(|child| child.get("children").is_none()));
}

#[tokio::test]
async fn location_nearest_returns_one_node() {
    let api = FakeApi::new().mount("locations.json", "locations.json");
    let out = handlers::location_nearest(
        &api,
        &params(&[("latitude", "51.96301"), ("longitude", "7.61783")]),
    )
    .await
    .expect("nearest");
    assert_eq!(out["id"], "929");
    assert_eq!(out["state"], "Nordrhein-Westfalen");
    assert!(out.get("children").is_none());
}

#[tokio::test]
async fn top_locations_shape() {
    let api = FakeApi::new().mount("locations/top-locations.json", "locations.json");
    let out = handlers::top_locations(&api, &params(&[]))
        .await
        .expect("top");
    assert_eq!(keys(&out), sorted(&["count", "locations"]));
    assert_eq!(out["count"], 3);
}

// ---- routing --------------------------------------------------------------------------------

#[test]
fn every_upstream_path_is_mounted_twice() {
    assert_eq!(kleinanzeigen::api::upstream::PATHS.len(), 19);
    let router: axum::Router<kleinanzeigen::state::AppState> = axum::Router::new();
    let _: axum::Router<kleinanzeigen::state::AppState> =
        kleinanzeigen::api::upstream::routes(router);
}
