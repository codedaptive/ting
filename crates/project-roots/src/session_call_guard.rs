//! The one call guard of a session: the required `projectPath` and the repo anchor (spec items 4 and 6).

use super::{is_inside_anchor, MISSING_PROJECT_PATH_TEXT};
use root_api::RepoAnchor;
use ::shared_paths::resolve_path;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// The answer to a call from a session that reported no launch directory: without an anchor nothing can be
/// shown to be inside, so the session must be restarted from the repository it should answer for.
const NO_ANCHOR_TEXT: &str = "This Ting session did not report the directory it was launched in, so it cannot \
tell which repository it answers for. Restart the session from inside the repository you want to query.";

/// Checks one tool call's arguments. `Ok` is the call's `projectPath` resolved against the launch directory
/// (lexically, as Node's `path.resolve` spells it), which the caller substitutes into the arguments so every
/// layer below sees the same spelling. `Err` is the text to answer with instead, success-shaped: an error
/// teaches the agent to abandon the tools for the session, guidance lets it correct the path.
///
/// In order: `projectPath` missing, not a string, or blank gives `MISSING_PROJECT_PATH_TEXT` (before the
/// anchor is looked at); no anchor gives the restart guidance; a path outside the anchor gives guidance naming
/// the anchor's root. A relative `projectPath` resolves against the launch directory, never the process's cwd.
pub fn session_call_guard(
    probe: &dyn root_api::RootProbe,
    args: &Map<String, Value>,
    anchor: Option<&RepoAnchor>,
) -> Result<PathBuf, String> {
    let given = match args.get("projectPath") {
        Some(Value::String(s)) if !s.trim().is_empty() => s.as_str(),
        _ => return Err(MISSING_PROJECT_PATH_TEXT.to_string()),
    };
    let Some(anchor) = anchor else {
        return Err(NO_ANCHOR_TEXT.to_string());
    };
    let resolved = resolve_path(&anchor.launch_dir, Path::new(given));
    if !is_inside_anchor(probe, anchor, &resolved) {
        let root = anchor.root.display();
        return Err(format!(
            "This Ting session answers only for the repository it was launched in, {root}, and its git \
             worktrees, or, launched outside git, only the launch directory and what is below it. \"{given}\" is \
             outside it. Pass a projectPath inside {root} (or one of its worktrees), and use your built-in tools \
             (Read/Grep/Glob) for code elsewhere."
        ));
    }
    Ok(resolved)
}
