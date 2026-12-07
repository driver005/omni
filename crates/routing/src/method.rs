use http::Method as HttpMethod;

/// HTTP method a route can match.
///
/// The set is intentionally small: the control plane only exposes read, create, update and
/// delete routes. Requests using any other verb are reported as a method mismatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    /// `GET`
    Get,
    /// `POST`
    Post,
    /// `PATCH`
    Patch,
    /// `PUT`
    Put,
    /// `DELETE`
    Delete,
}

impl Method {
    /// Converts a [`http::Method`] into a router method, returning `None` for verbs the route
    /// table cannot represent.
    #[must_use]
    pub fn from_http(method: &HttpMethod) -> Option<Self> {
        match *method {
            HttpMethod::GET => Some(Self::Get),
            HttpMethod::POST => Some(Self::Post),
            HttpMethod::PATCH => Some(Self::Patch),
            HttpMethod::PUT => Some(Self::Put),
            HttpMethod::DELETE => Some(Self::Delete),
            _ => None,
        }
    }

    /// Renders the method as the corresponding [`http::Method`].
    #[must_use]
    pub fn as_http(&self) -> HttpMethod {
        match self {
            Self::Get => HttpMethod::GET,
            Self::Post => HttpMethod::POST,
            Self::Patch => HttpMethod::PATCH,
            Self::Put => HttpMethod::PUT,
            Self::Delete => HttpMethod::DELETE,
        }
    }

    /// Renders the method as its wire-format name, useful for `Allow` headers and route listings.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Patch => "PATCH",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
        }
    }
}
