//! The one connection a botLink operation uses.

use serde_json::Value;

/// How one botLink operation reaches the server. `connect_bot_transport` makes one on the machine server's
/// socket and `connect_http_transport` one on its MCP streamable HTTP port; tests make one from a closure with
/// canned replies, so every operation is tested without a server.
pub struct BotTransport {
    /// What carries the frames, reported by `ping`: `socket` (the machine server's socket or pipe) or `http` (its
    /// MCP streamable HTTP port).
    pub kind: String,
    /// The socket path or the HTTP URL, reported by `ping`; None (and left out of `ping`) when it cannot be named.
    pub endpoint: Option<String>,
    /// The server's release, reported by `ping` as `build`; None (and left out) when unknown.
    pub build: Option<String>,
    /// Sends one JSON-RPC frame (one line, no newline) and returns the server's reply, `Ok(None)` for a frame the
    /// server does not answer (a notification). `last` says no frame follows: the connection or session is
    /// closed after it, so such a frame gives `Ok(None)` at once instead of a wait. A failure is the error to
    /// report.
    #[allow(clippy::type_complexity)]
    pub send: Box<dyn FnMut(&str, bool) -> Result<Option<Value>, String>>,
}
