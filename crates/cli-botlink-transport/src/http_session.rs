//! The HTTP session a `--http` transport holds.

use cli_botlink_args::LocalHttpUrl;

/// The HTTP session a transport's `send` holds, from the moment the server issues its `Mcp-Session-Id`.
/// Dropping it ends the session with one DELETE: `send` drops it after the `last` frame, and the transport's
/// own drop drops it otherwise, so an operation that never marks a frame last (`list`, `ping`), or a connect
/// that fails after the id was issued, still ends its session instead of leaving it to the server's idle expiry.
pub(super) struct HttpSession {
    pub(super) url: LocalHttpUrl,
    pub(super) id: String,
}
