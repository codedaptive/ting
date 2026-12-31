use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuilderTimings {
    pub cold_build_deadline: Duration,
    pub catch_up_deadline: Duration,
    pub sync_deadline: Duration,
    pub deadline_grace: Duration,
    pub open_wait: Duration,
    pub recover_wait: Duration,
    pub own_retry: Duration,
    pub poll: Duration,
    pub store_busy_timeout: Duration,
}
