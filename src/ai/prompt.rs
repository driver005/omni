/// Exact JSON schema every backend must answer with. Kept in one place so the prompt and the
/// parser cannot drift apart.
pub(crate) const EXTRACTION_SCHEMA: &str = r#"{
  "product_name": "Marke Modell",
  "category": "tv | laptop | phone | console | headphones | camera | bike | furniture | unknown",
  "brand": "Marke oder null",
  "model": "Modell oder null",
  "condition": "neu | wie neu | gebraucht | defekt oder null",
  "key_specs": { "zoll": "55 Zoll" }
}"#;

/// German-aware extraction prompt for a local chat model.
pub(crate) struct ExtractionPrompt<'a> {
    title: &'a str,
    description: &'a str,
}

impl<'a> ExtractionPrompt<'a> {
    /// Binds one listing.
    pub(crate) fn new(title: &'a str, description: &'a str) -> Self {
        Self { title, description }
    }

    /// System message that forbids prose.
    pub(crate) fn system() -> &'static str {
        "Du bist ein präzises Extraktionssystem für deutsche Kleinanzeigen. \
         Antworte ausschließlich mit einem JSON-Objekt, ohne Prosa und ohne Markdown."
    }

    /// User message with schema, rules and the listing text.
    pub(crate) fn render(&self) -> String {
        format!(
            "Extrahiere das Produkt aus dieser Anzeige.\n\n\
             Antworte nur mit JSON in exakt diesem Schema:\n\
             {schema}\n\n\
             Regeln:\n\
             - product_name enthält nur Marke und Modell, keine Werbewörter \
             (neu, original, OVP, top, wie neu, Angebot, Garantie).\n\
             - category ist genau einer der erlaubten Werte.\n\
             - brand, model und condition sind null, wenn die Anzeige sie nicht nennt.\n\
             - key_specs enthält nur technische Angaben aus Titel oder Beschreibung.\n\
             - Keine Erklärungen, keine Einleitung, kein Codeblock.\n\n\
             Titel: {title}\n\
             Beschreibung: {description}",
            schema = EXTRACTION_SCHEMA,
            title = self.title,
            description = self.description
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{ExtractionPrompt, EXTRACTION_SCHEMA};

    #[test]
    fn prompt_carries_schema_and_listing() {
        let prompt = ExtractionPrompt::new("Sony WH-1000XM4", "wie neu").render();
        assert!(prompt.contains(EXTRACTION_SCHEMA));
        assert!(prompt.contains("Titel: Sony WH-1000XM4"));
        assert!(prompt.contains("Beschreibung: wie neu"));
        assert!(prompt.contains("Antworte nur mit JSON"));
    }

    #[test]
    fn system_message_demands_json_only() {
        assert!(ExtractionPrompt::system().contains("JSON"));
        assert!(ExtractionPrompt::system().contains("ohne Prosa"));
    }
}
