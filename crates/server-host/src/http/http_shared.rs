use super::ting_http::TingHttp;
use super::HttpSessions;
use crate::daemon::TING;
use crate::engine::Engine;
use ccsrv_ipc::lock_ignoring_poison;
use std::sync::{Arc, Mutex};

pub struct HttpShared {
    pub engine: Arc<Engine>,
    pub process_tools: Option<String>,
    pub sessions: HttpSessions,
    pub server_pid: u32,
}

impl HttpShared {
    pub(super) fn transport(&self) -> &Arc<ccsrv_mcp::HttpShared<TingHttp>> {
        if let Some(http) = self.sessions.transport.get() {
            return http;
        }
        let mut unbound = lock_ignoring_poison(&self.sessions.unbound);
        self.sessions.transport.get_or_init(|| {
            Arc::new(ccsrv_mcp::HttpShared {
                tool: TING,
                app: Arc::new(TingHttp {
                    engine: self.engine.clone(),
                    process_tools: self.process_tools.clone(),
                    activity: Mutex::default(),
                }),
                sessions: std::mem::take(&mut *unbound),
                server_pid: self.server_pid,
                drain: self.sessions.drain.clone(),
            })
        })
    }
}
