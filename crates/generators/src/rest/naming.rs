/// Identifier casing helpers. Naive English singularisation is deliberate: table names are
/// controlled by the schema, not by user input.
#[derive(Debug, Clone, Copy, Default)]
pub struct Naming;

impl Naming {
    /// Builds one naming helper.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Converts `task_results` or `task-results` to `task_results`.
    #[must_use]
    pub fn snake(&self, raw: &str) -> String {
        let mut out = String::with_capacity(raw.len() + 4);
        let mut previous_is_lower = false;
        for character in raw.chars() {
            if character == '-' || character == ' ' {
                if !out.ends_with('_') && !out.is_empty() {
                    out.push('_');
                }
                previous_is_lower = false;
                continue;
            }
            if character.is_ascii_uppercase() {
                if previous_is_lower && !out.ends_with('_') && !out.is_empty() {
                    out.push('_');
                }
                out.push(character.to_ascii_lowercase());
                previous_is_lower = false;
                continue;
            }
            out.push(character);
            previous_is_lower = character.is_ascii_lowercase() || character.is_ascii_digit();
        }
        out.trim_matches('_').to_owned()
    }

    /// Converts `task_results` to `TaskResults`.
    #[must_use]
    pub fn pascal(&self, raw: &str) -> String {
        let snake = self.snake(raw);
        let mut out = String::with_capacity(snake.len());
        for segment in snake.split('_') {
            let mut characters = segment.chars();
            if let Some(first) = characters.next() {
                out.push(first.to_ascii_uppercase());
                out.push_str(characters.as_str());
            }
        }
        out
    }

    /// Drops one trailing `s` unless the word ends in `ss`.
    #[must_use]
    pub fn singular(&self, raw: &str) -> String {
        let snake = self.snake(raw);
        if snake.len() > 1 && snake.ends_with('s') && !snake.ends_with("ss") {
            snake[..snake.len() - 1].to_owned()
        } else {
            snake
        }
    }

    /// Row type name for a table, for example `Note`.
    #[must_use]
    pub fn type_name(&self, table: &str) -> String {
        self.pascal(&self.singular(table))
    }

    /// Create payload type name, for example `NoteCreate`.
    #[must_use]
    pub fn create_type_name(&self, table: &str) -> String {
        format!("{}Create", self.type_name(table))
    }

    /// Patch payload type name, for example `NotePatch`.
    #[must_use]
    pub fn patch_type_name(&self, table: &str) -> String {
        format!("{}Patch", self.type_name(table))
    }

    /// Collection method suffix, for example `notes` from `notes`.
    #[must_use]
    pub fn collection(&self, table: &str) -> String {
        self.snake(table)
    }

    /// Item method suffix, for example `note` from `notes`.
    #[must_use]
    pub fn item(&self, table: &str) -> String {
        self.singular(table)
    }

    /// Rust method name for a verb and table, for example `list_notes`.
    #[must_use]
    pub fn method(&self, verb: &str, table: &str) -> String {
        format!("{verb}_{}", self.collection(table))
    }

    /// Rust item method name for a verb and table, for example `get_note`.
    #[must_use]
    pub fn item_method(&self, verb: &str, table: &str) -> String {
        format!("{verb}_{}", self.item(table))
    }
}
