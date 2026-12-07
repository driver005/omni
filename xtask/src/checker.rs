use std::fmt;
use std::path::{Path, PathBuf};

use syn::spanned::Spanned;

/// One style-rule violation.
#[derive(Debug, Clone)]
pub struct Violation {
    path: PathBuf,
    line: usize,
    message: String,
}

impl fmt::Display for Violation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}:{}: {}",
            self.path.display(),
            self.line,
            self.message
        )
    }
}

/// Enforces the workspace style contract on Rust sources.
#[derive(Debug, Clone)]
pub struct StyleChecker {
    root: PathBuf,
}

impl StyleChecker {
    /// Creates a checker rooted at `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Walks every Rust source and returns all violations.
    #[must_use]
    pub fn run(&self) -> Vec<Violation> {
        let mut files = Vec::new();
        self.collect(&self.root, &mut files);
        let mut violations = Vec::new();
        for path in files {
            if !self.is_exempt(&path) {
                violations.extend(self.check_file(&path));
            }
        }
        violations
    }

    fn collect(&self, directory: &Path, files: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("");
                if name == "target" || name == ".git" {
                    continue;
                }
                self.collect(&path, files);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }

    fn is_exempt(&self, path: &Path) -> bool {
        let text = path.to_string_lossy();
        text.contains("/src/generated/")
            || text.contains("/generated/")
            || text.contains("/tests/")
            || path.file_name().is_some_and(|name| name == "tests.rs")
            || path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("generated_"))
    }

    fn is_exempt_function(&self, function: &syn::ItemFn) -> bool {
        function.attrs.iter().any(|attribute| {
            let path = attribute.path();
            let name = path
                .segments
                .last()
                .map(|segment| segment.ident.to_string())
                .unwrap_or_default();
            matches!(
                name.as_str(),
                "test" | "no_mangle" | "export_root_module" | "unsafe_no_mangle"
            ) || path
                .segments
                .iter()
                .any(|segment| segment.ident == "no_mangle")
        })
    }

    fn check_file(&self, path: &Path) -> Vec<Violation> {
        let Ok(source) = std::fs::read_to_string(path) else {
            return Vec::new();
        };
        let Ok(file) = syn::parse_file(&source) else {
            return vec![Violation {
                path: path.to_path_buf(),
                line: 1,
                message: "file does not parse".to_owned(),
            }];
        };
        let mut violations = Vec::new();
        let mut impl_counts: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        let is_main = path.file_name().is_some_and(|name| name == "main.rs");

        for item in &file.items {
            match item {
                syn::Item::Fn(function) => {
                    let name = function.sig.ident.to_string();
                    if self.is_exempt_function(function) {
                        continue;
                    }
                    if name != "main" || !is_main {
                        violations.push(Violation {
                            path: path.to_path_buf(),
                            line: function.sig.ident.span().start().line,
                            message: format!("free function `{name}`: use an impl method"),
                        });
                    }
                }
                syn::Item::Impl(block) => {
                    if block.trait_.is_some() {
                        continue;
                    }
                    if let syn::Type::Path(type_path) = block.self_ty.as_ref()
                        && let Some(segment) = type_path.path.segments.last()
                    {
                        let name = segment.ident.to_string();
                        let count = impl_counts.entry(name.clone()).or_insert(0);
                        *count += 1;
                        if *count > 1 {
                            violations.push(Violation {
                                path: path.to_path_buf(),
                                line: block.span().start().line,
                                message: format!(
                                    "second inherent impl for `{name}`: merge into one block"
                                ),
                            });
                        }
                    }
                }
                _ => {}
            }
        }
        violations
    }
}
