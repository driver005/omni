use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::ai::analyst::PriceAnalyst;
use crate::ai::extracted_item::ExtractedItem;
use crate::ai::prompt::ExtractionPrompt;
use crate::config::AiConfig;
use crate::error::AppError;

/// Runs a local agent CLI and reads the JSON object it prints.
///
/// The command string is split on whitespace and executed directly, without a shell, so no
/// interpolation of listing text happens. The prompt is written to stdin.
pub struct CliAnalyst {
    program: String,
    arguments: Vec<String>,
    timeout: Duration,
}

impl CliAnalyst {
    /// Splits `AI_CLI` (default `opencode run`) into program and arguments.
    #[must_use]
    pub fn new(config: &AiConfig) -> Self {
        let mut parts = config.cli_command().split_whitespace();
        Self {
            program: parts.next().unwrap_or("opencode").to_owned(),
            arguments: parts.map(str::to_owned).collect(),
            timeout: Duration::from_secs(config.timeout_seconds().max(1)),
        }
    }

    /// Runs the process once and returns its stdout.
    ///
    /// # Errors
    ///
    /// Returns an AI error when the process cannot start, times out, exits non-zero or emits
    /// non-UTF-8 output.
    async fn run(&self, prompt: &str) -> Result<String, AppError> {
        let mut child = Command::new(&self.program)
            .args(&self.arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| AppError::Ai(format!("cannot start {}: {error}", self.program)))?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(prompt.as_bytes()).await.map_err(|error| {
                AppError::Ai(format!("cannot write prompt to {}: {error}", self.program))
            })?;
        }

        let output = tokio::time::timeout(self.timeout, child.wait_with_output())
            .await
            .map_err(|_| {
                AppError::Ai(format!(
                    "{} timed out after {}s",
                    self.program,
                    self.timeout.as_secs()
                ))
            })?
            .map_err(|error| AppError::Ai(format!("{} failed: {error}", self.program)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let excerpt: String = stderr.trim().chars().take(200).collect();
            return Err(AppError::Ai(format!(
                "{} exited with {}: {excerpt}",
                self.program, output.status
            )));
        }
        String::from_utf8(output.stdout)
            .map_err(|error| AppError::Ai(format!("{} printed non-UTF-8: {error}", self.program)))
    }
}

#[async_trait::async_trait]
impl PriceAnalyst for CliAnalyst {
    async fn extract(&self, title: &str, description: &str) -> Result<ExtractedItem, AppError> {
        let prompt = ExtractionPrompt::new(title, description).render();
        let output = self.run(&prompt).await?;
        let object = first_json_object(&output)
            .ok_or_else(|| AppError::Ai("CLI output contains no JSON object".to_owned()))?;
        ExtractedItem::from_json(object)
    }
}

/// Returns the first balanced `{...}` block, ignoring braces inside JSON strings.
fn first_json_object(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let mut depth = 0_usize;
    let mut in_string = false;
    let mut escaped = false;
    for (offset, byte) in text.as_bytes().iter().enumerate().skip(start) {
        if in_string {
            if escaped {
                escaped = false;
            } else if *byte == b'\\' {
                escaped = true;
            } else if *byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return text.get(start..=offset);
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::first_json_object;
    use crate::ai::extracted_item::ExtractedItem;

    #[test]
    fn parses_json_object_between_prose_and_fences() {
        let output = "Ich habe extrahiert:\n```json\n{\"product_name\": \"Sony WH-1000XM4\", \"category\": \"headphones\"}\n```\nFertig.";
        let object = first_json_object(output).expect("object");
        let item = ExtractedItem::from_json(object).expect("valid item");
        assert_eq!(item.product_name, "Sony WH-1000XM4");
        assert_eq!(item.category, "headphones");
    }

    #[test]
    fn ignores_braces_inside_strings() {
        let output = r#"text {"product_name": "Trekking {Rad}", "category": "bike"} tail"#;
        let object = first_json_object(output).expect("object");
        assert!(object.ends_with('}'));
        let item = ExtractedItem::from_json(object).expect("valid item");
        assert_eq!(item.product_name, "Trekking {Rad}");
    }

    #[test]
    fn rejects_invalid_json_inside_a_block() {
        let output = "Ergebnis: { product_name: Sony WH-1000XM4 }";
        let object = first_json_object(output).expect("block found");
        assert!(ExtractedItem::from_json(object).is_err());
    }

    #[test]
    fn rejects_output_without_an_object() {
        assert!(first_json_object("kein JSON hier").is_none());
        assert!(first_json_object("{\"product_name\": ").is_none());
    }

    #[test]
    fn rejects_json_without_product_name() {
        let object = first_json_object(r#"{"category": "tv"}"#).expect("object");
        assert!(ExtractedItem::from_json(object).is_err());
    }
}
