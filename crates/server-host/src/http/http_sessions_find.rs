use super::HttpSessions;
use crate::protocol::Session;
use ccsrv_ipc::lock_ignoring_poison;
use std::sync::Arc;
use std::time::Instant;

impl HttpSessions {
    pub fn find(&self, id: &str, now: Instant) -> Option<Arc<Session>> {
        let Some(entry) = self.with_table(|table| table.find(id, now)) else {
            lock_ignoring_poison(&self.live).remove(id);
            return None;
        };
        *lock_ignoring_poison(&entry.last_use) = now;
        Some(entry.session.clone())
    }
}
