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

#[cfg(test)]
mod tests {
    use super::price;

    #[test]
    fn formats_cents() {
        assert_eq!(price(Some(123_450)), "1234.50 €");
        assert_eq!(price(Some(0)), "Zu verschenken");
        assert_eq!(price(None), "—");
    }
}
