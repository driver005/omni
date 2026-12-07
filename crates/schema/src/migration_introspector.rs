use std::path::PathBuf;

use errors::AppError;

use crate::column::Column;
use crate::column_type::ColumnType;
use crate::foreign_key::ForeignKey;
use crate::schema_graph::SchemaGraph;
use crate::schema_introspector::SchemaIntrospector;
use crate::table::Table;

/// Introspects `CREATE TABLE` statements in a directory of SQL migrations.
///
/// The migrations are the source of truth for code generation, so this parser works on
/// whole statements rather than lines: a column definition may span several lines, and a
/// multi-line `CHECK (...)` constraint is skipped instead of being mistaken for a column.
#[derive(Debug, Clone)]
pub struct MigrationIntrospector {
    directory: PathBuf,
}

impl MigrationIntrospector {
    /// Creates an introspector rooted at `directory`.
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    /// Parses tables out of one SQL document.
    #[must_use]
    pub fn parse(&self, sql: &str) -> Vec<Table> {
        let mut tables = Vec::new();
        let mut current: Option<TableDraft> = None;

        for raw_line in sql.lines() {
            let line = raw_line.trim();
            if current.is_none() {
                if let Some(rest) = line.strip_prefix("CREATE TABLE ") {
                    let name = rest
                        .split(['(', ' '])
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .to_owned();
                    let mut draft = TableDraft::new(name);
                    let after_paren = rest.split_once('(').map_or("", |(_, tail)| tail);
                    draft.push(after_paren);
                    current = Some(draft);
                }
                continue;
            }

            let Some(draft) = current.as_mut() else {
                continue;
            };
            if line.starts_with("--") {
                continue;
            }
            draft.push(line);
            if draft.is_complete() {
                let draft = current.take().expect("present");
                tables.push(self.finish_table(draft));
            }
        }

        tables
    }

    /// Parses `ALTER TABLE ... ADD COLUMN` statements.
    #[must_use]
    pub fn parse_alters(&self, sql: &str) -> Vec<(String, Vec<Column>)> {
        let mut alters: Vec<(String, Vec<Column>)> = Vec::new();
        let mut current: Option<(String, Vec<Column>)> = None;

        for raw_line in sql.lines() {
            let line = raw_line.trim();
            if line.starts_with("--") {
                continue;
            }
            if let Some(rest) = line.strip_prefix("ALTER TABLE ") {
                let name = rest
                    .split_whitespace()
                    .next()
                    .unwrap_or_default()
                    .trim_end_matches(';')
                    .to_owned();
                current = Some((name, Vec::new()));
                continue;
            }
            let Some((_, columns)) = current.as_mut() else {
                continue;
            };
            if let Some(add) = line.strip_prefix("ADD COLUMN ") {
                let cleaned = add.trim_end_matches([';', ',']).trim();
                if let Some(column) = self.parse_column(cleaned) {
                    columns.push(column);
                }
            }
            if line.ends_with(';') {
                let (name, columns) = current.take().expect("present");
                alters.push((name, columns));
            }
        }
        if let Some(alter) = current {
            alters.push(alter);
        }
        alters
    }

    fn finish_table(&self, mut draft: TableDraft) -> Table {
        let name = draft.name.clone();
        let primary_keys = draft.fragments();
        let mut table = Table::new(name);
        for fragment in primary_keys {
            let Some(column) = self.parse_column(&fragment) else {
                continue;
            };
            let local = column.name().to_owned();
            table = table.column(column);
            if let Some((referenced_table, referenced_column)) = self.references(&fragment) {
                table =
                    table.foreign_key(ForeignKey::new(local, referenced_table, referenced_column));
            }
        }
        for name in draft.primary_keys.clone() {
            if let Some(column) = table.column_named(&name) {
                let column = column.clone().primary_key();
                table = table.replace_column(column);
            }
        }
        table
    }

    fn parse_column(&self, fragment: &str) -> Option<Column> {
        let upper = fragment.to_uppercase();
        if upper.starts_with("PRIMARY KEY")
            || upper.starts_with("UNIQUE")
            || upper.starts_with("CONSTRAINT")
            || upper.starts_with("FOREIGN KEY")
            || upper.starts_with("CHECK")
            || upper.starts_with("EXCLUDE")
        {
            return None;
        }
        let normalized = fragment.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut parts = normalized.split_whitespace();
        let name = parts.next()?.trim_matches('"').to_owned();
        let sql_type = parts.next()?.to_owned();
        if name.is_empty() || sql_type.is_empty() {
            return None;
        }
        let primary_key = upper.contains("PRIMARY KEY");
        let nullable = !upper.contains("NOT NULL") && !primary_key;
        let mut column = Column::new(name.clone(), self.map_type(&sql_type)).nullable(nullable);
        if primary_key {
            column = column.primary_key();
        }
        if name.ends_with("_ciphertext") || name == "ciphertext" {
            column = column.encrypted();
        }
        Some(column)
    }

    fn references(&self, fragment: &str) -> Option<(String, String)> {
        let upper = fragment.to_uppercase();
        let position = upper.find("REFERENCES ")?;
        let rest = &fragment[position + "REFERENCES ".len()..];
        let mut parts = rest.split_whitespace();
        let table = parts.next()?.trim_matches('(').trim_end_matches(',');
        if table.is_empty() {
            return None;
        }
        let referenced = rest
            .find('(')
            .and_then(|start| {
                rest[start + 1..]
                    .find(')')
                    .map(|end| &rest[start + 1..start + 1 + end])
            })
            .unwrap_or("id");
        Some((table.to_owned(), referenced.trim().to_owned()))
    }

    fn map_type(&self, sql_type: &str) -> ColumnType {
        match sql_type.to_uppercase().as_str() {
            "UUID" => ColumnType::Uuid,
            "INTEGER" | "INT" | "INT4" | "SMALLINT" | "INT2" => ColumnType::Integer,
            "BIGINT" | "INT8" => ColumnType::BigInteger,
            "BOOLEAN" | "BOOL" => ColumnType::Boolean,
            "TIMESTAMPTZ" | "TIMESTAMP" => ColumnType::TimestampTz,
            "JSON" | "JSONB" => ColumnType::Json,
            "BYTEA" => ColumnType::Bytea,
            _ => ColumnType::Text,
        }
    }
}

#[derive(Debug)]
struct TableDraft {
    name: String,
    body: String,
    depth: i32,
    primary_keys: Vec<String>,
}

impl TableDraft {
    fn new(name: String) -> Self {
        Self {
            name,
            body: String::new(),
            depth: 1,
            primary_keys: Vec::new(),
        }
    }

    fn push(&mut self, text: &str) {
        if self.body.is_empty() {
            self.body.push_str(text.trim());
        } else {
            self.body.push(' ');
            self.body.push_str(text.trim());
        }
        self.depth += text.matches('(').count() as i32;
        self.depth -= text.matches(')').count() as i32;
    }

    fn is_complete(&self) -> bool {
        self.depth <= 0
    }

    fn fragments(&mut self) -> Vec<String> {
        let body = self.body.trim();
        let body = body.strip_prefix('(').unwrap_or(body);
        let body = body.rsplit_once(')').map_or(body, |(head, _)| head);
        let mut fragments = Vec::new();
        let mut current = String::new();
        let mut depth = 0_i32;
        let mut quote = false;
        for character in body.chars() {
            match character {
                '\'' => {
                    quote = !quote;
                    current.push(character);
                }
                '(' if !quote => {
                    depth += 1;
                    current.push(character);
                }
                ')' if !quote => {
                    depth -= 1;
                    current.push(character);
                }
                ',' if !quote && depth == 0 => {
                    fragments.push(current.trim().to_owned());
                    current.clear();
                }
                _ => current.push(character),
            }
        }
        if !current.trim().is_empty() {
            fragments.push(current.trim().to_owned());
        }
        for fragment in &fragments {
            let upper = fragment.to_uppercase();
            if upper.starts_with("PRIMARY KEY") {
                let inner = fragment
                    .trim_start_matches("PRIMARY KEY")
                    .trim()
                    .trim_start_matches('(')
                    .trim_end_matches(')')
                    .to_owned();
                self.primary_keys
                    .extend(inner.split(',').map(|part| part.trim().to_owned()));
            }
        }
        fragments
    }
}

#[async_trait::async_trait]
impl SchemaIntrospector for MigrationIntrospector {
    async fn introspect(&self) -> Result<SchemaGraph, AppError> {
        let mut paths: Vec<PathBuf> = std::fs::read_dir(&self.directory)
            .map_err(|error| {
                AppError::Configuration(format!("{}: {error}", self.directory.display()))
            })?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "sql"))
            .collect();
        paths.sort();
        let mut graph = SchemaGraph::new();
        let mut alters = Vec::new();
        for path in paths {
            let sql = std::fs::read_to_string(&path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            for table in self.parse(&sql) {
                graph = graph.replace_table(table);
            }
            alters.extend(self.parse_alters(&sql));
        }
        for (name, columns) in alters {
            if let Some(table) = graph
                .tables()
                .iter()
                .find(|table| table.name() == name)
                .cloned()
            {
                let mut replaced = table;
                for column in columns {
                    replaced = replaced.column(column);
                }
                graph = graph.replace_table(replaced);
            }
        }
        Ok(graph.normalized())
    }
}

#[cfg(test)]
mod tests {
    use super::MigrationIntrospector;

    const SQL: &str = "\
CREATE TABLE notes (
    id          UUID        PRIMARY KEY,
    title       TEXT        NOT NULL,
    status      TEXT        NOT NULL DEFAULT 'draft'
                            CHECK (status IN ('draft', 'live')),
    payload_ciphertext TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
";

    #[test]
    fn parses_tables_and_columns_across_lines() {
        let introspector = MigrationIntrospector::new("/tmp");
        let tables = introspector.parse(SQL);
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].name(), "notes");
        assert_eq!(tables[0].columns().len(), 5);
        assert!(
            tables[0]
                .column_named("id")
                .is_some_and(|c| c.is_primary_key())
        );
        assert!(
            tables[0]
                .column_named("payload_ciphertext")
                .is_some_and(|c| c.is_encrypted())
        );
        assert!(tables[0].column_named("status").is_some());
        assert!(
            !tables[0]
                .column_named("status")
                .expect("status")
                .is_nullable()
        );
    }

    #[test]
    fn ignores_multiline_check_lists() {
        let introspector = MigrationIntrospector::new("/tmp");
        let tables = introspector.parse(SQL);
        assert_eq!(tables[0].columns().len(), 5);
        assert!(!tables[0].columns().iter().any(|c| c.name() == "'live'"));
    }

    #[test]
    fn parses_table_level_primary_key() {
        let sql = "CREATE TABLE edges (\n    a UUID NOT NULL,\n    b UUID NOT NULL,\n    PRIMARY KEY (a, b)\n);\n";
        let tables = MigrationIntrospector::new("/tmp").parse(sql);
        assert!(
            tables[0]
                .column_named("a")
                .is_some_and(|c| c.is_primary_key())
        );
        assert!(
            tables[0]
                .column_named("b")
                .is_some_and(|c| c.is_primary_key())
        );
    }
    #[test]
    fn parses_alter_table_add_columns() {
        let sql = "ALTER TABLE notes\n    ADD COLUMN branch_index INTEGER,\n    ADD COLUMN result_key_id TEXT NOT NULL DEFAULT '';\n";
        let introspector = MigrationIntrospector::new("/tmp");
        let alters = introspector.parse_alters(sql);
        assert_eq!(alters.len(), 1);
        assert_eq!(alters[0].0, "notes");
        assert_eq!(alters[0].1.len(), 2);
        assert!(
            alters[0]
                .1
                .iter()
                .any(|column| column.name() == "result_key_id")
        );
    }
    #[test]
    fn parses_foreign_keys() {
        let sql = "CREATE TABLE refunds (\n    id UUID PRIMARY KEY,\n    payment_id UUID NOT NULL REFERENCES payment_intents (id) ON DELETE CASCADE\n);\n";
        let tables = MigrationIntrospector::new("/tmp").parse(sql);
        let keys = tables[0].foreign_keys();
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].column(), "payment_id");
        assert_eq!(keys[0].table(), "payment_intents");
        assert_eq!(keys[0].ref_column(), "id");
    }
}
