//! `focus_dirs_text`: how a blast answer names the session focus.

/// The fork's `focusDirsText` (shared/focus.ts): the index-relative `prefixes` joined with ", ", or, when there are
/// none, the session's own `entries`. Tessera's entries are already repo-relative (as `nothing_in_focus_text` reads
/// them), so they are joined as given.
pub fn focus_dirs_text(prefixes: &[String], entries: &[String]) -> String {
    if prefixes.is_empty() { entries } else { prefixes }.join(", ")
}
