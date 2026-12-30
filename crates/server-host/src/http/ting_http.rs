use super::http_session_entry::HttpSessionEntry;
use super::{find_header, peers_from_headers};
use crate::daemon::session_for_peers;
use crate::engine::Engine;
use crate::maintenance::wall_clock_ms;
use ccsrv_ipc::lock_ignoring_poison;
use std::sync::{Arc, Mutex, Weak};
use std::time::Instant;

pub(super) struct TingHttp {
    pub(super) engine: Arc<Engine>,
    pub(super) process_tools: Option<String>,
    pub(super) activity: Mutex<Vec<Weak<Mutex<Instant>>>>,
}

impl ccsrv_mcp::HttpApp for TingHttp {
    type Session = HttpSessionEntry;

    fn open_session(&self, headers: &[(String, String)]) -> HttpSessionEntry {
        let peers = peers_from_headers(
            find_header(headers, "Ccting-Launch-Dir"),
            find_header(headers, "Ccting-Focus"),
            find_header(headers, "Ccting-Tools"),
            find_header(headers, "Ccting-Session"),
        );
        let session = session_for_peers(Some(&peers), self.engine.clone(), self.process_tools.as_deref());
        let last_use = Arc::new(Mutex::new(Instant::now()));
        let mut activity = lock_ignoring_poison(&self.activity);
        activity.retain(|stamp| stamp.strong_count() != 0);
        activity.push(Arc::downgrade(&last_use));
        HttpSessionEntry { session: Arc::new(session), last_use }
    }

    fn touch(&self) {
        self.engine.last_call.touch(wall_clock_ms());
    }
}
