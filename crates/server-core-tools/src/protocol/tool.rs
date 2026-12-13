//! The one trait a tool implements to be served: the seam between the server and the tools lane.

use super::{SessionCall, ToolCall, ToolResult};
use serde_json::Value;

/// One MCP tool. The server lists its definition and hands it every call that passed the session's guard
/// (required `projectPath`, repo anchor), so a tool never sees a call outside the session's repository. The
/// tools lane implements it and registers its tools in a `ToolRegistry`; the server needs no change for a new
/// tool. `Send + Sync` because a session is served on whichever thread reads its client.
pub trait Tool: Send + Sync {
    /// The tool's MCP name (`explore`), the key `tools/call` names it by.
    fn name(&self) -> &str;

    /// The MCP tool definition object: `name`, `description`, `inputSchema`, and `annotations` or `_meta` as
    /// the tool wants. `tools/list` shows it under `name()` (whatever `name` says here) and with `projectPath`
    /// marked required when the schema has one.
    fn definition(&self) -> Value;

    /// Answers one call. `Ok` is the answer, success-shaped or with `is_error` set as the tool decides; `Err`
    /// is a fault the tool could not express as an answer, sent as a JSON-RPC internal error with the message.
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String>;

    /// Answers a call with trusted session context. Tools that need session-local state, builder
    /// presence, a fresh-sync handle or the CLI's index root override this method; other tools receive the same
    /// call through `call` unchanged.
    fn call_in_session(&self, call: &ToolCall, _session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.call(call)
    }
}
