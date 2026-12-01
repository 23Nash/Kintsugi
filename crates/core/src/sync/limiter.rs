//! Spacing between calls to one host.

use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::{Instant, sleep_until};

/// Makes each call wait until at least `interval` has passed since the last.
#[derive(Debug)]
pub struct Limiter {
    interval: Duration,
    last: Mutex<Option<Instant>>,
}

impl Limiter {
    pub fn new(interval: Duration) -> Self {
        Self {
            interval,
            last: Mutex::new(None),
        }
    }

    /// Waits for this call's turn. Holding the lock while sleeping queues
    /// concurrent callers in order.
    pub async fn wait(&self) {
        let mut last = self.last.lock().await;
        if let Some(previous) = *last {
            sleep_until(previous + self.interval).await;
        }
        *last = Some(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn first_call_is_immediate_and_later_calls_are_spaced() {
        let limiter = Limiter::new(Duration::from_millis(2100));
        let start = Instant::now();

        limiter.wait().await;
        let first = start.elapsed();
        limiter.wait().await;
        let second = start.elapsed();
        limiter.wait().await;
        let third = start.elapsed();

        assert_eq!(first, Duration::ZERO);
        assert_eq!(second, Duration::from_millis(2100));
        assert_eq!(third, Duration::from_millis(4200));
    }

    #[tokio::test(start_paused = true)]
    async fn a_call_after_a_long_pause_does_not_wait() {
        let limiter = Limiter::new(Duration::from_secs(2));
        limiter.wait().await;
        tokio::time::advance(Duration::from_secs(10)).await;
        let before = Instant::now();

        limiter.wait().await;

        assert_eq!(before.elapsed(), Duration::ZERO);
    }
}
