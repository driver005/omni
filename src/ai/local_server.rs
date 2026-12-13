use std::time::Duration;

use serde::Deserialize;
use serde_json::json;

use crate::ai::analyst::PriceAnalyst;
use crate::ai::extracted_item::ExtractedItem;
use crate::ai::prompt::ExtractionPrompt;
use crate::config::AiConfig;
use crate::error::AppError;

/// Talks to any OpenAI-compatible local server (Ollama, llama.cpp, LM Studio, vLLM).
pub struct LocalServerAnalyst {
    http: reqwest::Client,
    endpoint: String,
    model: String,
    api_key: Option<String>,
}

impl LocalServerAnalyst {
    /// Builds the client and the `/chat/completions` endpoint from the AI configuration.
    ///
    /// # Errors
    ///
    /// Returns an AI error when the HTTP client cannot be built.
    pub fn new(config: &AiConfig) -> Result<Self, AppError> {
        let timeout = Duration::from_secs(config.timeout_seconds().max(1));
        let http = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|error| AppError::Ai(format!("cannot build AI client: {error}")))?;
        Ok(Self {
            http,
            endpoint: format!(
                "{}/chat/completions",
                config.base_url().trim_end_matches('/')
            ),
            model: config.model().to_owned(),
            api_key: config.api_key().map(str::to_owned),
        })
    }

    /// Sends one prompt and returns the raw assistant content.
    ///
    /// # Errors
    ///
    /// Returns an AI error for transport failures, timeouts, non-2xx statuses and envelopes
    /// without message content.
    async fn complete(&self, prompt: &str) -> Result<String, AppError> {
        let body = json!({
            "model": self.model,
            "messages": [
                { "role": "system", "content": ExtractionPrompt::system() },
                { "role": "user", "content": prompt },
            ],
            "response_format": { "type": "json_object" },
            "temperature": 0,
        });
        let mut request = self.http.post(&self.endpoint).json(&body);
        if let Some(key) = &self.api_key {
            request = request.bearer_auth(key);
        }
        let response = request
            .send()
            .await
            .map_err(|error| AppError::Ai(format!("local server request failed: {error}")))?;
        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|error| AppError::Ai(format!("cannot read server answer: {error}")))?;
        if !status.is_success() {
            let excerpt: String = text.chars().take(200).collect();
            return Err(AppError::Ai(format!(
                "local server returned {status}: {excerpt}"
            )));
        }
        let envelope: ChatEnvelope = serde_json::from_str(&text)
            .map_err(|error| AppError::Ai(format!("malformed chat envelope: {error}")))?;
        envelope.content()
    }
}

#[async_trait::async_trait]
impl PriceAnalyst for LocalServerAnalyst {
    async fn extract(&self, title: &str, description: &str) -> Result<ExtractedItem, AppError> {
        let prompt = ExtractionPrompt::new(title, description).render();
        let answer = self.complete(&prompt).await?;
        ExtractedItem::from_json(&answer)
    }
}

/// Minimal chat-completions envelope; everything else in the answer is ignored.
#[derive(Debug, Deserialize)]
struct ChatEnvelope {
    #[serde(default)]
    choices: Vec<ChatChoice>,
}

/// One completion choice.
#[derive(Debug, Default, Deserialize)]
struct ChatChoice {
    #[serde(default)]
    message: ChatMessage,
}

/// Assistant message; local servers sometimes emit `content: null`.
#[derive(Debug, Default, Deserialize)]
struct ChatMessage {
    #[serde(default)]
    content: Option<String>,
}

impl ChatEnvelope {
    /// First non-empty message content.
    fn content(&self) -> Result<String, AppError> {
        self.choices
            .first()
            .and_then(|choice| choice.message.content.as_deref())
            .map(str::trim)
            .filter(|content| !content.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| AppError::Ai("chat answer has no message content".to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::ChatEnvelope;

    #[test]
    fn envelope_reads_first_content() {
        let envelope: ChatEnvelope = serde_json::from_str(
            r#"{"choices":[{"message":{"role":"assistant","content":"{\"product_name\":\"x\"}"}}]}"#,
        )
        .expect("valid envelope");
        assert_eq!(
            envelope.content().expect("content"),
            "{\"product_name\":\"x\"}"
        );
    }

    #[test]
    fn envelope_rejects_missing_content() {
        let envelope: ChatEnvelope =
            serde_json::from_str(r#"{"choices":[{"message":{"content":null}}]}"#)
                .expect("valid envelope");
        assert!(envelope.content().is_err());
        let empty: ChatEnvelope =
            serde_json::from_str(r#"{"choices":[]}"#).expect("valid envelope");
        assert!(empty.content().is_err());
    }

    #[test]
    fn envelope_trims_content() {
        let envelope: ChatEnvelope =
            serde_json::from_str(r#"{"choices":[{"message":{"content":"  { }  "}}]}"#)
                .expect("valid envelope");
        assert_eq!(envelope.content().expect("content"), "{ }");
    }
}
