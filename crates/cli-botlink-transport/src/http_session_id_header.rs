//! The session header of an HTTP session's requests.

use super::http_session::HttpSession;

impl HttpSession {
    /// The `Mcp-Session-Id` header field every request after `initialize` carries.
    pub(super) fn id_header(&self) -> Vec<(String, String)> {
        vec![("Mcp-Session-Id".to_string(), self.id.clone())]
    }
}
