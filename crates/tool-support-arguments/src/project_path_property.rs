//! `project_path_property`: the `projectPath` property of every tool's input schema.

use serde_json::{json, Value};

use ::store::location::DEFAULT_INDEX_DIR;

/// The fork's `projectPathProperty`, word for word. The server lists it as required (`ToolRegistry::definitions`).
pub fn project_path_property() -> Value {
    json!({
        "type": "string",
        "description": format!("REQUIRED: the root path of the code to query (or any directory inside it) — Ting uses the index of the git repository the path is in (the nearest {DEFAULT_INDEX_DIR}/ at or above it, unless that index belongs to another git repository nested around the path). There is no default project: a call without it is answered \"missing argument: root path to the code you wish to query\". The server answers only for the repository the session was launched in and that repository's git worktrees, or, launched outside git, only the launch directory and what is below it; a path outside them gets guidance, not results. A git worktree with no index of its own gets one copied from another indexed worktree of the same repository on the first call (built in the background when there is none); a directory outside git with no index is built in the background at the directory the session was launched in."),
    })
}
