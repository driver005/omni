use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Counts consecutive block responses and pauses the crawler after a threshold.
///
/// Mirrors the upstream policy: three blocks in a row pause all scraping for five minutes, so a
/// block wave is not answered with more requests. A single success clears the streak.
#[derive(Debug)]
pub struct BlockGuard {
    failures: AtomicU32,
    threshold: u32,
    pause: Duration,
    paused_until: Mutex<Option<Instant>>,
}

impl BlockGuard {
    /// Builds a guard with an explicit threshold and pause length.
    #[must_use]
    pub fn new(threshold: u32, pause: Duration) -> Self {
        Self {
            failures: AtomicU32::new(0),
            threshold: threshold.max(1),
            pause,
            paused_until: Mutex::new(None),
        }
    }

    /// Whether the crawler is currently paused.
    #[must_use]
    pub fn is_paused(&self) -> bool {
        let Ok(mut guard) = self.paused_until.lock() else {
            return false;
        };
        match *guard {
            Some(until) if until > Instant::now() => true,
            Some(_) => {
                *guard = None;
                false
            }
            None => false,
        }
    }

    /// Records a 401/403/429 response and returns whether this hit the threshold.
    pub fn record_block(&self) -> bool {
        let failures = self.failures.fetch_add(1, Ordering::SeqCst) + 1;
        if failures >= self.threshold {
            if let Ok(mut guard) = self.paused_until.lock() {
                *guard = Some(Instant::now() + self.pause);
            }
            self.failures.store(0, Ordering::SeqCst);
            return true;
        }
        false
    }

    /// Clears the streak after a successful response.
    pub fn record_success(&self) {
        self.failures.store(0, Ordering::SeqCst);
    }

    /// Consecutive blocks recorded since the last success.
    #[cfg(test)]
    #[must_use]
    pub fn failures(&self) -> u32 {
        self.failures.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::BlockGuard;

    #[test]
    fn pauses_after_the_threshold() {
        let guard = BlockGuard::new(3, Duration::from_millis(50));
        assert!(!guard.record_block());
        assert!(!guard.record_block());
        assert!(guard.record_block(), "third block pauses");
        assert!(guard.is_paused());
    }

    #[test]
    fn success_clears_the_streak() {
        let guard = BlockGuard::new(3, Duration::from_secs(5));
        guard.record_block();
        guard.record_block();
        guard.record_success();
        assert_eq!(guard.failures(), 0);
        assert!(!guard.record_block(), "streak restarted");
    }

    #[test]
    fn pause_expires() {
        let guard = BlockGuard::new(1, Duration::from_millis(20));
        assert!(guard.record_block());
        assert!(guard.is_paused());
        std::thread::sleep(Duration::from_millis(30));
        assert!(!guard.is_paused());
    }
}
