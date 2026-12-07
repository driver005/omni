//! Test-only fixtures: schema graph, temporary output directory, and a tiny executor.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use async_trait::async_trait;
use contracts::ContractHash;
use errors::AppError;

use crate::artifact::Artifact;
use crate::artifact_set::ArtifactSet;
use crate::column_type::ColumnType;
use crate::generate_options::GenerateOptions;
use crate::generator::Generator;
use crate::schema_column::SchemaColumn;
use crate::schema_foreign_key::SchemaForeignKey;
use crate::schema_graph::SchemaGraph;
use crate::schema_table::SchemaTable;

/// Builders for the shared test schema.
#[derive(Debug, Clone, Copy)]
pub struct Fixtures;

impl Fixtures {
    /// Graph with one `notes` table whose `payload_ciphertext` column is encrypted.
    #[must_use]
    pub fn notes_graph() -> SchemaGraph {
        SchemaGraph::new().with_table(
            SchemaTable::new("notes")
                .with_column(SchemaColumn::new("id", ColumnType::Text).with_primary_key(true))
                .with_column(SchemaColumn::new("title", ColumnType::Text).with_nullable(true))
                .with_column(SchemaColumn::new("score", ColumnType::Integer))
                .with_column(
                    SchemaColumn::new("payload_ciphertext", ColumnType::Text).with_encrypted(true),
                )
                .with_column(SchemaColumn::new("task_type", ColumnType::Text))
                .with_column(SchemaColumn::new("status", ColumnType::Text))
                .with_column(
                    SchemaColumn::new("lease_until", ColumnType::Timestamp).with_nullable(true),
                )
                .with_column(SchemaColumn::new("created_at", ColumnType::Timestamp))
                .with_column(SchemaColumn::new("updated_at", ColumnType::Timestamp))
                .with_foreign_key(SchemaForeignKey::new("title", "titles", "id")),
        )
    }

    /// Options pointing at `output_dir` with a fixed contract hash.
    #[must_use]
    pub fn options(output_dir: &Path) -> GenerateOptions {
        GenerateOptions::builder()
            .output_dir(output_dir)
            .contract_hash(ContractHash::parse("deadbeefcafe"))
            .crate_name("notes-api")
            .base_path("/v1")
            .build()
            .expect("fixture options are valid")
    }
}

/// A generator that returns pre-built artifacts, used to test pipeline behaviour.
pub struct FakeGenerator {
    name: String,
    artifacts: ArtifactSet,
}

impl FakeGenerator {
    /// Builds a fake generator from an artifact list.
    #[must_use]
    pub fn new(name: impl Into<String>, artifacts: Vec<Artifact>) -> Self {
        Self {
            name: name.into(),
            artifacts: ArtifactSet::new(artifacts),
        }
    }
}

#[async_trait]
impl Generator for FakeGenerator {
    fn name(&self) -> &str {
        &self.name
    }

    async fn generate(
        &self,
        _graph: &SchemaGraph,
        _options: &GenerateOptions,
    ) -> Result<ArtifactSet, AppError> {
        Ok(self.artifacts.clone())
    }
}

/// Temporary directory removed on drop.
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// Creates a unique directory under `/tmp/opencode`.
    #[must_use]
    pub fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let path = PathBuf::from("/tmp/opencode").join(format!(
            "generators-test-{}-{nanos}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("test directory is creatable");
        Self { path }
    }

    /// Directory path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// Blocking executor for the async generator trait in unit tests.
pub struct BlockOn;

impl BlockOn {
    /// Runs a future to completion.
    pub fn run<F: Future>(&self, future: F) -> F::Output {
        let waker = Waker::from(Arc::new(BlockOn));
        let mut context = Context::from_waker(&waker);
        let mut future = std::pin::pin!(future);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(output) => return output,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }
}

impl Wake for BlockOn {
    fn wake(self: Arc<Self>) {}
}
