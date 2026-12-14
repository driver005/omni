//! Temporary: consumed by the upcoming upstream handlers.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{json, Value};

/// Query parameters as strings, preserving the order upstream echoes.
pub type QueryMap = BTreeMap<String, String>;

/// The pagination block the upstream API lifts into every list response.
#[derive(Debug, Clone, Serialize)]
pub struct Pagination {
    /// Total matching results, when the page states it.
    pub count: Option<i64>,
    /// Items per page.
    pub per_page: Option<i64>,
    /// Current one-based page.
    pub current_page: i64,
    /// Total pages.
    pub total_pages: i64,
    /// Link to the next page, when one exists.
    pub next: Option<String>,
    /// Link to the previous page, when one exists.
    pub previous: Option<String>,
}

impl Pagination {
    /// Builds the block from the page state and the original query.
    #[must_use]
    pub fn build(
        total: Option<i64>,
        per_page: Option<i64>,
        page: i64,
        total_pages: i64,
        path: &str,
        query: &[(String, String)],
    ) -> Self {
        Self {
            count: total,
            per_page,
            current_page: page,
            total_pages,
            next: page_link(path, query, page + 1, page < total_pages),
            previous: page_link(path, query, page - 1, page > 1),
        }
    }

    /// Serializes the block for merging into a response object.
    #[must_use]
    pub fn to_value(&self) -> Value {
        json!(self)
    }
}

/// Builds an absolute-path link with the page replaced, or `None` when the page is out of range.
#[must_use]
pub fn page_link(
    path: &str,
    query: &[(String, String)],
    page: i64,
    exists: bool,
) -> Option<String> {
    if !exists || page < 1 {
        return None;
    }
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    for (key, value) in query {
        if key != "page" {
            serializer.append_pair(key, value);
        }
    }
    serializer.append_pair("page", &page.to_string());
    Some(format!("{path}?{}", serializer.finish()))
}

#[cfg(test)]
mod tests {
    use super::Pagination;

    #[test]
    fn builds_next_and_previous_links() {
        let query = vec![
            ("query".to_owned(), "tv".to_owned()),
            ("page".to_owned(), "2".to_owned()),
        ];
        let pagination = Pagination::build(Some(120), Some(100), 2, 2, "/search", &query);
        assert_eq!(pagination.count, Some(120));
        assert_eq!(pagination.next, None);
        assert_eq!(
            pagination.previous.as_deref(),
            Some("/search?query=tv&page=1")
        );
        let ordered = vec![
            ("z".to_owned(), "a b".to_owned()),
            ("a".to_owned(), "1".to_owned()),
        ];
        let link = super::page_link("/search", &ordered, 2, true).expect("link");
        assert_eq!(link, "/search?z=a+b&a=1&page=2");
    }
}
