//! Enumerates `migrations/*.sql` so the migrator embeds them without a macro dependency.

use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("manifest dir");
    let migrations = Path::new(&manifest).join("migrations");
    println!("cargo:rerun-if-changed=migrations");

    let mut files: Vec<String> = fs::read_dir(&migrations)
        .expect("migrations directory")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".sql"))
        .collect();
    files.sort();

    let mut source = String::from("/// One embedded migration script.\npub struct MigrationSource {\n    pub version: &'static str,\n    pub sql: &'static str,\n}\n\n/// Every migration in version order.\npub static SOURCES: &[MigrationSource] = &[\n");
    for file in &files {
        let version = file.trim_end_matches(".sql");
        let path = migrations.join(file);
        source.push_str(&format!(
            "    MigrationSource {{ version: \"{version}\", sql: include_str!(\"{}\") }},\n",
            path.display()
        ));
    }
    source.push_str("];\n");

    let out = Path::new(&env::var("OUT_DIR").expect("out dir")).join("sources.rs");
    fs::write(out, source).expect("write sources");
}
