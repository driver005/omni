use std::path::PathBuf;
use std::sync::Arc;

use errors::AppError;
use generators::entities::EntityGenerator;
use generators::rest::RestGenerator;
use generators::{GenerateOptions, GeneratorPipeline, SchemaAdapter};
use schema::SchemaIntrospector;

/// Reads the SQL migrations, derives the schema graph, and regenerates REST and entity
/// artifacts.
#[derive(Debug, Clone)]
pub struct GenerateCommand {
    schema_dir: PathBuf,
    output_dir: PathBuf,
    entities_output_dir: PathBuf,
}

impl Default for GenerateCommand {
    fn default() -> Self {
        Self {
            schema_dir: PathBuf::from("crates/migrations/sql"),
            output_dir: PathBuf::from("app/crates/api/src"),
            entities_output_dir: PathBuf::from("crates/entities/src/generated"),
        }
    }
}

impl GenerateCommand {
    /// Parses `--schema-dir`, `--out`, and `--entities-out` from the remaining arguments.
    #[must_use]
    pub fn parse(arguments: &[String]) -> Self {
        let mut command = Self::default();
        let mut index = 0;
        while index < arguments.len() {
            match arguments[index].as_str() {
                "--schema-dir" if index + 1 < arguments.len() => {
                    command.schema_dir = PathBuf::from(&arguments[index + 1]);
                    index += 2;
                }
                "--out" if index + 1 < arguments.len() => {
                    command.output_dir = PathBuf::from(&arguments[index + 1]);
                    index += 2;
                }
                "--entities-out" if index + 1 < arguments.len() => {
                    command.entities_output_dir = PathBuf::from(&arguments[index + 1]);
                    index += 2;
                }
                _ => index += 1,
            }
        }
        command
    }

    /// Runs the generators and returns the process exit code.
    #[must_use]
    pub fn run(&self) -> i32 {
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            eprintln!("failed to start the async runtime");
            return 1;
        };
        match runtime.block_on(self.generate()) {
            Ok(written) => {
                for path in written {
                    println!("generated {path}");
                }
                0
            }
            Err(error) => {
                eprintln!("generate failed: {error}");
                1
            }
        }
    }

    async fn generate(&self) -> Result<Vec<String>, AppError> {
        let graph = schema::MigrationIntrospector::new(&self.schema_dir)
            .introspect()
            .await?;
        let hash = graph.contract_hash();
        let view = SchemaAdapter.adapt(&graph);

        let rest_options = GenerateOptions::builder()
            .output_dir(&self.output_dir)
            .contract_hash(hash.clone())
            .crate_name("api")
            .base_path("/v1")
            .build()?;
        let entities_options = GenerateOptions::builder()
            .output_dir(&self.entities_output_dir)
            .contract_hash(hash)
            .crate_name("entities")
            .base_path("/v1")
            .build()?;

        let rest_pipeline = GeneratorPipeline::builder(rest_options)
            .with_generator(Arc::new(RestGenerator::new()))?
            .build();
        let entities_pipeline = GeneratorPipeline::builder(entities_options)
            .with_generator(Arc::new(EntityGenerator::new()))?
            .build();

        let mut written = Vec::new();
        for outcome in [
            rest_pipeline.run(&view).await?,
            entities_pipeline.run(&view).await?,
        ] {
            written.extend(
                outcome
                    .written()
                    .iter()
                    .map(|path| path.display().to_string()),
            );
        }
        Ok(written)
    }
}
