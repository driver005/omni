//! Fixture tests over samples captured from the live app API on 2026-12-14
//! (`tests/fixtures/upstream/live`, provenance in `SOURCES.md`).
//!
//! Every assertion was cross-checked against the reference `kleinanzeigen/parsers.py`: both
//! implementations produce the same JSON for these payloads. No network.

use serde_json::{json, Value};

use kleinanzeigen::upstream::normalize;

fn fixture(name: &str) -> Value {
    let path = format!(
        "{}/tests/fixtures/upstream/live/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("{path}: {error}"))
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
fn price_reduction_sets_original_amount() {
    let item = normalize::listing(&fixture("listing_price_reduction.json")).expect("listing");
    assert_eq!(item["id"], "3590657698");
    assert_eq!(
        item["price"],
        json!({
            "amount": 3500,
            "currency": "EUR",
            "type": "fixed",
            "is_negotiable": false,
            "is_free": false,
            "original_amount": 3900,
            "is_reduced": true,
        })
    );
    assert_eq!(item["promotions"], json!(["bump_up"]));
    assert_eq!(item["is_top_ad"], false);
    assert_eq!(
        item["shipping"],
        json!({"is_available": null, "carriers": []})
    );
    assert_eq!(item["posted_at"], "2026-12-14T12:04:32Z");
    assert_eq!(item["updated_at"], "2026-12-11T21:52:31Z");
    assert_eq!(
        item["location"],
        json!({
            "id": "1960",
            "name": "41179 Mönchengladbach",
            "postal_code": "41179",
            "locality": "Mönchengladbach",
            "state": "Nordrhein-Westfalen",
            "street": null,
            "latitude": 51.164207,
            "longitude": 6.353676,
        })
    );
    assert_eq!(
        item["seller"]["rating"]["satisfaction"],
        json!({"level": 1, "label": "OK"})
    );
}

#[test]
fn boolean_long_and_date_attributes_are_typed() {
    let item = normalize::listing(&fixture("listing_price_reduction.json")).expect("listing");
    let attributes = item["attributes"].as_array().expect("attributes");
    let by_key = |key: &str| {
        attributes
            .iter()
            .find(|attribute| attribute["key"] == key)
            .unwrap_or_else(|| panic!("{key}"))
    };

    // LONG -> JSON number, unit kept.
    assert_eq!(
        *by_key("autos.km"),
        json!({"key": "autos.km", "name": "Kilometerstand", "value": 137330,
               "raw_value": "137330", "unit": "km"})
    );
    // BOOLEAN -> JSON bool, raw token kept.
    assert_eq!(
        *by_key("autos.navi"),
        json!({"key": "autos.navi", "name": "Navigationssystem", "value": true,
               "raw_value": "true", "unit": null})
    );
    // DATE -> the raw date token, also in `value`.
    assert_eq!(
        *by_key("autos.ezdate"),
        json!({"key": "autos.ezdate", "name": "Erstzulassung", "value": "2014-10",
               "raw_value": "2014-10", "unit": null})
    );
    // ENUM -> the site's label, `raw_value` the filter token.
    assert_eq!(
        *by_key("autos.anzahl_tueren"),
        json!({"key": "autos.anzahl_tueren", "name": "Anzahl Türen", "value": "4/5",
               "raw_value": "4_5", "unit": null})
    );
}

#[test]
fn decimal_attributes_and_a_bare_store_ref() {
    let item = normalize::listing(&fixture("listing_attributes.json")).expect("listing");
    let attributes = item["attributes"].as_array().expect("attributes");
    assert!(attributes.contains(&json!({
        "key": "wohnung_kaufen.qm", "name": "Wohnfläche", "value": 81.93,
        "raw_value": "81.93", "unit": "m²"
    })));
    assert!(attributes.contains(&json!({
        "key": "wohnung_kaufen.balcony", "name": "Balkon", "value": true,
        "raw_value": "true", "unit": null
    })));
    // Store id without title/slug: name, slug and link stay null.
    assert_eq!(
        item["seller"]["store"],
        json!({"id": "135976", "name": null, "slug": null, "link": null})
    );
    assert_eq!(item["seller"]["phone"], "00493853020060");
    assert_eq!(item["category"]["id"], "196");
}

#[test]
fn shipping_options_become_carriers() {
    let item = normalize::listing(&fixture("listing_shipping.json")).expect("listing");
    assert_eq!(
        item["shipping"],
        json!({"is_available": true, "carriers": ["DHL", "Hermes"]})
    );
    assert_eq!(
        keys(&item["shipping"]),
        sorted(&["is_available", "carriers"])
    );
    // A `buy_now` chip marks direct purchase; shipping comes from the carriers, not a chip.
    assert_eq!(item["is_buy_now"], true);
    assert_eq!(
        item["price"],
        json!({
            "amount": 30,
            "currency": "EUR",
            "type": "negotiable",
            "is_negotiable": true,
            "is_free": false,
            "original_amount": null,
            "is_reduced": false,
        })
    );
    assert_eq!(item["category"]["id"], "217");
    assert_eq!(item["updated_at"], Value::Null);
    assert_eq!(item["seller"]["name"], Value::Null);
    assert_eq!(item["seller"]["rating"], Value::Null);
}

#[test]
fn documents_are_extracted_from_a_detail() {
    let item = normalize::listing(&fixture("listing_documents.json")).expect("listing");
    let documents = item["documents"].as_array().expect("documents");
    assert_eq!(documents.len(), 1);
    assert_eq!(
        documents[0],
        json!({
            "title": "Lageplan Grundstück Rödenhof ND 550 qm Jan 2026",
            "link": "https://dl.kleinanzeigen-user-content.de/dokumente/67599585-5121-472a-b5f7-67bca2ec768a.pdf",
        })
    );
    assert_eq!(keys(&documents[0]), sorted(&["title", "link"]));
    // Documents do not leak into the tour list and vice versa.
    assert_eq!(item["virtual_tours"], json!([]));
    assert_eq!(item["price"]["amount"], 659_500);
}

/// The ad is real (3599147690, BMW X3); its `medias` block was added by hand because no live ad
/// in the sample carried one (36 details, ~650 search rows, see `live/SOURCES.md`). The block uses
/// the shape `parsers.py` reads, so this pins the mapping, not the API's token values.
#[test]
fn media_becomes_virtual_tours() {
    let item = normalize::listing(&fixture("listing_media_constructed.json")).expect("listing");
    let tours = item["virtual_tours"].as_array().expect("virtual tours");
    assert_eq!(
        item["virtual_tours"],
        json!([
            {
                "title": "Video-Rundgang",
                "link": "https://media.kleinanzeigen.de/video/rundgang-3599147690.mp4",
                "type": "VIDEO",
            },
            {
                "title": "360 Grad Ansicht",
                "link": "https://img.kleinanzeigen.de/api/v1/tour/360/index.html",
                "type": "VIRTUAL_TOUR",
            },
        ])
    );
    assert_eq!(keys(&tours[0]), sorted(&["title", "link", "type"]));
    assert_eq!(item["documents"], json!([]));
    // Image count only counts pictures, tours are not pictures.
    assert_eq!(item["image_count"], 3);
}

#[test]
fn store_profile_website_and_phones() {
    let item = normalize::store(&fixture("store_website.json")).expect("store");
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
            "legal_notice",
        ])
    );
    assert_eq!(item["id"], "139173");
    assert_eq!(item["slug"], "equiland-shop");
    assert_eq!(item["website"], "http://www.equiland-shop.com");
    assert_eq!(item["phones"], json!(["039080387688"]));
    assert_eq!(item["opening_hours"], json!([]));
    assert_eq!(item["summary"], Value::Null);
    assert_eq!(
        item["address"],
        json!({
            "street": null,
            "postal_code": "30159",
            "city": "Mitte",
            "state": "Hannover",
            "location_id": "3163",
            "latitude": 52.375,
            "longitude": 9.7388,
        })
    );
    assert_eq!(item["account_type"], "commercial_probasic");
    assert_eq!(item["has_showcase"], false);
}

#[test]
fn store_profile_with_two_opening_hours() {
    let item = normalize::store(&fixture("store_hours.json")).expect("store");
    assert_eq!(
        item["opening_hours"],
        json!([
            {"days": "Mo - Fr", "hours": ["09:00 - 17:30"]},
            {"days": "Sa", "hours": ["09:00 - 14:00"]},
        ])
    );
    assert_eq!(item["website"], Value::Null);
    assert_eq!(item["phones"], json!(["0031534317776"]));
    assert_eq!(item["highlights"].as_array().expect("highlights").len(), 3);
    assert_eq!(item["images"].as_array().expect("images").len(), 2);
    assert!(item["logo"].as_str().expect("logo").contains("$_57."));
    assert_eq!(item["address"]["city"], "Ahaus");
    assert_eq!(item["address"]["state"], "Nordrhein-Westfalen");
}

#[test]
fn location_postal_code_from_id_name() {
    let rows = normalize::locations(&fixture("locations_postal.json"), false);
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        json!({
            "id": "26895",
            "name": "83707 Bad Wiessee",
            "link": "https://www.kleinanzeigen.de/s-ort/l26895",
            "postal_code": "83707",
            "state": "Bayern",
            "latitude": 47.716515,
            "longitude": 11.719984,
            "radius_km": 5,
            "parent_id": "26894",
            "children_count": 0,
        })
    );
    assert_eq!(rows[1]["id"], "5887");
    assert_eq!(rows[1]["postal_code"], "83707");
    assert_eq!(rows[1]["parent_id"], "15571");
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
            "children_count",
        ])
    );
}

#[test]
fn algolia_suggestions_keep_the_hit_shape() {
    let hits = normalize::suggestions(&fixture("suggestions_live.json"));
    assert_eq!(
        hits,
        vec![
            json!({
                "text": "kentucky ausreitdecke",
                "search_frequency": 1104,
                "categories": [{"id": "313", "name": "Zubehör"}],
            }),
            json!({
                "text": "vorwerk vk7 neu",
                "search_frequency": 896,
                "categories": [{"id": "176", "name": "Haushaltsgeräte"}],
            }),
            json!({
                "text": "kniehocker",
                "search_frequency": 1425,
                "categories": [
                    {"id": "93", "name": "Büro"},
                    {"id": "88", "name": "Wohnzimmer"},
                ],
            }),
        ]
    );
    for hit in &hits {
        assert_eq!(
            keys(hit),
            sorted(&["text", "search_frequency", "categories"])
        );
        // The root category ("0", "Alle Kategorien") is never echoed.
        assert!(hit["categories"]
            .as_array()
            .expect("categories")
            .iter()
            .all(|cat| cat["id"] != "0"));
    }
}

#[test]
fn real_estate_search_carries_category_cards() {
    let page = normalize::search_page(&fixture("search_immobilien.json"));
    assert_eq!(page.total, 667_060);
    assert_eq!(page.rows.len(), 2);
    assert_eq!(
        page.histogram,
        vec![
            json!({"id": "195", "count": 667_060}),
            json!({"id": "208", "count": 226_492}),
            json!({"id": "203", "count": 152_175}),
            json!({"id": "196", "count": 76_756}),
            json!({"id": "205", "count": 11_343}),
        ]
    );
    assert_eq!(page.rows[0]["category"]["id"], "199");
    assert_eq!(page.rows[0]["category"]["name"], "Auf Zeit & WG");
    assert_eq!(page.rows[1]["category"]["id"], "208");
    assert_eq!(page.rows[1]["category"]["slug"], "Haus_kaufen");
    assert_eq!(page.rows[1]["seller"]["store"]["name"], "Hein Immobilien");
    // This row carries chips (`buy_now`), so the "Versand möglich" probe answers false.
    assert_eq!(
        page.rows[0]["shipping"],
        json!({"is_available": false, "carriers": []})
    );
}

#[test]
fn jobs_search_carries_category_cards() {
    let page = normalize::search_page(&fixture("search_jobs.json"));
    assert_eq!(page.total, 516_033);
    assert_eq!(
        page.histogram,
        vec![
            json!({"id": "102", "count": 516_033}),
            json!({"id": "111", "count": 83_193}),
            json!({"id": "118", "count": 12_609}),
        ]
    );
    assert_eq!(page.rows[0]["category"]["id"], "123");
    assert_eq!(page.rows[0]["category"]["name"], "Sozialer Sektor & Pflege");
    assert_eq!(page.rows[0]["type"], "offer");
    assert_eq!(page.rows[1]["category"]["id"], "111");
}

#[test]
fn category_ids_resolve_with_name_and_path() {
    let tree = normalize::categories(&fixture("categories_full.json")).expect("tree");
    assert_eq!(tree["id"], "0");
    assert_eq!(tree["link"], "https://www.kleinanzeigen.de");
    let flat = normalize::flatten_categories(&tree);
    let row = |id: &str| {
        flat.iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("{id}"))
    };

    let immobilien = row("195");
    assert_eq!(immobilien.name.as_deref(), Some("Immobilien"));
    assert_eq!(immobilien.slug.as_deref(), Some("Immobilien"));
    assert_eq!(immobilien.path, vec!["Immobilien"]);

    let houses = row("208");
    assert_eq!(houses.name.as_deref(), Some("Häuser zum Kauf"));
    assert_eq!(houses.slug.as_deref(), Some("Haus_kaufen"));
    assert_eq!(houses.parent_id.as_deref(), Some("195"));
    assert_eq!(houses.path, vec!["Immobilien", "Häuser zum Kauf"]);

    let rents = row("203");
    assert_eq!(rents.name.as_deref(), Some("Mietwohnungen"));
    assert_eq!(rents.slug.as_deref(), Some("Wohnung_mieten"));
    assert_eq!(rents.path, vec!["Immobilien", "Mietwohnungen"]);

    let jobs = row("102");
    assert_eq!(jobs.name.as_deref(), Some("Jobs"));
    assert_eq!(jobs.slug.as_deref(), Some("Jobs"));
    assert_eq!(jobs.path, vec!["Jobs"]);
}
