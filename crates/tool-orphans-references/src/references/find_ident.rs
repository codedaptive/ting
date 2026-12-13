//! `find_ident`: where a name stands as a whole identifier in a line, by byte.
//!
//! Pure, and tested through its callers: `name_span_tests.rs` (`zut_name_span_identifier`) and `binds_alias_tests.rs`.

use tool_orphans_mentions::is_ident_char;

/// The byte offset of the first occurrence of `name` in `line` that starts at or after byte `from` with no
/// identifier character (`is_ident_char`) right before or right after it; None when there is none. `from` must be a
/// char boundary of `line`.
pub(super) fn find_ident(line: &str, name: &str, from: usize) -> Option<usize> {
    if name.is_empty() {
        return None;
    }
    line[from..].match_indices(name).map(|(at, _)| from + at).find(|&at| {
        let before = line[..at].chars().next_back().is_some_and(is_ident_char);
        let after = line[at + name.len()..].chars().next().is_some_and(is_ident_char);
        !before && !after
    })
}
