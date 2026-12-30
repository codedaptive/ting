use super::HttpSessions;
use ccsrv_ipc::lock_ignoring_poison;
use std::time::Instant;

impl HttpSessions {
    pub fn end(&self, id: &str, now: Instant) -> bool {
        let ended = self.with_table(|table| table.end(id, now));
        lock_ignoring_poison(&self.live).remove(id);
        ended
    }
}
