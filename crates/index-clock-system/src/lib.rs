//! `SystemClock`: the real clock a build's `run_watched_pool` runs on.

use index_clock_api::PoolClock;
use std::time::{Duration, Instant};

/// The time since its creation on the system's monotonic clock; it never skips a wait.
pub struct SystemClock {
    start: Instant,
}

impl SystemClock {
    /// A clock whose `now` counts from this call.
    pub fn new() -> Self {
        Self { start: Instant::now() }
    }
}

impl PoolClock for SystemClock {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }

    /// Never: the pool waits for real.
    fn skip(&self, _d: Duration) -> bool {
        false
    }
}
