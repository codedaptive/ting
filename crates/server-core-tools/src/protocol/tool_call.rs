//! What a tool receives for one `tools/call`.

use crate::anchor::RepoAnchor;
use crate::projects::OpenProjects;
use serde_json::{Map, Value};
use std::path::PathBuf;
use std::sync::Arc;

/// One call as the session hands it to a `Tool`, after the guard has passed it.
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
    /// (`server::anchor::index_root_admission`).
    pub anchor: RepoAnchor,
    /// The server's open-project table: a tool opens the project it answers from here (`OpenProjects::open`),
    /// so every session of the server shares one handle per project and the idle close applies to it.
    pub projects: Arc<OpenProjects>,
}
