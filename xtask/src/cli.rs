use std::path::PathBuf;

use crate::checker::StyleChecker;
use crate::generate::GenerateCommand;

/// Command-line entry point for `cargo xtask`.
#[derive(Debug, Default, Clone)]
pub struct Cli;

impl Cli {
    /// Runs the requested command and returns the process exit code.
    pub fn run(&self) -> i32 {
        let mut arguments = std::env::args().skip(1);
        match arguments.next().as_deref() {
            Some("check-style") => {
                let root = arguments
                    .next()
                    .map_or_else(|| PathBuf::from("."), PathBuf::from);
                let violations = StyleChecker::new(root).run();
                for violation in &violations {
                    eprintln!("{violation}");
                }
                i32::from(!violations.is_empty())
            }
            Some("generate") => {
                let rest: Vec<String> = arguments.collect();
                GenerateCommand::parse(&rest).run()
            }
            _ => {
                eprintln!("usage: cargo xtask <check-style|generate>");
                2
            }
        }
    }
}
