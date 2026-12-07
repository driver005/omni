use rand::RngCore;
use rand::rngs::OsRng;

/// Cryptographically secure random byte generation.
#[derive(Debug, Default, Clone, Copy)]
pub struct RandomBytes;

impl RandomBytes {
    /// Creates the generator.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Returns `length` random bytes.
    #[must_use]
    pub fn bytes(&self, length: usize) -> Vec<u8> {
        let mut buffer = vec![0_u8; length];
        self.fill(&mut buffer);
        buffer
    }

    /// Fills `buffer` with random bytes.
    pub fn fill(&self, buffer: &mut [u8]) {
        OsRng.fill_bytes(buffer);
    }

    /// Returns a random array of `N` bytes.
    #[must_use]
    pub fn array<const N: usize>(&self) -> [u8; N] {
        let mut buffer = [0_u8; N];
        self.fill(&mut buffer);
        buffer
    }
}

#[cfg(test)]
mod tests {
    use super::RandomBytes;

    #[test]
    fn returns_requested_length() {
        let random = RandomBytes::new();
        assert_eq!(random.bytes(0).len(), 0);
        assert_eq!(random.bytes(32).len(), 32);
        assert_ne!(random.bytes(32), random.bytes(32));
    }

    #[test]
    fn fills_buffer() {
        let random = RandomBytes::new();
        let mut buffer = [0_u8; 16];
        random.fill(&mut buffer);
        assert!(buffer.iter().any(|byte| *byte != 0));
        let array: [u8; 8] = random.array();
        assert_eq!(array.len(), 8);
    }
}
