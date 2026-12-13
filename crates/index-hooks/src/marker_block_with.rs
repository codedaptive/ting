//! `marker_block_with`: the shell block written into each hook, with the run-later command name passed in.

use crate::hook_markers::{MARKER_BEGIN, MARKER_END, ROOT_PREFIX};
use ::shared::PROGRAM_NAME;

/// The fork's `markerBlock`, word for word except for the program it names and Ting's own markers and wording: the
/// `command -v` and `sync` lines git runs later name `run_later`, and the uninit hint a person reads names
/// `PROGRAM_NAME`. Runs `<run_later> sync
/// <root>` in the background so it never blocks git, guarded by `command -v` so it does nothing when the CLI is not on
/// `PATH`. Git runs hooks from the top of the work tree, so the block names its root: a sub-project's index would
/// otherwise never be found. The markers are Ting's own, so a block CodeGraph installed is never matched or removed.
pub(super) fn marker_block_with(root: &str, run_later: &str) -> String {
    [
        MARKER_BEGIN.to_string(),
        "# Keeps the Ting index fresh while the live file watcher is off".into(),
        "# (e.g. WSL2 /mnt drives). Runs in the background so it never blocks git.".into(),
        format!("# Managed by {PROGRAM_NAME}; remove with `{PROGRAM_NAME} uninit` or delete this block."),
        format!("{ROOT_PREFIX}{root}"),
        format!("if command -v {run_later} >/dev/null 2>&1; then"),
        format!("  ( {run_later} sync {} >/dev/null 2>&1 & ) >/dev/null 2>&1", shell_quote(root)),
        "fi".into(),
        MARKER_END.to_string(),
    ]
    .join("\n")
}

/// Single-quoted for `sh`: each `'` becomes `'\''`.
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
