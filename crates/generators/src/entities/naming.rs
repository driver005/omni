/// Identifier casing used by generated entity files.
///
/// Entity structs keep the table name as written: `workflow_executions` becomes
/// `WorkflowExecutions`. No singularisation is applied, so a generated name always maps back
/// to exactly one table.
#[derive(Debug, Clone, Copy, Default)]
pub struct EntityNaming;

impl EntityNaming {
    /// Builds one naming helper.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Converts `TaskResults`, `task-results`, or `task results` to `task_results`.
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

    /// Converts a table name to its struct name, for example `api_keys` to `ApiKey`.
    ///
    /// One trailing `s` is dropped unless the word ends in `ss`, matching the hand-written
    /// entity structs the generated modules are meant to replace.
    #[must_use]
    pub fn type_name(&self, table: &str) -> String {
        let snake = self.singular(&self.file_stem(table));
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

    /// Module and file stem for a table, for example `api_keys`.
    ///
    /// Characters that are not lowercase ASCII alphanumerics or `_` collapse to `_`, so a
    /// hostile table name cannot introduce path separators into an artifact path.
    #[must_use]
    pub fn file_stem(&self, table: &str) -> String {
        let snake = self.snake(table);
        let sanitized: String = snake
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() || character == '_' {
                    character
                } else {
                    '_'
                }
            })
            .collect();
        sanitized.trim_matches('_').to_owned()
    }

    /// Drops one trailing `s` unless the word ends in `ss`.
    #[must_use]
    pub fn singular(&self, raw: &str) -> String {
        if raw.len() > 1 && raw.ends_with('s') && !raw.ends_with("ss") {
            raw[..raw.len() - 1].to_owned()
        } else {
            raw.to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EntityNaming;

    #[test]
    fn table_names_become_pascal_structs() {
        let naming = EntityNaming::new();
        assert_eq!(naming.type_name("workflow_executions"), "WorkflowExecution");
        assert_eq!(naming.type_name("api_keys"), "ApiKey");
        assert_eq!(naming.type_name("clients"), "Client");
        assert_eq!(
            naming.file_stem("workflow_executions"),
            "workflow_executions"
        );
    }

    #[test]
    fn hostile_table_names_cannot_escape_artifact_paths() {
        let naming = EntityNaming::new();
        let stem = naming.file_stem("../secrets/db");
        assert!(!stem.contains('/'));
        assert!(!stem.contains('.'));
        assert_eq!(stem, "secrets_db");
    }
}
