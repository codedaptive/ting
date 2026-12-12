use super::PingClock;
use std::time::Instant;

impl PingClock {
    pub fn heard(&mut self, _now: Instant) {
        self.unanswered = false;
    }
}
