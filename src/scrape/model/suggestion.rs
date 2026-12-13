use serde::Serialize;

/// A category hint attached to one search suggestion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SuggestionCategory {
    /// Category id.
    pub id: String,
    /// Category name when the suggestion names it.
    pub name: Option<String>,
}

/// One autocomplete suggestion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Suggestion {
    /// Completion text.
    pub text: String,
    /// How often the phrase was searched when the page states it.
    pub search_frequency: Option<i64>,
    /// Categories the site would apply to the phrase.
    pub categories: Vec<SuggestionCategory>,
}

/// Payload of `/api/search/suggestions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Suggestions {
    /// The query that was completed.
    pub query: String,
    /// Completions, most searched first.
    pub suggestions: Vec<Suggestion>,
}
