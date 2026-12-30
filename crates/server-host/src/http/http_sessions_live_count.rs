use super::http_session_idle::HTTP_SESSION_IDLE;
use super::HttpSessions;
use ccsrv_ipc::lock_ignoring_poison;
use std::sync::{Mutex, Weak};
use std::time::Instant;

impl HttpSessions {
    pub fn live_count(&self, now: Instant) -> usize {
        let active = |stamp: &&Weak<Mutex<Instant>>| {
            stamp.upgrade().is_some_and(|last_use| {
                now.saturating_duration_since(*lock_ignoring_poison(&last_use)) < HTTP_SESSION_IDLE
            })
        };
        let direct = lock_ignoring_poison(&self.live).values().filter(active).count();
        direct + self.transport.get().map_or(0, |http| {
            lock_ignoring_poison(&http.app.activity).iter().filter(active).count()
        })
    }
}
