//! Match an indexed file against the session's index-relative focus.

/// The fork's `inFocus`: no prefixes filters nothing; an empty list matches nothing. Compare whole path
/// segments so `srcx/a.rs` is outside `src`, while the prefix itself and its descendants are inside.
pub fn in_focus(path: &str, prefixes: Option<&[String]>) -> bool {
    prefixes.is_none_or(|prefixes| {
        prefixes.iter().any(|prefix| {
            path == prefix || path.strip_prefix(prefix.as_str()).is_some_and(|tail| tail.starts_with('/'))
        })
    })
}
