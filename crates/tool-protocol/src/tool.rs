//! The interface and guarded inputs for one MCP tool.

use root_api::RepoAnchor;
use crate::{Projects, SessionCall, ToolResult};
use serde_json::{Map, Value};
use std::path::PathBuf;
use std::sync::Arc;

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

/// A guarded call that lets a tool open projects through the host's interface.
#[derive(Clone)]
pub struct ToolCall {
    /// The call's `projectPath`, absolute: resolved against the session's launch directory, inside the anchor.
    pub project_path: PathBuf,
    /// The session's focus: normalised directories relative to the repository root, empty for none. A tool
    /// resolves them against the root of the worktree its index belongs to, so one spelling holds in every
    /// worktree of the repository.
    pub focus: Vec<String>,
    /// The call's wire arguments with `projectPath` replaced by `project_path` (so every layer below sees one
    /// spelling) and the fork's internal session keys removed (a client cannot set them).
    pub args: Map<String, Value>,
    /// The session's anchor, for the admission check of the index a call is answered from
    /// (`project_roots::index_root_admission`).
    pub anchor: RepoAnchor,
    /// The server's open-project table: a tool opens the project it answers from here (`Projects::open`),
    /// so every session of the server shares one handle per project and the idle close applies to it.
    pub projects: Arc<dyn Projects>,
}
