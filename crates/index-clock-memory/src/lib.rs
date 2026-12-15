//! A clock advanced only by the watched pool's timed waits.

use index_clock_api::PoolClock;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

/// A pool wait advances the clock by the requested duration without sleeping.
#[derive(Default)]
pub struct VirtualClock {
    now: Mutex<Duration>,
}

impl VirtualClock {
    /// Start at zero.
    pub fn new() -> Self {
        Self::default()
    }
}

impl PoolClock for VirtualClock {
    fn now(&self) -> Duration {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn skip(&self, d: Duration) -> bool {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) += d;
        true
    }
}
