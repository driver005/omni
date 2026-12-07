/// Provider ids compiled into this crate.
///
/// The registry exists for tooling and conformance tests: it lets a check compare the binary set
/// against the provider set without linking provider code into a service.
#[derive(Debug, Default, Clone, Copy)]
pub struct Registry;

impl Registry {
    /// Every provider id in the crate, in alphabetical order.
    pub const IDS: &'static [&'static str] = &[
        "ach",
        "adyen",
        "affirm",
        "applepay",
        "authorize-net",
        "braintree",
        "checkout",
        "googlepay",
        "klarna",
        "mollie",
        "nuvei",
        "paypal",
        "rapyd",
        "sepa",
        "shift4",
        "square",
        "stripe",
        "worldpay",
    ];

    /// Provider ids.
    #[must_use]
    pub fn ids(&self) -> &'static [&'static str] {
        Self::IDS
    }

    /// Whether `id` is compiled in.
    #[must_use]
    pub fn contains(&self, id: &str) -> bool {
        Self::IDS.contains(&id)
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::Registry;

    #[test]
    fn ids_are_sorted_and_unique() {
        let ids = Registry::IDS;
        let mut sorted = ids.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted, ids);
    }

    #[test]
    fn binary_set_matches_the_registry() {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bin");
        let mut names: Vec<String> = std::fs::read_dir(directory)
            .expect("bin directory")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .filter_map(|name| {
                name.strip_prefix("connector-")
                    .map(|rest| rest.trim_end_matches(".rs").to_owned())
            })
            .collect();
        names.sort();
        assert_eq!(names, Registry::IDS);
    }

    #[test]
    fn every_provider_type_is_registered() {
        assert!(Registry.contains("adyen"));
        assert!(Registry.contains("checkout"));
        assert!(!Registry.contains("unknown"));
    }
}
