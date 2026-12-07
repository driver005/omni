use std::collections::HashMap;

use http::HeaderMap;

/// Routing metadata attached to every dispatched request.
///
/// The router inserts this value into the request extensions before invoking the handler.
#[derive(Debug, Clone, Default)]
pub struct RequestContext {
    params: HashMap<String, String>,
    headers: HeaderMap,
    principal: Option<String>,
}

impl RequestContext {
    /// Builds a context from extracted path parameters and the incoming headers.
    #[must_use]
    pub fn new(params: HashMap<String, String>, headers: HeaderMap) -> Self {
        Self {
            params,
            headers,
            principal: None,
        }
    }

    /// Returns one extracted path parameter.
    #[must_use]
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.get(name).map(String::as_str)
    }

    /// Returns every extracted path parameter.
    #[must_use]
    pub fn params(&self) -> &HashMap<String, String> {
        &self.params
    }

    /// Returns one request header as UTF-8 text.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    /// Returns every request header.
    #[must_use]
    pub fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    /// Returns the authenticated principal id, when the transport supplied one.
    #[must_use]
    pub fn principal(&self) -> Option<&str> {
        self.principal.as_deref()
    }

    /// Sets the authenticated principal id.
    #[must_use]
    pub fn with_principal(mut self, principal: Option<String>) -> Self {
        self.principal = principal;
        self
    }
}
