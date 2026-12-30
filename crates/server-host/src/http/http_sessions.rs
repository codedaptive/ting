use super::http_session_entry::HttpSessionEntry;
use super::ting_http::TingHttp;
use ccsrv_daemon::Drain;
use ccsrv_ipc::lock_ignoring_poison;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Instant;

#[derive(Default)]
pub struct HttpSessions {
    pub(super) drain: Drain,
    pub(super) live: Mutex<HashMap<String, Weak<Mutex<Instant>>>>,
    pub(super) unbound: Mutex<ccsrv_mcp::HttpSessions<HttpSessionEntry>>,
    pub(super) transport: OnceLock<Arc<ccsrv_mcp::HttpShared<TingHttp>>>,
}

impl HttpSessions {
    pub(super) fn with_table<R>(
        &self,
        apply: impl FnOnce(&ccsrv_mcp::HttpSessions<HttpSessionEntry>) -> R,
    ) -> R {
        let unbound = lock_ignoring_poison(&self.unbound);
        apply(self.transport.get().map_or(&*unbound, |http| &http.sessions))
    }
}
