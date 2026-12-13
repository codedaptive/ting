//! Dropping an HTTP session ends it.

use super::mcp_exchange::mcp_exchange;
use super::http_session::HttpSession;

impl Drop for HttpSession {
    /// Sends the session's one DELETE. A failed DELETE is ignored: the operation's answer is already decided,
    /// and the server expires the session anyway.
    fn drop(&mut self) {
        let _ = mcp_exchange(&self.url, "DELETE", self.id_header(), String::new());
    }
}
