use std::collections::BTreeMap;

/// Parses query-string parameters into a lookup map.
#[derive(Debug, Default, Clone, Copy)]
pub struct QueryParams;

impl QueryParams {
    /// Extracts every parameter as a map.
    #[must_use]
    pub fn all(&self, request: &http::Request<bytes::Bytes>) -> BTreeMap<String, String> {
        let Some(query) = request.uri().query() else {
            return BTreeMap::new();
        };
        let mut params = BTreeMap::new();
        for pair in query.split('&') {
            let mut parts = pair.splitn(2, '=');
            let key = parts.next().unwrap_or_default();
            let value = parts.next().unwrap_or_default();
            params.insert(key.to_owned(), value.to_owned());
        }
        params
    }

    /// Extracts one parameter, returning `None` when absent.
    #[must_use]
    pub fn get(&self, request: &http::Request<bytes::Bytes>, name: &str) -> Option<String> {
        let query = request.uri().query()?;
        let mut params = BTreeMap::new();
        for pair in query.split('&') {
            let mut parts = pair.splitn(2, '=');
            let key = parts.next().unwrap_or_default();
            let value = parts.next().unwrap_or_default();
            params.insert(key.to_owned(), value.to_owned());
        }
        params.get(name).cloned()
    }
}
