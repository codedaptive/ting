use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuilderTimings {
    pub open_wait: Duration,
    pub recover_wait: Duration,
    pub own_retry: Duration,
    pub poll: Duration,
    pub hold_idle_timeout: Option<Duration>,
    pub store_busy_timeout: Duration,
}
