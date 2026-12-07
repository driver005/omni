/// Minimal glob matcher used for subject, action and resource patterns.
///
/// Supports `*` (any run of characters, including none) and `?` (exactly one character).
/// Matching is case-sensitive and does not interpret escapes.
#[derive(Debug, Clone)]
pub struct Glob {
    pattern: String,
    chars: Vec<char>,
}

impl Glob {
    /// Compiles a pattern.
    #[must_use]
    pub fn new(pattern: impl Into<String>) -> Self {
        let pattern = pattern.into();
        let chars = pattern.chars().collect();
        Self { pattern, chars }
    }

    /// A pattern that matches everything.
    #[must_use]
    pub fn any() -> Self {
        Self::new("*")
    }

    /// The original pattern text.
    #[must_use]
    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    /// Tests one text value.
    #[must_use]
    pub fn matches(&self, text: &str) -> bool {
        let value: Vec<char> = text.chars().collect();
        let (mut value_index, mut pattern_index) = (0usize, 0usize);
        let mut star: Option<usize> = None;
        let mut resume_at = 0usize;

        while value_index < value.len() {
            if pattern_index < self.chars.len()
                && (self.chars[pattern_index] == '?'
                    || self.chars[pattern_index] == value[value_index])
            {
                value_index += 1;
                pattern_index += 1;
            } else if pattern_index < self.chars.len() && self.chars[pattern_index] == '*' {
                star = Some(pattern_index);
                pattern_index += 1;
                resume_at = value_index;
            } else if let Some(star_index) = star {
                pattern_index = star_index + 1;
                resume_at += 1;
                value_index = resume_at;
            } else {
                return false;
            }
        }

        while pattern_index < self.chars.len() && self.chars[pattern_index] == '*' {
            pattern_index += 1;
        }
        pattern_index == self.chars.len()
    }
}

#[cfg(test)]
mod tests {
    use super::Glob;

    #[test]
    fn literal_patterns_match_exactly() {
        let glob = Glob::new("billing:read");
        assert!(glob.matches("billing:read"));
        assert!(!glob.matches("billing:write"));
    }

    #[test]
    fn star_matches_any_run() {
        let glob = Glob::new("user:*");
        assert!(glob.matches("user:"));
        assert!(glob.matches("user:alice"));
        assert!(!glob.matches("service:alice"));
    }

    #[test]
    fn question_mark_matches_one_character() {
        let glob = Glob::new("doc-?");
        assert!(glob.matches("doc-1"));
        assert!(!glob.matches("doc-12"));
        assert!(!glob.matches("doc-"));
    }

    #[test]
    fn star_in_the_middle_backtracks() {
        let glob = Glob::new("a*b*c");
        assert!(glob.matches("axxbyyc"));
        assert!(!glob.matches("axxbyy"));
    }

    #[test]
    fn any_matches_everything() {
        assert!(Glob::any().matches(""));
        assert!(Glob::any().matches("anything"));
    }
}
