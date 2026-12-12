use super::http_session_idle::HTTP_SESSION_IDLE;
use super::HttpSessions;
use crate::daemon::lock_ignoring_poison;
use std::time::Instant;

impl HttpSessions {
    pub fn live_count(&self, now: Instant) -> usize {
        lock_ignoring_poison(&self.live)
            .values()
            .filter(|entry| now.saturating_duration_since(entry.last_use) < HTTP_SESSION_IDLE)
            .count()
    }
}
