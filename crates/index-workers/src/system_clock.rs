//! `SystemClock`: the real clock a build's `run_watched_pool` runs on.

use std::time::Instant;

/// The time since its creation on the system's monotonic clock; it never skips a wait.
pub struct SystemClock {
    pub(super) start: Instant,
}

impl SystemClock {
    /// A clock whose `now` counts from this call.
    pub fn new() -> Self {
        Self { start: Instant::now() }
    }
}
