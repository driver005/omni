//! Presentation helpers shared by the suite pages.

use chrono::{DateTime, Datelike, Utc};

/// Formats integer cents as a German price string.
#[must_use]
pub fn price(cents: Option<i64>) -> String {
    match cents {
        None => "—".to_owned(),
        Some(0) => "Zu verschenken".to_owned(),
        Some(value) => {
            let euros = value / 100;
            let rest = value % 100;
            format!("{euros}.{rest:02} €")
        }
    }
}

/// `2026-12-14T09:12:33Z` -> `14. Dez. 2026`.
#[must_use]
pub fn date(iso: &str) -> String {
    let Ok(parsed) = DateTime::parse_from_rfc3339(iso) else {
        return iso.chars().take(10).collect();
    };
    let months = [
        "Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.", "Nov.",
        "Dez.",
    ];
    let month = months
        .get(parsed.month0() as usize)
        .copied()
        .unwrap_or_default();
    format!("{} {} {}", parsed.day(), month, parsed.year())
}

/// Relative German age, falling back to the date for old rows.
#[must_use]
pub fn ago(iso: &str) -> String {
    let Ok(parsed) = DateTime::parse_from_rfc3339(iso) else {
        return date(iso);
    };
    let delta = Utc::now().signed_duration_since(parsed.with_timezone(&Utc));
    let minutes = delta.num_minutes();
    if minutes < 1 {
        "gerade eben".to_owned()
    } else if minutes < 60 {
        format!("vor {minutes} Min.")
    } else if delta.num_hours() < 24 {
        format!("vor {} Std.", delta.num_hours())
    } else if delta.num_days() < 7 {
        format!("vor {} Tagen", delta.num_days())
    } else {
        date(iso)
    }
}

/// `12.345` with German thousands separators.
#[must_use]
pub fn count(value: i64) -> String {
    let digits = value.abs().to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    if value < 0 {
        format!("-{out}")
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{ago, count, date, price};

    #[test]
    fn formats_cents() {
        assert_eq!(price(Some(123_450)), "1234.50 €");
        assert_eq!(price(Some(0)), "Zu verschenken");
        assert_eq!(price(None), "—");
    }

    #[test]
    fn formats_dates_and_counts() {
        assert_eq!(date("2026-12-14T09:12:33+00:00"), "14 Dez. 2026");
        assert_eq!(count(1_284), "1.284");
        assert_eq!(count(42), "42");
        assert!(
            ago("2026-12-14T09:12:33Z").contains("2026")
                || ago("2026-12-14T09:12:33Z").contains("vor")
        );
    }
}
