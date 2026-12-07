use sha2::Digest;
use sha2::Sha256;

/// Content checksum recorded for one applied migration.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Checksum;

impl Checksum {
    /// Hex-encoded SHA-256 of one script.
    pub(crate) fn of(sql: &str) -> String {
        let digest = Sha256::digest(sql.as_bytes());
        let mut hex = String::with_capacity(digest.len() * 2);
        for byte in digest {
            hex.push_str(&format!("{byte:02x}"));
        }
        hex
    }
}

#[cfg(test)]
mod tests {
    use super::Checksum;

    #[test]
    fn checksum_is_stable_and_hex_encoded() {
        let first = Checksum::of("CREATE TABLE t (id INT);");
        assert_eq!(first, Checksum::of("CREATE TABLE t (id INT);"));
        assert_eq!(first.len(), 64);
        assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn checksum_changes_with_content() {
        assert_ne!(Checksum::of("SELECT 1"), Checksum::of("SELECT 2"));
    }
}
