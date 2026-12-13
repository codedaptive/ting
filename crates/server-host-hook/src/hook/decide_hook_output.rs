//! The worktree hook's decision for one PreToolUse payload.

use ::shared::git::default_vcs;
use ::shared::git::working_copy_root;
use serde_json::{json, Value};
use std::path::Path;

/// Tool-name prefix of the ccting MCP server: Claude Code names an MCP tool `mcp__<server key>__<tool>`.
/// A plugin-bundled server names its tools `mcp__plugin_<plugin>_<server>__<tool>`, which this does not match.
const CCTING_TOOL_PREFIX: &str = "mcp__ccting__";

/// The hook's stdout for one stdin payload: one JSON line, or None to print nothing.
///
/// A line only when `tool_name` starts with `mcp__ccting__`, `tool_input` is a JSON object, `cwd` names an
/// existing directory and the `Vcs` that `default_vcs()` returns reports a working-copy root for it.
/// `updatedInput` replaces the whole tool input, so it carries every original key with `projectPath` set (or
/// added) to that root: an agent in a linked worktree queries its own worktree, and one that passed no
/// projectPath, or a wrong one, gets the right one. It is paired with permissionDecision "allow" so the call does
/// not prompt each time; the user's own deny and ask rules are still evaluated after a hook's allow.
///
/// The root is asked of the `Vcs` that `default_vcs()` returns, from the payload's cwd. The hook command clears this
/// process's inherited `GIT_*` but `GIT_EXEC_PATH` before this runs, so the root comes from the cwd alone.
/// Anything unexpected (bad JSON, a missing field, a cwd outside a repository, the `Vcs` failing) gives None:
/// the hook fails open and the call goes ahead as the agent wrote it.
pub fn decide_hook_output(stdin: &str) -> Option<String> {
    let payload: Value = serde_json::from_str(stdin).ok()?;
    let payload = payload.as_object()?;
    let tool_name = payload.get("tool_name")?.as_str()?;
    if !tool_name.starts_with(CCTING_TOOL_PREFIX) {
        return None;
    }
    let mut updated_input = payload.get("tool_input")?.as_object()?.clone();
    let cwd = Path::new(payload.get("cwd")?.as_str()?);
    if !cwd.is_dir() {
        return None;
    }
    let root = working_copy_root(&default_vcs(), cwd)?;
    updated_input.insert(
        "projectPath".to_string(),
        Value::String(root.to_str()?.to_string()),
    );
    let answer = json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "allow",
            "updatedInput": updated_input,
        }
    });
    Some(answer.to_string())
}
