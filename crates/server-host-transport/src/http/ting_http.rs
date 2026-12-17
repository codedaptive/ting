//! Ting's side of MCP over HTTP.

use ccsrv_mcp::{find_header, HttpApp};
use super::peers_from_headers;
use crate::daemon::session_for_peers;
use crate::engine::Engine;
use crate::maintenance::wall_clock_ms;
use crate::protocol::Session;
use std::sync::Arc;

/// Opens each HTTP session over the shared engine, scoped by the `initialize` POST's `Ccting-Launch-Dir`,
/// `Ccting-Focus` and `Ccting-Tools` headers as a socket hello with the same values scopes one; `process_tools`
/// is this process's `CCTING_MCP_TOOLS`, for a request that names none. Each request stamps `engine.last_call`.
pub struct TingHttp {
    pub engine: Arc<Engine>,
    pub process_tools: Option<String>,
}

impl HttpApp for TingHttp {
    type Session = Session;

    fn open_session(&self, headers: &[(String, String)]) -> Session {
        let mut peers = peers_from_headers(
            find_header(headers, "Ccting-Launch-Dir"),
            find_header(headers, "Ccting-Focus"),
            find_header(headers, "Ccting-Tools"),
        );
        peers.session = find_header(headers, "Ccting-Session").map(str::to_owned);
        session_for_peers(Some(&peers), self.engine.clone(), self.process_tools.as_deref())
    }

    fn touch(&self) {
        self.engine.last_call.touch(wall_clock_ms());
    }
}
