use super::PingClock;
use std::time::{Duration, Instant};

impl PingClock {
    pub fn new(every: Duration, now: Instant) -> Self {
        Self { every, due: now + every, unanswered: false, sequence: 0 }
    }
}
