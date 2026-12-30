use super::http_session_entry::HttpSessionEntry;
use super::HttpSessions;
use crate::protocol::Session;
use ccsrv_ipc::lock_ignoring_poison;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::Instant;

impl HttpSessions {
    pub fn open(&self, session: Session, now: Instant) -> io::Result<String> {
        let last_use = Arc::new(Mutex::new(now));
        let stamp = Arc::downgrade(&last_use);
        let entry = HttpSessionEntry { session: Arc::new(session), last_use };
        let id = self.with_table(|table| table.open(entry, now))?;
        let mut live = lock_ignoring_poison(&self.live);
        live.retain(|_, stamp| stamp.strong_count() != 0);
        live.insert(id.clone(), stamp);
        Ok(id)
    }
}
