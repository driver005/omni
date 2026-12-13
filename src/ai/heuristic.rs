use std::collections::BTreeMap;

use crate::ai::analyst::PriceAnalyst;
use crate::ai::extracted_item::ExtractedItem;
use crate::error::AppError;

/// Marketing and filler words that never belong to a product name.
const NOISE_WORDS: &[&str] = &[
    "neu",
    "neuwertig",
    "nagelneu",
    "wie",
    "sehr",
    "gut",
    "top",
    "original",
    "originalverpackung",
    "ovp",
    "gebraucht",
    "defekt",
    "bastler",
    "privatverkauf",
    "verkauf",
    "abholung",
    "selbstabholung",
    "versand",
    "garantie",
    "rechnung",
    "karton",
    "zubehör",
    "zubehoer",
    "inkl",
    "inklusive",
    "angebot",
    "der",
    "die",
    "das",
    "und",
    "mit",
    "ohne",
    "für",
    "fuer",
    "von",
    "im",
    "nur",
];

/// Category detection table, most specific categories first.
const CATEGORY_KEYWORDS: &[(&str, &[&str])] = &[
    ("tv", &["fernseher", "smart tv", "oled", "qled", "uhd"]),
    (
        "laptop",
        &["laptop", "notebook", "macbook", "thinkpad", "ultrabook"],
    ),
    (
        "phone",
        &[
            "handy",
            "smartphone",
            "iphone",
            "galaxy",
            "pixel",
            "oneplus",
        ],
    ),
    (
        "console",
        &[
            "playstation",
            "ps5",
            "ps4",
            "xbox",
            "switch",
            "nintendo",
            "konsole",
        ],
    ),
    (
        "headphones",
        &[
            "kopfhörer",
            "kopfhoerer",
            "headphones",
            "airpods",
            "in-ear",
            "earbuds",
        ],
    ),
    (
        "camera",
        &["kamera", "canon", "nikon", "fujifilm", "objektiv", "dslr"],
    ),
    (
        "bike",
        &["fahrrad", "e-bike", "mtb", "rennrad", "bike", "velo"],
    ),
    (
        "furniture",
        &[
            "sofa",
            "couch",
            "schrank",
            "regal",
            "tisch",
            "stuhl",
            "bett",
            "sessel",
            "sideboard",
        ],
    ),
];

/// Measurement suffixes understood by the spec extractor.
const UNIT_WORDS: &[&str] = &[
    "gb", "tb", "mb", "zoll", "inch", "cm", "mm", "kg", "w", "watt", "hz", "mah",
];

/// Deterministic fallback that needs no model, no network and no regex.
///
/// It removes marketing noise, keeps the first brand and model tokens, maps the listing onto a
/// small category table and records the measurements it can see.
#[derive(Debug, Default, Clone, Copy)]
pub struct HeuristicAnalyst;

impl HeuristicAnalyst {
    /// Interprets a listing title and description without any model.
    #[must_use]
    pub fn analyze(&self, title: &str, description: &str) -> ExtractedItem {
        let words = cleaned_words(title);
        let name_words = name_words(&words);
        ExtractedItem {
            product_name: product_name(&name_words, title),
            category: category(title, description),
            brand: brand(&name_words),
            model: model(&name_words),
            condition: condition(title, description),
            key_specs: specs(&words),
        }
    }
}

#[async_trait::async_trait]
impl PriceAnalyst for HeuristicAnalyst {
    async fn extract(&self, title: &str, description: &str) -> Result<ExtractedItem, AppError> {
        Ok(self.analyze(title, description))
    }
}

/// Splits a title before separators and drops noise words.
fn cleaned_words(title: &str) -> Vec<String> {
    let head = title.split(['|', ',', '\n']).next().unwrap_or(title);
    tokenize(head)
        .into_iter()
        .filter(|word| !is_noise(word))
        .collect()
}

/// Unicode-aware tokenizer that keeps inner hyphens, so `WH-1000XM4` survives.
fn tokenize(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|word| {
            word.trim_matches(|character: char| !character.is_alphanumeric() && character != '-')
                .to_owned()
        })
        .filter(|word| !word.is_empty())
        .collect()
}

/// Whether a token carries no product information.
fn is_noise(word: &str) -> bool {
    let lowered = word.to_lowercase();
    NOISE_WORDS.contains(&lowered.as_str()) || lowered == "tv"
}

/// Words that may appear in the product name: no bare numbers, no measurement units.
fn name_words(words: &[String]) -> Vec<String> {
    words
        .iter()
        .filter(|word| {
            if word.chars().all(|character| character.is_ascii_digit()) {
                return false;
            }
            if UNIT_WORDS
                .iter()
                .any(|unit| unit.eq_ignore_ascii_case(word))
            {
                return false;
            }
            if let Some((_, unit)) = split_unit(word) {
                if unit_key(unit).is_some() {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect()
}

/// Brand plus model, cut at the first model-looking token.
fn product_name(name_words: &[String], title: &str) -> String {
    if name_words.is_empty() {
        return title.trim().to_owned();
    }
    let end = name_words
        .iter()
        .position(|word| looks_like_model(word))
        .map_or(3, |index| index + 1)
        .min(name_words.len())
        .min(4);
    name_words.get(..end).unwrap_or(name_words).join(" ")
}

/// First token, when it looks like a brand word.
fn brand(name_words: &[String]) -> Option<String> {
    name_words
        .first()
        .filter(|word| {
            word.chars().next().is_some_and(char::is_alphabetic) && word.chars().count() >= 2
        })
        .cloned()
}

/// First token after the brand that mixes letters and digits.
fn model(name_words: &[String]) -> Option<String> {
    name_words
        .iter()
        .skip(1)
        .find(|word| looks_like_model(word))
        .cloned()
}

/// Model tokens mix letters and digits, for example `WH-1000XM4` or `M3`.
fn looks_like_model(word: &str) -> bool {
    word.chars().any(|character| character.is_ascii_digit())
        && word.chars().any(char::is_alphabetic)
}

/// Title keywords win over description keywords, so noisy descriptions do not flip the category.
fn category(title: &str, description: &str) -> String {
    let lowered_title = title.to_lowercase();
    for (label, keywords) in CATEGORY_KEYWORDS {
        if keywords
            .iter()
            .any(|keyword| lowered_title.contains(keyword))
        {
            return (*label).to_owned();
        }
    }
    let lowered_description = description.to_lowercase();
    for (label, keywords) in CATEGORY_KEYWORDS {
        if keywords
            .iter()
            .any(|keyword| lowered_description.contains(keyword))
        {
            return (*label).to_owned();
        }
    }
    "unknown".to_owned()
}

/// Condition from explicit German keywords, defaulting to `gebraucht`.
fn condition(title: &str, description: &str) -> Option<String> {
    let tokens = tokenize(&format!(
        "{} {}",
        title.to_lowercase(),
        description.to_lowercase()
    ));
    if tokens
        .iter()
        .any(|token| token == "defekt" || token == "bastler")
    {
        return Some("defekt".to_owned());
    }
    let like_new = tokens.windows(2).any(|pair| {
        pair.first().is_some_and(|word| word == "wie")
            && pair.get(1).is_some_and(|word| word == "neu")
    }) || tokens.iter().any(|token| token == "neuwertig");
    if like_new {
        return Some("wie neu".to_owned());
    }
    if tokens
        .iter()
        .any(|token| token == "neu" || token == "nagelneu")
    {
        return Some("neu".to_owned());
    }
    Some("gebraucht".to_owned())
}

/// Measurements found in the title, keyed by normalized unit. First occurrence wins.
fn specs(words: &[String]) -> BTreeMap<String, String> {
    let mut specs = BTreeMap::new();
    for (index, word) in words.iter().enumerate() {
        if let Some((digits, unit)) = split_unit(word) {
            if let Some(key) = unit_key(unit) {
                specs
                    .entry(key.to_owned())
                    .or_insert_with(|| format!("{digits} {unit}"));
            }
            continue;
        }
        let is_number =
            word.chars().all(|character| character.is_ascii_digit()) && !word.is_empty();
        if is_number {
            if let Some(next) = words.get(index + 1) {
                if let Some(key) = unit_key(next) {
                    specs
                        .entry(key.to_owned())
                        .or_insert_with(|| format!("{word} {next}"));
                }
            }
        }
    }
    specs
}

/// Splits a glued measurement such as `16GB` into digits and unit.
fn split_unit(word: &str) -> Option<(&str, &str)> {
    let split = word.find(|character: char| !character.is_ascii_digit())?;
    if split == 0 {
        return None;
    }
    let (digits, unit) = word.split_at(split);
    if unit.is_empty() {
        None
    } else {
        Some((digits, unit))
    }
}

/// Maps a measurement suffix onto a stable key.
fn unit_key(unit: &str) -> Option<&'static str> {
    match unit.to_lowercase().as_str() {
        "gb" => Some("gb"),
        "tb" => Some("tb"),
        "mb" => Some("mb"),
        "zoll" | "inch" => Some("zoll"),
        "cm" => Some("cm"),
        "mm" => Some("mm"),
        "kg" => Some("kg"),
        "w" | "watt" => Some("leistung"),
        "hz" => Some("hz"),
        "mah" => Some("akku"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::HeuristicAnalyst;

    #[test]
    fn extracts_a_television() {
        let item = HeuristicAnalyst.analyze("Samsung UE55TU8079 55 Zoll 4K Smart TV", "Top Bild");
        assert_eq!(item.category, "tv");
        assert_eq!(item.brand.as_deref(), Some("Samsung"));
        assert_eq!(item.model.as_deref(), Some("UE55TU8079"));
        assert_eq!(item.product_name, "Samsung UE55TU8079");
        assert_eq!(
            item.key_specs.get("zoll").map(String::as_str),
            Some("55 Zoll")
        );
    }

    #[test]
    fn extracts_a_laptop_and_keeps_storage() {
        let item = HeuristicAnalyst.analyze(
            "Apple MacBook Pro 14 M3 16GB 512GB OVP wie neu",
            "Originalverpackung, wenig genutzt.",
        );
        assert_eq!(item.category, "laptop");
        assert_eq!(item.brand.as_deref(), Some("Apple"));
        assert_eq!(item.model.as_deref(), Some("M3"));
        assert_eq!(item.product_name, "Apple MacBook Pro M3");
        assert_eq!(item.key_specs.get("gb").map(String::as_str), Some("16 GB"));
        assert_eq!(item.condition.as_deref(), Some("wie neu"));
    }

    #[test]
    fn extracts_headphones_with_hyphenated_model() {
        let item =
            HeuristicAnalyst.analyze("Sony WH-1000XM4 Kopfhörer schwarz wie neu", "kaum benutzt");
        assert_eq!(item.category, "headphones");
        assert_eq!(item.product_name, "Sony WH-1000XM4");
        assert_eq!(item.model.as_deref(), Some("WH-1000XM4"));
        assert_eq!(item.condition.as_deref(), Some("wie neu"));
    }

    #[test]
    fn strips_noise_words_from_the_name() {
        let item = HeuristicAnalyst.analyze(
            "TOP ORIGINAL NEU OVP Sonos One SL Lautsprecher",
            "Wie neu, nur einmal benutzt.",
        );
        assert_eq!(item.product_name, "Sonos One SL");
        let lowered = item.product_name.to_lowercase();
        for noise in ["neu", "ovp", "original", "top"] {
            assert!(!lowered.contains(noise), "{lowered} contains {noise}");
        }
    }

    #[test]
    fn detects_remaining_categories() {
        assert_eq!(
            HeuristicAnalyst
                .analyze("Canon EOS 90D Kamera", "")
                .category,
            "camera"
        );
        assert_eq!(
            HeuristicAnalyst
                .analyze("Cube Kathmandu E-Bike 2022", "")
                .category,
            "bike"
        );
        assert_eq!(
            HeuristicAnalyst.analyze("IKEA Sofa 3-Sitzer", "").category,
            "furniture"
        );
        assert_eq!(
            HeuristicAnalyst.analyze("Apple iPhone 15 Pro", "").category,
            "phone"
        );
        assert_eq!(
            HeuristicAnalyst
                .analyze("Sony PlayStation 5 Slim", "")
                .category,
            "console"
        );
    }

    #[test]
    fn unknown_category_for_ambiguous_titles() {
        let item = HeuristicAnalyst.analyze("Sammlung alter Briefmarken", "");
        assert_eq!(item.category, "unknown");
        assert!(item.brand.is_some());
    }

    #[test]
    fn empty_title_stays_empty_and_safe() {
        let item = HeuristicAnalyst.analyze("", "");
        assert!(item.product_name.is_empty());
        assert_eq!(item.category, "unknown");
        assert_eq!(item.brand, None);
    }

    #[test]
    fn new_condition_wins_over_default() {
        let item = HeuristicAnalyst.analyze("PlayStation 5 neu versiegelt", "");
        assert_eq!(item.condition.as_deref(), Some("neu"));
    }

    #[test]
    fn defective_listing_is_flagged_as_condition() {
        let item = HeuristicAnalyst.analyze("Nintendo Switch", "Display defekt, Bastler");
        assert_eq!(item.condition.as_deref(), Some("defekt"));
    }
}
