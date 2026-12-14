//! Fixture tests for the upstream normalizers.
//!
//! The fixtures are the reference server's captured payloads (`tests/fixtures/upstream`); each test
//! asserts the exact key set and representative values of one public shape. No network.

use serde_json::Value;

use kleinanzeigen::upstream::normalize;

fn fixture(name: &str) -> Value {
    let path = format!(
        "{}/tests/fixtures/upstream/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn markup(name: &str) -> String {
    let path = format!(
        "{}/tests/fixtures/upstream/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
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

#[test]
fn listing_detail_matches_the_reference() {
    let item = normalize::listing(&fixture("listing.json")).expect("listing");
    assert_eq!(
        keys(&item),
        sorted(&[
            "id",
            "title",
            "link",
            "description",
            "type",
            "status",
            "is_buy_now",
            "accepts_offers",
            "has_secure_payment",
            "is_top_ad",
            "views",
            "image_count",
            "price",
            "category",
            "location",
            "shipping",
            "seller",
            "attributes",
            "images",
            "virtual_tours",
            "documents",
            "promotions",
            "legal_notice",
            "posted_at",
            "updated_at"
        ])
    );
    assert_eq!(item["id"], "3439651996");
    assert!(item["link"]
        .as_str()
        .expect("link")
        .starts_with("https://www.kleinanzeigen.de/s-anzeige/"));
    assert!(item["link"]
        .as_str()
        .expect("link")
        .ends_with("3439651996-217-3377"));
    assert_eq!(item["type"], "offer");
    assert_eq!(item["status"], "active");
    assert_eq!(item["is_buy_now"], false);
    assert_eq!(item["views"], Value::Null);
    assert_eq!(item["image_count"], 4);
    assert_eq!(item["is_top_ad"], true);
    assert_eq!(item["promotions"], serde_json::json!(["top_ad"]));
    assert_eq!(item["virtual_tours"], serde_json::json!([]));
    assert_eq!(item["documents"], serde_json::json!([]));

    let price = &item["price"];
    assert_eq!(
        keys(price),
        sorted(&[
            "amount",
            "currency",
            "type",
            "is_negotiable",
            "is_free",
            "original_amount",
            "is_reduced"
        ])
    );
    assert_eq!(price["amount"], 14);
    assert_eq!(price["currency"], "EUR");
    assert_eq!(price["type"], "fixed");
    assert_eq!(price["is_negotiable"], false);
    assert_eq!(price["is_free"], false);
    assert_eq!(price["original_amount"], Value::Null);
    assert_eq!(price["is_reduced"], false);

    assert_eq!(
        item["category"],
        serde_json::json!({"id": "217", "name": "Fahrräder & Zubehör", "slug": "Fahrraeder", "parent_id": "210"})
    );
    let location = &item["location"];
    assert_eq!(
        keys(location),
        sorted(&[
            "id",
            "name",
            "postal_code",
            "locality",
            "state",
            "street",
            "latitude",
            "longitude"
        ])
    );
    assert_eq!(location["postal_code"], "10961");
    assert_eq!(location["locality"], "Kreuzberg");
    assert_eq!(location["state"], "Berlin");
    assert_eq!(location["street"], Value::Null);
    assert!((location["latitude"].as_f64().expect("latitude") - 52.492_43).abs() < 1e-9);
    assert!((location["longitude"].as_f64().expect("longitude") - 13.396_583).abs() < 1e-9);

    assert_eq!(
        item["shipping"],
        serde_json::json!({"is_available": false, "carriers": []})
    );

    let seller = &item["seller"];
    assert_eq!(
        keys(seller),
        sorted(&[
            "id",
            "name",
            "link",
            "type",
            "account_type",
            "member_since",
            "phone",
            "logo",
            "rating",
            "store"
        ])
    );
    assert_eq!(seller["id"], "133032271");
    assert_eq!(seller["name"], "Lina");
    assert_eq!(
        seller["link"],
        "https://www.kleinanzeigen.de/s-bestandsliste.html?userId=133032271"
    );
    assert_eq!(seller["type"], "commercial");
    assert_eq!(seller["account_type"], "commercial");
    assert_eq!(seller["member_since"], "2023-08-19");
    assert_eq!(seller["phone"], Value::Null);
    assert_eq!(seller["store"], Value::Null);
    let rating = &seller["rating"];
    assert_eq!(
        keys(rating),
        sorted(&[
            "score",
            "satisfaction",
            "friendliness",
            "reliability",
            "reply_rate_percent",
            "reply_time"
        ])
    );
    assert!((rating["score"].as_f64().expect("score") - 0.7).abs() < 1e-9);
    assert_eq!(
        rating["satisfaction"],
        serde_json::json!({"level": 2, "label": "TOP"})
    );
    assert_eq!(rating["friendliness"]["label"], "Freundlich");
    assert_eq!(rating["reliability"]["label"], "Zuverlässig");

    let attributes = item["attributes"].as_array().expect("attributes");
    assert!(attributes.contains(&serde_json::json!({
        "key": "fahrraeder.art",
        "name": "Art",
        "value": "Damen",
        "raw_value": "damen",
        "unit": null
    })));
    assert!(
        attributes
            .iter()
            .all(|attribute| keys(attribute)
                == sorted(&["key", "name", "value", "raw_value", "unit"]))
    );

    let images = item["images"].as_array().expect("images");
    assert_eq!(
        images.len(),
        item["image_count"].as_u64().expect("count") as usize
    );
    assert!(images[0]["link"].as_str().expect("link").contains("$_57."));
    assert!(images[0]["thumbnail_link"]
        .as_str()
        .expect("thumb")
        .contains("$_2."));

    let description = item["description"].as_str().expect("description");
    assert!(!description.contains("&#x2F;"));
    assert!(description.contains("https://recyclies.com"));
    assert!(item["legal_notice"]
        .as_str()
        .expect("legal notice")
        .contains("Mehringdamm 27"));
    assert!(!item["legal_notice"].as_str().expect("legal").contains('\r'));
    assert!(item["posted_at"].as_str().expect("posted").ends_with('Z'));
    assert!(item["updated_at"].as_str().expect("updated").ends_with('Z'));
}

#[test]
fn search_page_rows_and_histogram() {
    let page = normalize::search_page(&fixture("search.json"));
    assert_eq!(page.rows.len(), 2);
    assert_eq!(page.total, 319_283);
    assert!(page.histogram.is_empty());

    let store_row = &page.rows[0];
    assert_eq!(store_row["id"], "3453159155");
    assert_eq!(
        store_row["seller"]["store"],
        serde_json::json!({
            "id": "121085",
            "name": "REINHARD EBBERT NUTZFAHRZEUGE",
            "slug": "reinhard-ebbert-nutzfahrzeuge",
            "link": "https://www.kleinanzeigen.de/pro/reinhard-ebbert-nutzfahrzeuge",
        })
    );
    assert_eq!(
        page.rows[1]["seller"]["store"],
        Value::Null,
        "plain rows carry no store"
    );
    for row in &page.rows {
        assert_eq!(row["category"]["id"], "216");
        assert_eq!(row["seller"]["type"], "commercial");
        assert_eq!(
            row["shipping"],
            serde_json::json!({"is_available": false, "carriers": []})
        );
        assert_eq!(row["views"], Value::Null);
    }

    let attributes = store_row["attributes"].as_array().expect("attributes");
    let keys: Vec<&str> = attributes
        .iter()
        .filter_map(|attribute| attribute["key"].as_str())
        .collect();
    assert!(keys.contains(&"autos.marke"));
    let km = attributes
        .iter()
        .find(|attribute| attribute["key"] == "autos.km")
        .expect("mileage attribute");
    assert_eq!(km["value"], 187_000);
    assert_eq!(km["unit"], "km");
    assert_eq!(km["raw_value"], "187000");

    let description = store_row["description"].as_str().expect("description");
    assert!(description.contains('\n'));
    assert!(!description.contains("<br"));
    assert_eq!(page.rows[1]["type"], "wanted");
    assert_eq!(page.rows[1]["price"]["type"], "negotiable");
    assert_eq!(page.rows[1]["price"]["is_negotiable"], true);
    assert_eq!(page.rows[1]["price"]["amount"], Value::Null);
}

#[test]
fn free_listing_price() {
    let page = normalize::search_page(&fixture("search_free.json"));
    let price = &page.rows[0]["price"];
    assert_eq!(price["type"], "free");
    assert_eq!(price["is_free"], true);
    assert_eq!(price["amount"], 0);
    let counts: Vec<i64> = page
        .histogram
        .iter()
        .map(|bucket| bucket["count"].as_i64().expect("count"))
        .collect();
    let mut sorted_counts = counts.clone();
    sorted_counts.sort_unstable_by(|left, right| right.cmp(left));
    assert_eq!(counts, sorted_counts, "histogram is count-descending");
    assert_eq!(page.histogram[0]["id"], "80");
    assert!(page
        .histogram
        .iter()
        .all(|bucket| keys(bucket) == sorted(&["id", "count"])));
}

#[test]
fn listing_partial_payload_never_crashes() {
    assert!(normalize::listing(&Value::Null).is_none());
    assert!(normalize::listing(&serde_json::json!({})).is_none());
    let minimal = normalize::listing(&serde_json::json!({"id": "5"})).expect("minimal");
    assert_eq!(minimal["id"], "5");
    assert_eq!(minimal["price"], Value::Null);
    let partial = normalize::listing(&serde_json::json!({
        "ad": {
            "id": "7",
            "price": {"amount": {}},
            "attributes": {"attribute": {"name": "a.b"}},
            "pictures": {},
            "locations": {},
            "category": {}
        }
    }))
    .expect("partial");
    assert_eq!(partial["id"], "7");
    assert_eq!(partial["attributes"], serde_json::json!([]));
    assert_eq!(partial["images"], serde_json::json!([]));
    assert_eq!(partial["category"], Value::Null);
}

#[test]
fn seller_profile() {
    let item = normalize::seller(&fixture("seller.json")).expect("seller");
    assert_eq!(
        keys(&item),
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
    assert_eq!(item["id"], "131267961");
    assert_eq!(item["name"], "Privat");
    assert_eq!(item["type"], "private");
    assert_eq!(item["account_type"], "private");
    assert_eq!(item["member_since"], "2023-06-16");
    assert_eq!(item["has_secure_payment"], false);
    assert_eq!(item["active_listings"], 5);
    assert_eq!(item["total_listings"], 122);
    assert_eq!(item["followers"], 13);
    assert_eq!(item["store"], Value::Null);
    assert!(item["link"]
        .as_str()
        .expect("link")
        .ends_with("userId=131267961"));
    let rating = &item["rating"];
    assert_eq!(rating["reply_rate_percent"], 80);
    assert_eq!(rating["reply_time"], "10min");
    let score = rating["score"].as_f64().expect("score");
    assert!((0.0..=1.0).contains(&score));
}

#[test]
fn seller_with_store() {
    let item = normalize::seller(&fixture("seller_store.json")).expect("seller");
    assert_eq!(item["account_type"], "commercial_propremium");
    assert_eq!(item["followers"], 1295);
    let store = &item["store"];
    assert_eq!(
        keys(store),
        sorted(&["id", "name", "slug", "link", "logo", "contact_person"])
    );
    assert_eq!(store["id"], "202135");
    assert_eq!(store["slug"], "holz--naturstein--historische-baustoffe");
    assert!(store["logo"].as_str().expect("logo").contains("$_57."));
    assert!(!store["logo"].as_str().expect("logo").contains("{imageId}"));
}

#[test]
fn store_profile() {
    let item = normalize::store(&fixture("store.json")).expect("store");
    assert_eq!(
        keys(&item),
        sorted(&[
            "id",
            "name",
            "slug",
            "link",
            "seller_id",
            "summary",
            "description",
            "highlights",
            "website",
            "phones",
            "account_type",
            "is_active",
            "is_commercial",
            "has_showcase",
            "logo",
            "header_image",
            "images",
            "address",
            "opening_hours",
            "legal_notice"
        ])
    );
    assert_eq!(item["id"], "202135");
    assert_eq!(item["seller_id"], "158553607");
    assert_eq!(item["address"]["city"], "Ahaus");
    assert_eq!(item["address"]["state"], "Nordrhein-Westfalen");
    assert_eq!(item["address"]["location_id"], "1176");
    assert_eq!(
        item["opening_hours"][0],
        serde_json::json!({"days": "Mo - Fr", "hours": ["09:00 - 17:30"]})
    );
    assert_eq!(item["phones"], serde_json::json!(["0031534317776"]));
    assert_eq!(item["highlights"][0], "Faire preise");
    assert!(item["is_active"].as_bool().expect("active"));
    assert!(item["is_commercial"].as_bool().expect("commercial"));
    assert!(!item["has_showcase"].as_bool().expect("showcase"));
    let images = item["images"].as_array().expect("images");
    assert!(!images.is_empty());
    let rendered = format!(
        "{}{}",
        item["logo"].as_str().unwrap_or_default(),
        item["header_image"].as_str().unwrap_or_default()
    );
    assert!(!rendered.contains("{imageId}"));
    assert!(normalize::store(&serde_json::json!({})).is_none());
}

#[test]
fn category_tree_and_flattening() {
    let tree = normalize::categories(&fixture("categories.json")).expect("tree");
    assert_eq!(
        keys(&tree),
        sorted(&["id", "name", "slug", "parent_id", "link", "children"])
    );
    assert_eq!(tree["id"], "0");
    assert_eq!(tree["link"], "https://www.kleinanzeigen.de");
    let children: Vec<&str> = tree["children"]
        .as_array()
        .expect("children")
        .iter()
        .filter_map(|child| child["id"].as_str())
        .collect();
    assert_eq!(children, vec!["210", "195"]);
    let autos = &tree["children"][0]["children"][0];
    assert_eq!(
        *autos,
        serde_json::json!({
            "id": "216",
            "name": "Autos",
            "slug": "Autos",
            "parent_id": "210",
            "link": "https://www.kleinanzeigen.de/s-kategorie/c216",
            "children": []
        })
    );
    let flat = normalize::flatten_categories(&tree);
    let autos = flat.iter().find(|row| row.id == "216").expect("216");
    assert_eq!(autos.path, vec!["Auto, Rad & Boot", "Autos"]);
    let root = flat.iter().find(|row| row.id == "0").expect("root");
    assert!(root.path.is_empty());
}

#[test]
fn category_filters() {
    let items = normalize::filters(&fixture("filters.json"));
    assert!(items.iter().all(|item| keys(item)
        == sorted(&[
            "key",
            "name",
            "type",
            "is_searchable",
            "is_range",
            "is_multi_select",
            "unit",
            "min",
            "max",
            "group",
            "depends_on",
            "child_filter",
            "options",
            "suggested_values"
        ])));
    let by_key = |key: &str| {
        items
            .iter()
            .find(|item| item["key"] == key)
            .unwrap_or_else(|| panic!("{key}"))
    };
    let make = by_key("autos.marke");
    assert_eq!(make["type"], "choice");
    assert_eq!(make["child_filter"], "autos.model");
    assert_eq!(make["is_searchable"], true);
    assert!(make["options"]
        .as_array()
        .expect("options")
        .contains(&serde_json::json!({"value": "bmw", "label": "BMW"})));
    let km = by_key("autos.km");
    assert_eq!(km["is_range"], true);
    assert_eq!(km["type"], "number");
    assert_eq!(km["unit"], "km");
    assert_eq!(km["min"], 0);
    assert_eq!(km["max"], 2_000_000);
    assert!(km["suggested_values"]
        .as_array()
        .expect("suggested")
        .contains(&serde_json::json!(100_000)));
    let navi = by_key("autos.navi");
    assert_eq!(navi["type"], "boolean");
    assert_eq!(navi["group"], "Innenausstattung");
    assert_eq!(by_key("autos.ezm")["is_searchable"], false);
    assert_eq!(make["depends_on"], Value::Null);
    assert_eq!(by_key("autos.fuel")["type"], "choice");
}

#[test]
fn locations_and_detail() {
    let rows = normalize::locations(&fixture("locations.json"), false);
    assert_eq!(rows.len(), 3);
    assert_eq!(
        keys(&rows[0]),
        sorted(&[
            "id",
            "name",
            "link",
            "postal_code",
            "state",
            "latitude",
            "longitude",
            "radius_km",
            "parent_id",
            "children_count"
        ])
    );
    assert_eq!(rows[0]["id"], "929");
    assert_eq!(rows[0]["state"], "Nordrhein-Westfalen");
    assert_eq!(rows[0]["link"], "https://www.kleinanzeigen.de/s-ort/l929");
    assert_eq!(rows[0]["children_count"], 22);
    assert_eq!(rows[0]["postal_code"], Value::Null);

    let detail = normalize::location_detail(&fixture("location.json")).expect("detail");
    assert_eq!(detail["id"], "929");
    assert_eq!(detail["parent_id"], "928");
    let children = detail["children"].as_array().expect("children");
    assert_eq!(children.len(), 2);
    assert_eq!(children[0]["id"], "24199");
    assert_eq!(children[0]["children"], serde_json::json!([]));
}

#[test]
fn view_counts() {
    let counts = normalize::view_counts(&fixture("views.json"));
    assert_eq!(counts.get("3439651996"), Some(&7485));
    assert_eq!(counts.get("1"), Some(&33));
    let single = normalize::view_counts(&serde_json::json!({"adId": "5", "value": 7}));
    assert_eq!(single.get("5"), Some(&7));
    assert!(normalize::view_counts(&serde_json::json!({})).is_empty());
}

#[test]
fn similar_ids_and_suggestions() {
    let ids = normalize::similar_ids(&markup("listing_page.html"));
    assert_eq!(ids.len(), 3);
    assert!(ids.iter().all(|id| id.chars().all(|c| c.is_ascii_digit())));
    assert!(normalize::similar_ids("").is_empty());

    let hits = normalize::suggestions(&fixture("suggestions.json"));
    assert_eq!(hits.len(), 3);
    assert_eq!(
        keys(&hits[0]),
        sorted(&["text", "search_frequency", "categories"])
    );
    assert_eq!(hits[0]["text"], "fahrrad");
    assert!(hits[0]["search_frequency"].as_i64().expect("frequency") > 1000);
    assert_eq!(
        hits[0]["categories"][0],
        serde_json::json!({"id": "217", "name": "Fahrräder & Zubehör"})
    );
    assert!(hits[0]["categories"]
        .as_array()
        .expect("categories")
        .iter()
        .all(|cat| cat["id"] != "0"));
    assert!(normalize::suggestions(&serde_json::json!({})).is_empty());
}

#[test]
fn pagination_window() {
    assert_eq!(normalize::total_pages(155_000, 25, 10_000), 400);
    assert_eq!(normalize::total_pages(250, 100, 10_000), 3);
    assert_eq!(normalize::total_pages(0, 25, 10_000), 0);
}

#[test]
fn store_keeps_both_phone_numbers_in_order() {
    // No store in the live sample carried `phoneNumber2`, so this pins the schema-shaped branch:
    // both numbers survive in payload order and blanks are dropped, like `parsers.py`.
    let raw = serde_json::json!({
        "id": "900001",
        "title": "Werkstatt",
        "urlExtension": "werkstatt",
        "phoneNumber": "030 123456",
        "phoneNumber2": "0170 7654321",
        "locationName": "Berlin - Mitte"
    });
    let item = normalize::store(&raw).expect("store");
    assert_eq!(
        item["phones"],
        serde_json::json!(["030 123456", "0170 7654321"])
    );

    let blank = serde_json::json!({
        "id": "900002",
        "phoneNumber": "030 123456",
        "phoneNumber2": "   "
    });
    let item = normalize::store(&blank).expect("store");
    assert_eq!(item["phones"], serde_json::json!(["030 123456"]));
}
