use super::http_session_idle::HTTP_SESSION_IDLE;
use super::HttpSessions;
use ccsrv_ipc::lock_ignoring_poison;
use std::sync::Weak;
use std::time::Instant;

impl HttpSessions {
    pub fn live_count(&self, now: Instant) -> usize {
        let Some(http) = self.transport.get() else { return 0 };
        lock_ignoring_poison(&http.app.activity)
            .iter()
            .filter_map(Weak::upgrade)
            .filter(|last_use| now.saturating_duration_since(*lock_ignoring_poison(last_use)) < HTTP_SESSION_IDLE)
            .count()
    }
}
