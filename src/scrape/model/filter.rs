use serde::Serialize;

use super::category::CategoryCard;

/// One selectable value of a category filter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilterOption {
    /// Token the upstream search accepts.
    pub value: String,
    /// Display label.
    pub label: Option<String>,
}

/// One filter a category supports.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FilterDefinition {
    /// Upstream attribute key such as `autos.marke`.
    pub key: String,
    /// Display label.
    pub name: Option<String>,
    /// `choice`, `number`, `boolean`, `date` or `text`.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// Whether the filter can be sent in a search.
    pub is_searchable: bool,
    /// Whether the filter takes a min/max pair.
    pub is_range: bool,
    /// Whether several options can be selected.
    pub is_multi_select: bool,
    /// Unit such as `km` or `PS`.
    pub unit: Option<String>,
    /// Lower bound of a numeric range.
    pub min: Option<f64>,
    /// Upper bound of a numeric range.
    pub max: Option<f64>,
    /// Group label such as `Fahrzeug`.
    pub group: Option<String>,
    /// Key this filter depends on.
    pub depends_on: Option<String>,
    /// Key of the dependent child filter.
    pub child_filter: Option<String>,
    /// Selectable values.
    pub options: Vec<FilterOption>,
    /// Values the site suggests.
    pub suggested_values: Vec<String>,
}

/// Payload of `/api/categories/{id}/filters`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CategoryFilters {
    /// The category the filters belong to.
    pub category: Option<CategoryCard>,
    /// Number of filters.
    pub count: usize,
    /// Filter definitions in display order.
    pub filters: Vec<FilterDefinition>,
}
