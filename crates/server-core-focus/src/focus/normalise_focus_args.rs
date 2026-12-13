//! The `--focus` values of `serve --mcp`, checked before the server starts.

use super::{normalise_focus_entry, FocusArgError, MAX_FOCUS_ENTRIES};

/// Each `--focus` value normalised, in order (duplicates and `.` kept; `session_focus_entries` reads them as
/// the session's focus). Refused: more than `MAX_FOCUS_ENTRIES` values, naming the count, and otherwise the
/// first value `normalise_focus_entry` refuses, so no session starts with a focus it could not use.
pub fn normalise_focus_args(dirs: &[String]) -> Result<Vec<String>, FocusArgError> {
    if dirs.len() > MAX_FOCUS_ENTRIES {
        return Err(FocusArgError(format!(
            "--focus was given {} times; at most {MAX_FOCUS_ENTRIES} are allowed",
            dirs.len()
        )));
    }
    dirs.iter().map(|d| normalise_focus_entry(d)).collect()
}
