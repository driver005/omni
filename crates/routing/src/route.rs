use std::sync::Arc;

use crate::{Handler, Method};

/// One method/path pair bound to a handler.
///
/// `path` is a template such as `/v1/tasks/{id}`. Segments wrapped in braces match one path
/// segment and are exposed through [`crate::RequestContext`].
pub struct Route {
    method: Method,
    path: String,
    handler: Arc<dyn Handler>,
}

impl Route {
    /// Builds a route from its method, path template and handler.
    ///
    /// Empty paths become `/` and paths without a leading slash get one, so every backend sees
    /// the same canonical template.
    #[must_use]
    pub fn new(method: Method, path: impl Into<String>, handler: Arc<dyn Handler>) -> Self {
        let path = path.into();
        let path = if path.is_empty() {
            "/".to_owned()
        } else if path.starts_with('/') {
            path
        } else {
            format!("/{path}")
        };
        Self {
            method,
            path,
            handler,
        }
    }

    /// Method this route matches.
    #[must_use]
    pub fn method(&self) -> Method {
        self.method
    }

    /// Path template this route matches.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Shared handler bound to this route.
    #[must_use]
    pub fn handler(&self) -> &Arc<dyn Handler> {
        &self.handler
    }
}
