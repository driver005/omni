use std::collections::{HashMap, VecDeque};

use crate::ai::extracted_item::ExtractedItem;

/// Insertion-ordered, bounded cache for extraction results.
///
/// The oldest entry is evicted once the limit is reached, so a long-running process cannot grow
/// without bound.
pub(crate) struct ExtractionCache {
    entries: HashMap<String, ExtractedItem>,
    order: VecDeque<String>,
    limit: usize,
}

impl ExtractionCache {
    /// Entries kept per process.
    pub(crate) const LIMIT: usize = 10_000;

    /// Builds a cache with an explicit bound.
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            entries: HashMap::new(),
            order: VecDeque::new(),
            limit,
        }
    }

    /// Returns a copy of the cached extraction, when present.
    pub(crate) fn get(&self, key: &str) -> Option<ExtractedItem> {
        self.entries.get(key).cloned()
    }

    /// Stores one extraction, evicting the oldest entry when the bound is reached.
    pub(crate) fn insert(&mut self, key: String, item: ExtractedItem) {
        if self.limit == 0 {
            return;
        }
        if !self.entries.contains_key(&key) {
            while self.entries.len() >= self.limit {
                let Some(oldest) = self.order.pop_front() else {
                    break;
                };
                self.entries.remove(&oldest);
            }
            self.order.push_back(key.clone());
        }
        self.entries.insert(key, item);
    }

    /// Current entry count.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::ExtractionCache;
    use crate::ai::extracted_item::ExtractedItem;

    fn item(name: &str) -> ExtractedItem {
        ExtractedItem {
            product_name: name.to_owned(),
            ..ExtractedItem::default()
        }
    }

    #[test]
    fn stores_and_returns_items() {
        let mut cache = ExtractionCache::new(2);
        cache.insert("a".to_owned(), item("Sony"));
        assert_eq!(
            cache.get("a").map(|entry| entry.product_name),
            Some("Sony".to_owned())
        );
        assert!(cache.get("missing").is_none());
    }

    #[test]
    fn evicts_the_oldest_entry() {
        let mut cache = ExtractionCache::new(2);
        cache.insert("a".to_owned(), item("a"));
        cache.insert("b".to_owned(), item("b"));
        cache.insert("c".to_owned(), item("c"));
        assert_eq!(cache.len(), 2);
        assert!(cache.get("a").is_none());
        assert!(cache.get("c").is_some());
    }

    #[test]
    fn rewriting_a_key_updates_its_value() {
        let mut cache = ExtractionCache::new(2);
        cache.insert("a".to_owned(), item("first"));
        cache.insert("a".to_owned(), item("second"));
        assert_eq!(cache.len(), 1);
        assert_eq!(
            cache.get("a").map(|entry| entry.product_name),
            Some("second".to_owned())
        );
    }

    #[test]
    fn rewriting_does_not_refresh_insertion_order() {
        let mut cache = ExtractionCache::new(2);
        cache.insert("a".to_owned(), item("first"));
        cache.insert("b".to_owned(), item("b"));
        cache.insert("a".to_owned(), item("second"));
        cache.insert("c".to_owned(), item("c"));
        assert!(cache.get("a").is_none());
        assert!(cache.get("c").is_some());
    }

    #[test]
    fn zero_limit_disables_storage() {
        let mut cache = ExtractionCache::new(0);
        cache.insert("a".to_owned(), item("a"));
        assert_eq!(cache.len(), 0);
    }
}
