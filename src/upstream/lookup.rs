//! Reference lookups shared by the handlers: the category tree, a category's filter metadata, and
//! the resolution of `category` / `location` / `store` refs into upstream ids.
//!
//! Input the site does not know answers 400 with the reference's user-facing message.

use serde_json::{json, Value};

use super::error::UpstreamError;
use super::fetch;
use super::normalize::{self, CategoryRow};
use super::refs::{CategoryRef, LocationRef, StoreRef};
use super::source::ApiSource;

fn invalid(message: impl Into<String>) -> UpstreamError {
    UpstreamError::client(message.into())
}

// ---- categories -----------------------------------------------------------------------------

/// The whole category tree (root id 0), parsed.
///
/// # Errors
///
/// Returns a client or internal error when the tree is missing or empty.
pub async fn category_tree<S: ApiSource + ?Sized>(source: &S) -> Result<Value, UpstreamError> {
    let raw = fetch::api(source, "categories", "categories.json", Vec::new()).await?;
    normalize::categories(&raw)
        .ok_or_else(|| UpstreamError::internal("kleinanzeigen categories failed: empty tree"))
}

/// `{category id: row}` with names, slugs and paths.
///
/// # Errors
///
/// Returns the [`category_tree`] errors.
pub async fn category_index<S: ApiSource + ?Sized>(
    source: &S,
) -> Result<Vec<CategoryRow>, UpstreamError> {
    let tree = category_tree(source).await?;
    Ok(normalize::flatten_categories(&tree))
}

/// A validated category ref -> category id.
///
/// # Errors
///
/// Returns a client error for an unknown or ambiguous category.
pub async fn category_id<S: ApiSource + ?Sized>(
    source: &S,
    reference: &CategoryRef,
) -> Result<String, UpstreamError> {
    let index = category_index(source).await?;
    match reference {
        CategoryRef::Id(id) => {
            if index.iter().any(|row| row.id == *id) {
                Ok(id.clone())
            } else {
                Err(invalid(format!(
                    "Unknown category id {id} (see /kleinanzeigen/categories)."
                )))
            }
        }
        CategoryRef::Name(name) => {
            let wanted = norm(name);
            let mut hits: Vec<String> = Vec::new();
            for row in index.iter().filter(|row| row.id != "0") {
                let matches = [row.name.as_deref(), row.slug.as_deref()]
                    .into_iter()
                    .flatten()
                    .any(|label| norm(label) == wanted);
                if matches && !hits.contains(&row.id) {
                    hits.push(row.id.clone());
                }
            }
            match hits.len() {
                1 => Ok(hits.remove(0)),
                0 => Err(invalid(format!(
                    "Unknown category '{name}'. See /kleinanzeigen/categories."
                ))),
                _ => Err(invalid(format!(
                    "Category name '{name}' is ambiguous — use one of the ids {hits:?}."
                ))),
            }
        }
    }
}

fn norm(value: &str) -> String {
    value
        .to_lowercase()
        .replace(['_', '&', ','], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The category card (`id`, `name`, `slug`, `parent_id`, `path`) of one id.
///
/// # Errors
///
/// Returns the [`category_index`] errors.
pub async fn category_card<S: ApiSource + ?Sized>(
    source: &S,
    id: &str,
) -> Result<Option<Value>, UpstreamError> {
    let index = category_index(source).await?;
    Ok(index.iter().find(|row| row.id == id).map(|row| {
        json!({
            "id": row.id,
            "name": row.name,
            "slug": row.slug,
            "parent_id": row.parent_id,
            "path": row.path,
        })
    }))
}

/// The tree node of one category.
///
/// # Errors
///
/// Returns the [`category_tree`] errors.
pub async fn subtree<S: ApiSource + ?Sized>(
    source: &S,
    id: &str,
) -> Result<Option<Value>, UpstreamError> {
    let tree = category_tree(source).await?;
    Ok(find_node(&tree, id).cloned())
}

fn find_node<'a>(node: &'a Value, id: &str) -> Option<&'a Value> {
    if node.get("id").and_then(Value::as_str) == Some(id) {
        return Some(node);
    }
    for child in node
        .get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        if let Some(hit) = find_node(child, id) {
            return Some(hit);
        }
    }
    None
}

/// Filter metadata of one category.
///
/// # Errors
///
/// Returns a client or internal error when the metadata cannot be read.
pub async fn category_filters<S: ApiSource + ?Sized>(
    source: &S,
    id: &str,
) -> Result<Vec<Value>, UpstreamError> {
    let raw = fetch::api(
        source,
        "category filters",
        &format!("attributes/metadata/{id}.json"),
        Vec::new(),
    )
    .await?;
    Ok(normalize::filters(&raw))
}

// ---- filters --------------------------------------------------------------------------------

/// The category a set of filter keys belongs to: the key prefix (`autos` in `autos.marke`) is the
/// lower-cased category slug.
///
/// # Errors
///
/// Returns a client error when the keys span categories or no category matches the prefix.
pub async fn category_for_filters<S: ApiSource + ?Sized>(
    source: &S,
    attrs: &[(String, String)],
) -> Result<String, UpstreamError> {
    let mut prefixes: Vec<String> = Vec::new();
    for (key, _) in attrs {
        let prefix = key.split('.').next().unwrap_or_default().to_owned();
        if !prefixes.contains(&prefix) {
            prefixes.push(prefix);
        }
    }
    if prefixes.len() != 1 {
        return Err(invalid(
            "All filters must belong to one category (same prefix before the dot).",
        ));
    }
    let prefix = prefixes.remove(0);
    let index = category_index(source).await?;
    let hits: Vec<String> = index
        .iter()
        .filter(|row| {
            row.slug
                .as_deref()
                .is_some_and(|slug| slug.to_lowercase() == prefix)
        })
        .map(|row| row.id.clone())
        .collect();
    match hits.len() {
        1 => Ok(hits[0].clone()),
        _ => Err(invalid(format!(
            "Pass `category` together with the '{prefix}.*' filters."
        ))),
    }
}

/// Validates `{filter key: raw value}` against the category's metadata and normalizes the values
/// to upstream tokens.
///
/// # Errors
///
/// Returns a client error for an unknown key, a non-searchable key or a value outside the metadata
/// (choice token or numeric range).
pub async fn validate_filters<S: ApiSource + ?Sized>(
    source: &S,
    category_id: &str,
    attrs: &[(String, String)],
) -> Result<Vec<(String, String)>, UpstreamError> {
    if attrs.is_empty() {
        return Ok(Vec::new());
    }
    let metadata = category_filters(source, category_id).await?;
    let children: Vec<String> = metadata
        .iter()
        .filter_map(|meta| meta.get("child_filter").and_then(Value::as_str))
        .map(str::to_owned)
        .collect();
    let mut out: Vec<(String, String)> = Vec::new();
    for (key, value) in attrs {
        let Some(meta) = metadata
            .iter()
            .find(|meta| meta.get("key").and_then(Value::as_str) == Some(key))
        else {
            if children.iter().any(|child| child == key) {
                out.push((key.clone(), value.trim().to_lowercase().replace(' ', "_")));
                continue;
            }
            let mut known: Vec<&str> = metadata
                .iter()
                .filter(|meta| {
                    meta.get("is_searchable")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                })
                .filter_map(|meta| meta.get("key").and_then(Value::as_str))
                .collect();
            known.sort_unstable();
            let available = if known.is_empty() {
                "none".to_owned()
            } else {
                known.join(", ")
            };
            return Err(invalid(format!(
                "Unknown filter '{key}' for category {category_id}. Available: {available}."
            )));
        };
        if !meta
            .get("is_searchable")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            return Err(invalid(format!("Filter '{key}' cannot be searched on.")));
        }
        let value = value.trim();
        if meta
            .get("is_range")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            let (low, high) = match value.split_once(',') {
                Some((low, high)) => (low.to_owned(), high.to_owned()),
                None => (value.to_owned(), value.to_owned()),
            };
            for bound in [&low, &high] {
                if !bound.is_empty() {
                    check_number(key, bound, meta)?;
                }
            }
            if !low.is_empty()
                && !high.is_empty()
                && low.parse::<f64>().unwrap_or(0.0) > high.parse::<f64>().unwrap_or(0.0)
            {
                return Err(invalid(format!(
                    "Filter {key}: the range minimum is above its maximum."
                )));
            }
            out.push((key.clone(), format!("{low},{high}")));
        } else if meta.get("type").and_then(Value::as_str) == Some("boolean") {
            let low = value.to_lowercase();
            if !matches!(
                low.as_str(),
                "true" | "false" | "1" | "0" | "yes" | "no" | "ja" | "nein"
            ) {
                return Err(invalid(format!(
                    "Filter {key} is a flag: use true or false."
                )));
            }
            let token = if matches!(low.as_str(), "true" | "1" | "yes" | "ja") {
                "true"
            } else {
                "false"
            };
            out.push((key.clone(), token.to_owned()));
        } else {
            let options = meta
                .get("options")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or_default();
            if options.is_empty() {
                out.push((key.clone(), value.to_owned()));
                continue;
            }
            let wanted = norm(value);
            let mut token = None;
            for option in options {
                if let Some(raw) = option.get("value").and_then(Value::as_str) {
                    if norm(raw) == wanted {
                        token = Some(raw.to_owned());
                        break;
                    }
                }
            }
            if token.is_none() {
                for option in options {
                    if let Some(label) = option.get("label").and_then(Value::as_str) {
                        if norm(label) == wanted {
                            token = option
                                .get("value")
                                .and_then(Value::as_str)
                                .map(str::to_owned);
                            break;
                        }
                    }
                }
            }
            let Some(token) = token else {
                let allowed = options
                    .iter()
                    .take(80)
                    .filter_map(|option| option.get("value").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(invalid(format!(
                    "Filter {key}: '{value}' is not one of: {allowed}."
                )));
            };
            out.push((key.clone(), token));
        }
    }
    Ok(out)
}

fn check_number(key: &str, value: &str, meta: &Value) -> Result<(), UpstreamError> {
    let Ok(number) = value.parse::<f64>() else {
        return Err(invalid(format!("Filter {key}: '{value}' is not a number.")));
    };
    if !number.is_finite() {
        return Err(invalid(format!("Filter {key}: '{value}' is not a number.")));
    }
    if let Some(min) = meta.get("min").and_then(Value::as_f64) {
        if number < min {
            return Err(invalid(format!("Filter {key}: minimum is {min}.")));
        }
    }
    if let Some(max) = meta.get("max").and_then(Value::as_f64) {
        if number > max {
            return Err(invalid(format!("Filter {key}: maximum is {max}.")));
        }
    }
    Ok(())
}

/// `(category id, filters)` -> `(category id, validated upstream attrs)`. Filters without a
/// category pick theirs from the key prefix.
///
/// # Errors
///
/// Returns the [`category_for_filters`] and [`validate_filters`] errors.
pub async fn resolve_filters<S: ApiSource + ?Sized>(
    source: &S,
    category_id: Option<String>,
    filters: &[(String, String)],
) -> Result<(Option<String>, Vec<(String, String)>), UpstreamError> {
    if filters.is_empty() {
        return Ok((category_id, Vec::new()));
    }
    let category_id = match category_id {
        Some(id) => Some(id),
        None => Some(category_for_filters(source, filters).await?),
    };
    let category = category_id.clone().unwrap_or_default();
    let validated = validate_filters(source, &category, filters).await?;
    Ok((category_id, validated))
}

// ---- locations ------------------------------------------------------------------------------

/// A validated location ref -> location id. Names / postal codes take the site's best match.
///
/// # Errors
///
/// Returns a client error when nothing matches the name or postal code.
pub async fn location_id<S: ApiSource + ?Sized>(
    source: &S,
    reference: &LocationRef,
) -> Result<String, UpstreamError> {
    let term = match reference {
        LocationRef::Id(id) => return Ok(id.clone()),
        LocationRef::PostalCode(code) => code.clone(),
        LocationRef::Name(name) => name.clone(),
    };
    let raw = fetch::api(
        source,
        "location lookup",
        "locations.json",
        vec![
            ("q".to_owned(), term.clone()),
            ("depth".to_owned(), "0".to_owned()),
        ],
    )
    .await?;
    normalize::locations(&raw, false)
        .into_iter()
        .find_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
        .ok_or_else(|| {
            invalid(format!(
                "No Kleinanzeigen location matches '{term}' (try /kleinanzeigen/locations/search)."
            ))
        })
}

// ---- stores ---------------------------------------------------------------------------------

/// A validated store ref -> the raw store payload.
///
/// # Errors
///
/// Returns a not-found error when the store does not exist.
pub async fn store_raw<S: ApiSource + ?Sized>(
    source: &S,
    reference: &StoreRef,
) -> Result<Value, UpstreamError> {
    match reference {
        StoreRef::Id(id) => {
            fetch::api_missing(
                source,
                "store",
                &format!("stores/{id}.json"),
                Vec::new(),
                &format!("Store {id} not found on Kleinanzeigen"),
            )
            .await
        }
        StoreRef::Slug(slug) => {
            let raw = match source
                .api_json(
                    "stores.json",
                    vec![("urlExtension".to_owned(), slug.clone())],
                )
                .await
            {
                Ok(raw) => raw,
                Err(crate::error::AppError::BadRequest(_)) => {
                    return Err(UpstreamError::not_found(format!(
                        "Store '{slug}' not found on Kleinanzeigen"
                    )));
                }
                Err(error) => return Err(fetch::failure("store", error)),
            };
            let data = normalize::unwrap(&raw);
            let data = match data {
                Value::Array(rows) => rows
                    .into_iter()
                    .find(Value::is_object)
                    .unwrap_or(Value::Null),
                other => other,
            };
            if normalize::text(normalize::field(&data, "id")).is_none() {
                return Err(UpstreamError::not_found(format!(
                    "Store '{slug}' not found on Kleinanzeigen"
                )));
            }
            Ok(data)
        }
    }
}

/// A validated store ref -> store id.
///
/// # Errors
///
/// Returns the [`store_raw`] errors.
pub async fn store_id<S: ApiSource + ?Sized>(
    source: &S,
    reference: &StoreRef,
) -> Result<String, UpstreamError> {
    match reference {
        StoreRef::Id(id) => {
            store_raw(source, reference).await?;
            Ok(id.clone())
        }
        StoreRef::Slug(_) => {
            let raw = store_raw(source, reference).await?;
            normalize::text(normalize::field(&raw, "id"))
                .ok_or_else(|| UpstreamError::not_found("Store not found on Kleinanzeigen"))
        }
    }
}
