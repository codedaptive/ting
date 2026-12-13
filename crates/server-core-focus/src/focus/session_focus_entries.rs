//! The session's focus as it is kept.

use super::{normalise_focus_entry, MAX_FOCUS_ENTRIES};

/// The normalised repo-relative entries of `dirs`, in order, without duplicates: the focus a session keeps and
/// hands to every tool call. Empty (no focus) for no entries or for any `.` entry, since the whole repository
/// contains every other entry. Nothing absolute is kept: one spelling means the same directories in every
/// worktree of the repository, and a tool resolves the entries against the root of the index it answers from.
///
/// An entry `normalise_focus_entry` refuses is dropped rather than trusted (the valid ones still apply), and
/// only the first `MAX_FOCUS_ENTRIES` are read, so this function holds itself to its own cost whatever it is
/// given.
pub fn session_focus_entries(dirs: &[String]) -> Vec<String> {
    let mut entries: Vec<String> = Vec::new();
    for raw in dirs.iter().take(MAX_FOCUS_ENTRIES) {
        let Ok(normal) = normalise_focus_entry(raw) else {
            continue;
        };
        if normal == "." {
            return Vec::new();
        }
        if !entries.contains(&normal) {
            entries.push(normal);
        }
    }
    entries
}
