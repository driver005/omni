use errors::AppError;
use serde::{Deserialize, Serialize};

use crate::routing_context::RoutingContext;

/// Predicate deciding whether a rule applies to a routing context.
///
/// Conditions are pure and order-independent. A condition also declares the capability tags a
/// connector must advertise to serve it, which is how rules narrow the slot set before the
/// weighted split runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum RoutingCondition {
    /// Matches amounts in the inclusive `[min, max]` range, in minor units.
    AmountRange {
        /// Inclusive lower bound.
        min: i64,
        /// Inclusive upper bound.
        max: i64,
    },
    /// Matches any of the listed ISO-4217 currencies, case-insensitively.
    CurrencyIn(Vec<String>),
    /// Matches any of the listed payment methods, case-insensitively.
    MethodIn(Vec<String>),
    /// Matches any of the listed ISO-3166 countries, case-insensitively.
    CountryIn(Vec<String>),
    /// Matches issuer BINs whose digits start with `prefix`.
    IssuerBinPrefix(String),
    /// Matches every context.
    Always,
}

impl RoutingCondition {
    /// Whether `context` satisfies this condition.
    #[must_use]
    pub fn matches(&self, context: &RoutingContext) -> bool {
        match self {
            Self::AmountRange { min, max } => (*min..=*max).contains(&context.amount_minor),
            Self::CurrencyIn(currencies) => {
                Self::list_contains(currencies, context.currency.as_str())
            }
            Self::MethodIn(methods) => Self::list_contains(methods, context.method.as_str()),
            Self::CountryIn(countries) => context
                .country
                .as_deref()
                .is_some_and(|country| Self::list_contains(countries, country)),
            Self::IssuerBinPrefix(prefix) => context
                .issuer_bin_prefix
                .as_deref()
                .is_some_and(|bin| bin.starts_with(prefix.as_str())),
            Self::Always => true,
        }
    }

    /// Capability tags a connector slot must advertise to serve this condition.
    ///
    /// Amount ranges and [`RoutingCondition::Always`] impose no capability requirement and
    /// return an empty list.
    #[must_use]
    pub fn required_tags(&self) -> Vec<String> {
        match self {
            Self::AmountRange { .. } | Self::Always => Vec::new(),
            Self::CurrencyIn(values) => Self::tags("currency", values),
            Self::MethodIn(values) => Self::tags("method", values),
            Self::CountryIn(values) => Self::tags("country", values),
            Self::IssuerBinPrefix(prefix) => vec![format!("bin:{prefix}")],
        }
    }

    /// Rejects conditions that can never match or that carry empty matcher lists.
    pub fn validate(&self) -> Result<(), AppError> {
        match self {
            Self::AmountRange { min, max } if min > max => Err(AppError::Configuration(format!(
                "amount range min {min} exceeds max {max}"
            ))),
            Self::CurrencyIn(values) | Self::MethodIn(values) | Self::CountryIn(values) => {
                Self::validate_list(values)
            }
            Self::IssuerBinPrefix(prefix) if prefix.is_empty() => Err(AppError::Configuration(
                "issuer bin prefix must not be empty".to_owned(),
            )),
            Self::IssuerBinPrefix(prefix)
                if !prefix.chars().all(|character| character.is_ascii_digit()) =>
            {
                Err(AppError::Configuration(
                    "issuer bin prefix must contain digits only".to_owned(),
                ))
            }
            _ => Ok(()),
        }
    }

    fn tags(label: &str, values: &[String]) -> Vec<String> {
        values
            .iter()
            .map(|value| format!("{label}:{value}"))
            .collect()
    }

    fn list_contains(values: &[String], candidate: &str) -> bool {
        values
            .iter()
            .any(|value| value.eq_ignore_ascii_case(candidate))
    }

    fn validate_list(values: &[String]) -> Result<(), AppError> {
        if values.is_empty() {
            return Err(AppError::Configuration(
                "condition matcher list must not be empty".to_owned(),
            ));
        }
        if values.iter().any(|value| value.trim().is_empty()) {
            return Err(AppError::Configuration(
                "condition matcher list must not contain empty values".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::RoutingCondition;
    use crate::routing_context::RoutingContext;

    struct Fixtures;

    impl Fixtures {
        fn context() -> RoutingContext {
            RoutingContext {
                merchant_id: "merchant-1".to_owned(),
                amount_minor: 2500,
                currency: "usd".to_owned(),
                method: "card".to_owned(),
                country: Some("US".to_owned()),
                network: Some("visa".to_owned()),
                issuer_bin_prefix: Some("424242".to_owned()),
            }
        }
    }

    #[test]
    fn amount_range_is_inclusive() {
        let context = Fixtures::context();
        assert!(
            RoutingCondition::AmountRange {
                min: 2500,
                max: 2500
            }
            .matches(&context)
        );
        assert!(!RoutingCondition::AmountRange { min: 0, max: 2499 }.matches(&context));
    }

    #[test]
    fn currency_method_and_country_match_case_insensitively() {
        let context = Fixtures::context();
        assert!(RoutingCondition::CurrencyIn(vec!["USD".to_owned()]).matches(&context));
        assert!(RoutingCondition::MethodIn(vec!["CARD".to_owned()]).matches(&context));
        assert!(RoutingCondition::CountryIn(vec!["us".to_owned()]).matches(&context));
        assert!(!RoutingCondition::CurrencyIn(vec!["EUR".to_owned()]).matches(&context));
    }

    #[test]
    fn issuer_bin_prefix_matches_the_context_bin() {
        let context = Fixtures::context();
        assert!(RoutingCondition::IssuerBinPrefix("4242".to_owned()).matches(&context));
        assert!(!RoutingCondition::IssuerBinPrefix("5353".to_owned()).matches(&context));
    }

    #[test]
    fn always_matches_every_context() {
        assert!(RoutingCondition::Always.matches(&Fixtures::context()));
    }

    #[test]
    fn required_tags_translate_conditions() {
        assert_eq!(
            RoutingCondition::CurrencyIn(vec!["USD".to_owned()]).required_tags(),
            vec!["currency:USD".to_owned()]
        );
        assert!(RoutingCondition::Always.required_tags().is_empty());
        assert_eq!(
            RoutingCondition::IssuerBinPrefix("424242".to_owned()).required_tags(),
            vec!["bin:424242".to_owned()]
        );
    }

    #[test]
    fn invalid_conditions_are_rejected() {
        assert!(
            RoutingCondition::AmountRange { min: 10, max: 1 }
                .validate()
                .is_err()
        );
        assert!(RoutingCondition::CurrencyIn(Vec::new()).validate().is_err());
        assert!(
            RoutingCondition::IssuerBinPrefix(String::new())
                .validate()
                .is_err()
        );
        assert!(
            RoutingCondition::IssuerBinPrefix("42ab".to_owned())
                .validate()
                .is_err()
        );
        assert!(RoutingCondition::Always.validate().is_ok());
    }
}
