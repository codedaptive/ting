use crate::protocol::Session;
use ccsrv_ipc::lock_ignoring_poison;
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub(super) struct HttpSessionEntry {
    pub(super) session: Arc<Session>,
    pub(super) last_use: Arc<Mutex<Instant>>,
}

impl ccsrv_mcp::LineHandler for HttpSessionEntry {
    fn handle_line(&self, line: &str) -> Option<String> {
        *lock_ignoring_poison(&self.last_use) = Instant::now();
        self.session.handle_line(line)
    }
}
