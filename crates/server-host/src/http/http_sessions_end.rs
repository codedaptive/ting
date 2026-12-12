use super::http_session_idle::HTTP_SESSION_IDLE;
use super::HttpSessions;
use crate::daemon::lock_ignoring_poison;
use std::sync::atomic::Ordering;
use std::time::Instant;

impl HttpSessions {
    pub fn end(&self, id: &str, now: Instant) -> bool {
        let mut live = lock_ignoring_poison(&self.live);
        let Some(entry) = live.remove(id) else {
            return false;
        };
        self.activity.fetch_add(1, Ordering::SeqCst);
        now.saturating_duration_since(entry.last_use) < HTTP_SESSION_IDLE
    }
}
