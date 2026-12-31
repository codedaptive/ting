use super::status_open::StatusOpen;
use std::sync::Arc;
use std::time::{Duration, Instant};

impl StatusOpen {
    pub(super) fn is_idle_and_unused(&self, now: Instant, idle: Duration) -> bool {
        now.saturating_duration_since(self.used_at) >= idle && Arc::strong_count(&self.handle) == 1
    }
}
