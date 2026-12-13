//! Which HTTP address `--http` chose.

use super::local_http_url::LocalHttpUrl;

/// The machine server over MCP streamable HTTP, as `--http` named it: `Recorded` (no URL given) is the port
/// recorded in the state dir, at `/mcp`; `Url` is the local URL given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BotHttp {
    Recorded,
    Url(LocalHttpUrl),
}
