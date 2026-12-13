use serde::Serialize;

/// One node of the category tree.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct CategoryNode {
    /// Category id.
    pub id: String,
    /// Display name.
    pub name: Option<String>,
    /// URL slug when the page carries one.
    pub slug: Option<String>,
    /// Parent category id; `None` for a root.
    pub parent_id: Option<String>,
    /// Canonical category URL.
    pub link: String,
    /// Child categories.
    pub children: Vec<CategoryNode>,
}

/// Flattened category facts used by filters and vertical responses.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct CategoryCard {
    /// Category id.
    pub id: String,
    /// Display name.
    pub name: Option<String>,
    /// URL slug when known.
    pub slug: Option<String>,
    /// Parent category id.
    pub parent_id: Option<String>,
    /// Names from the root down to this category.
    pub path: Vec<String>,
}

/// Payload of `/api/categories`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct CategoryTree {
    /// Number of categories below the roots.
    pub count: usize,
    /// Root categories.
    pub categories: Vec<CategoryNode>,
}

/// One bucket of a category histogram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CategoryCount {
    /// Category id.
    pub id: String,
    /// Category name when known.
    pub name: Option<String>,
    /// Listings in the bucket.
    pub count: i64,
}
