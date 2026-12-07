use crate::Method;

/// Public description of a mounted route, used to generate OpenAPI documents without exposing
/// handlers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteMeta {
    method: Method,
    path: String,
}

impl RouteMeta {
    /// Builds route metadata from a method and path template.
    #[must_use]
    pub fn new(method: Method, path: impl Into<String>) -> Self {
        Self {
            method,
            path: path.into(),
        }
    }

    /// Method the route matches.
    #[must_use]
    pub fn method(&self) -> Method {
        self.method
    }

    /// Path template the route matches.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }
}
