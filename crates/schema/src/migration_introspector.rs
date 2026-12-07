use std::path::PathBuf;

use errors::AppError;
use sqlparser::ast::AlterTableOperation;
use sqlparser::ast::ColumnDef;
use sqlparser::ast::ColumnOption;
use sqlparser::ast::CreateTable;
use sqlparser::ast::DataType;
use sqlparser::ast::Expr;
use sqlparser::ast::ForeignKeyConstraint;
use sqlparser::ast::IndexColumn;
use sqlparser::ast::ObjectName;
use sqlparser::ast::ObjectNamePart;
use sqlparser::ast::Statement;
use sqlparser::ast::TableConstraint;
use sqlparser::dialect::PostgreSqlDialect;
use sqlparser::parser::Parser;

use crate::column::Column;
use crate::column_type::ColumnType;
use crate::foreign_key::ForeignKey;
use crate::schema_graph::SchemaGraph;
use crate::schema_introspector::SchemaIntrospector;
use crate::table::Table;

/// Introspects `CREATE TABLE` and `ALTER TABLE` statements in SQL migrations.
///
/// The migrations are the source of truth for code generation. Statements are parsed
/// with the PostgreSQL dialect, so multi-line `CHECK (...)` lists, `DEFAULT` expressions
/// and `ALTER TABLE` operations are understood structurally instead of being scanned
/// line by line.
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
        self.parse_document(sql).0
    }

    /// Parses columns added by `ALTER TABLE ... ADD COLUMN` statements.
    ///
    /// The returned tables carry the altered table's name and the added columns. The
    /// introspector also merges foreign keys added by `ALTER TABLE`; use
    /// [`SchemaIntrospector::introspect`] to obtain the full graph.
    #[must_use]
    pub fn parse_alters(&self, sql: &str) -> Vec<(String, Vec<Column>)> {
        self.parse_document(sql)
            .1
            .into_iter()
            .map(|table| (table.name().to_owned(), table.columns().to_vec()))
            .collect()
    }

    /// Parses one document into created tables and `ALTER TABLE` fragments.
    fn parse_document(&self, sql: &str) -> (Vec<Table>, Vec<Table>) {
        let mut tables = Vec::new();
        let mut alters = Vec::new();
        for statement in self.statements(sql) {
            match statement {
                Statement::CreateTable(create) => {
                    if let Some(table) = self.table_from_create(&create) {
                        tables.push(table);
                    }
                }
                Statement::AlterTable(alter) => alters.push(self.table_from_alter(&alter)),
                _ => {}
            }
        }
        (tables, alters)
    }

    /// Parses a whole document, returning no statements when the SQL is unsupported.
    fn statements(&self, sql: &str) -> Vec<Statement> {
        Parser::parse_sql(&PostgreSqlDialect {}, sql).unwrap_or_default()
    }

    /// Builds a table from a `CREATE TABLE` statement.
    fn table_from_create(&self, create: &CreateTable) -> Option<Table> {
        let name = self.object_name(&create.name)?;
        let mut table = Table::new(name);
        for definition in &create.columns {
            let column_name = definition.name.value.clone();
            table = table.column(self.column(definition));
            for option in &definition.options {
                if let ColumnOption::ForeignKey(constraint) = &option.option {
                    for key in self.foreign_keys(Some(&column_name), constraint) {
                        table = table.foreign_key(key);
                    }
                }
            }
        }
        for constraint in &create.constraints {
            match constraint {
                TableConstraint::PrimaryKey(primary_key) => {
                    for column_name in primary_key
                        .columns
                        .iter()
                        .filter_map(|index| self.index_identifier(index))
                    {
                        let existing = table.column_named(&column_name).cloned();
                        if let Some(existing) = existing {
                            table = table.replace_column(existing.primary_key());
                        }
                    }
                }
                TableConstraint::ForeignKey(foreign_key) => {
                    for key in self.foreign_keys(None, foreign_key) {
                        table = table.foreign_key(key);
                    }
                }
                _ => {}
            }
        }
        Some(table)
    }

    /// Builds a table fragment from one `ALTER TABLE` statement.
    fn table_from_alter(&self, alter: &sqlparser::ast::AlterTable) -> Table {
        let name = self.object_name(&alter.name).unwrap_or_default();
        let mut table = Table::new(name);
        for operation in &alter.operations {
            match operation {
                AlterTableOperation::AddColumn { column_def, .. } => {
                    table = table.column(self.column(column_def));
                }
                AlterTableOperation::AddConstraint {
                    constraint: TableConstraint::ForeignKey(foreign_key),
                    ..
                } => {
                    for key in self.foreign_keys(None, foreign_key) {
                        table = table.foreign_key(key);
                    }
                }
                _ => {}
            }
        }
        table
    }

    /// Builds one column from a column definition.
    fn column(&self, definition: &ColumnDef) -> Column {
        let primary_key = definition
            .options
            .iter()
            .any(|option| matches!(option.option, ColumnOption::PrimaryKey(_)));
        let nullable = !primary_key
            && !definition
                .options
                .iter()
                .any(|option| matches!(option.option, ColumnOption::NotNull));
        let mut column = Column::new(
            definition.name.value.clone(),
            self.column_type(&definition.data_type),
        )
        .nullable(nullable);
        if primary_key {
            column = column.primary_key();
        }
        if column.name_implies_encryption() {
            column = column.encrypted();
        }
        column
    }

    /// Maps a SQL data type onto the dialect-neutral column type.
    ///
    /// Arrays, numerics and other types without a dedicated variant fall back to text,
    /// matching the previous parser.
    fn column_type(&self, data_type: &DataType) -> ColumnType {
        match data_type {
            DataType::Uuid => ColumnType::Uuid,
            DataType::Int(_)
            | DataType::Integer(_)
            | DataType::Int4(_)
            | DataType::SmallInt(_)
            | DataType::Int2(_) => ColumnType::Integer,
            DataType::BigInt(_) | DataType::Int8(_) => ColumnType::BigInteger,
            DataType::Boolean => ColumnType::Boolean,
            DataType::Timestamp(_, _) | DataType::TimestampNtz(_) => ColumnType::TimestampTz,
            DataType::JSON | DataType::JSONB => ColumnType::Json,
            DataType::Bytea => ColumnType::Bytea,
            _ => ColumnType::Text,
        }
    }

    /// Collects foreign keys from one `FOREIGN KEY` or inline `REFERENCES` constraint.
    fn foreign_keys(
        &self,
        local_column: Option<&str>,
        constraint: &ForeignKeyConstraint,
    ) -> Vec<ForeignKey> {
        let Some(table) = self.object_name(&constraint.foreign_table) else {
            return Vec::new();
        };
        let referenced: Vec<String> = constraint
            .referred_columns
            .iter()
            .map(|ident| ident.value.clone())
            .collect();
        let locals: Vec<String> = match local_column {
            Some(column) => vec![column.to_owned()],
            None => constraint
                .columns
                .iter()
                .map(|ident| ident.value.clone())
                .collect(),
        };
        locals
            .into_iter()
            .enumerate()
            .map(|(index, column)| {
                let ref_column = referenced
                    .get(index)
                    .or_else(|| referenced.first())
                    .cloned()
                    .unwrap_or_else(|| "id".to_owned());
                ForeignKey::new(column, table.clone(), ref_column)
            })
            .collect()
    }

    /// Returns the unqualified, unquoted last part of a possibly schema-qualified name.
    fn object_name(&self, name: &ObjectName) -> Option<String> {
        name.0
            .last()
            .and_then(ObjectNamePart::as_ident)
            .map(|ident| ident.value.clone())
    }

    /// Returns the column referenced by one primary-key index entry.
    fn index_identifier(&self, index: &IndexColumn) -> Option<String> {
        self.expression_identifier(&index.column.expr)
    }

    /// Returns the identifier an expression names, if it is a plain column reference.
    fn expression_identifier(&self, expression: &Expr) -> Option<String> {
        match expression {
            Expr::Identifier(ident) => Some(ident.value.clone()),
            Expr::CompoundIdentifier(idents) => idents.last().map(|ident| ident.value.clone()),
            _ => None,
        }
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
            let (tables, added) = self.parse_document(&sql);
            for table in tables {
                graph = graph.replace_table(table);
            }
            alters.extend(added);
        }
        for alter in alters {
            let Some(table) = graph
                .tables()
                .iter()
                .find(|table| table.name() == alter.name())
                .cloned()
            else {
                continue;
            };
            let mut replaced = table;
            for column in alter.columns() {
                replaced = replaced.column(column.clone());
            }
            for key in alter.foreign_keys() {
                replaced = replaced.foreign_key(key.clone());
            }
            graph = graph.replace_table(replaced);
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

    #[test]
    fn parses_table_level_foreign_keys() {
        let sql = "CREATE TABLE refund_attempts (\n    id UUID PRIMARY KEY,\n    refund_id UUID NOT NULL,\n    FOREIGN KEY (refund_id) REFERENCES refunds (id) ON DELETE CASCADE\n);\n";
        let tables = MigrationIntrospector::new("/tmp").parse(sql);
        let keys = tables[0].foreign_keys();
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].column(), "refund_id");
        assert_eq!(keys[0].table(), "refunds");
        assert_eq!(keys[0].ref_column(), "id");
    }

    #[test]
    fn parses_alter_table_add_constraint_foreign_key() {
        let sql = "ALTER TABLE payment_attempts\n    ADD CONSTRAINT payment_attempts_connector_account_fkey\n    FOREIGN KEY (connector_account_id) REFERENCES connector_accounts (id) ON DELETE SET NULL;\n";
        let introspector = MigrationIntrospector::new("/tmp");
        let (_, alters) = introspector.parse_document(sql);
        assert_eq!(alters.len(), 1);
        assert_eq!(alters[0].name(), "payment_attempts");
        let keys = alters[0].foreign_keys();
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].column(), "connector_account_id");
        assert_eq!(keys[0].table(), "connector_accounts");
        assert_eq!(keys[0].ref_column(), "id");
    }

    #[test]
    fn unquotes_quoted_identifiers() {
        let sql = "CREATE TABLE \"order items\" (\n    \"id\" UUID PRIMARY KEY,\n    \"item name\" TEXT NOT NULL\n);\n";
        let tables = MigrationIntrospector::new("/tmp").parse(sql);
        assert_eq!(tables[0].name(), "order items");
        assert!(tables[0].column_named("id").is_some());
        assert!(tables[0].column_named("item name").is_some());
    }

    #[test]
    fn strips_schema_qualifiers() {
        let sql = "CREATE TABLE public.merchants (\n    id UUID PRIMARY KEY\n);\n";
        let tables = MigrationIntrospector::new("/tmp").parse(sql);
        assert_eq!(tables[0].name(), "merchants");
    }

    #[test]
    fn ignores_check_and_default_now_noise() {
        let sql = "CREATE TABLE notes (\n    id UUID PRIMARY KEY,\n    status TEXT NOT NULL DEFAULT 'draft'\n        CHECK (status IN ('draft', 'live')),\n    payload_ciphertext TEXT NOT NULL,\n    created_at TIMESTAMPTZ NOT NULL DEFAULT now()\n);\n";
        let tables = MigrationIntrospector::new("/tmp").parse(sql);
        assert_eq!(tables[0].columns().len(), 4);
        assert_eq!(
            tables[0]
                .column_named("created_at")
                .expect("created")
                .sql_type(),
            crate::ColumnType::TimestampTz
        );
        assert!(
            !tables[0]
                .columns()
                .iter()
                .any(|column| column.name() == "now")
        );
    }
}
