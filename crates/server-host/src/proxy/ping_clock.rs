use std::time::{Duration, Instant};

pub struct PingClock {
    pub(super) every: Duration,
    pub(super) due: Instant,
    pub(super) unanswered: bool,
    pub(super) sequence: u64,
}
