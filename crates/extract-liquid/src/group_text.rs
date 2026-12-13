//! `group_text`: the text of one capture group of a `TagOccurrence`.

use super::TagOccurrence;

/// Capture group `group` (0 is the tag name) of `occurrence` as a string of `units`, or None when that group took
/// no part in the match. Units that are not valid UTF-16 (a lone surrogate) become U+FFFD.
pub(crate) fn group_text(units: &[u16], occurrence: &TagOccurrence, group: usize) -> Option<String> {
    let (start, end) = (*occurrence.groups.get(group)?)?;
    Some(String::from_utf16_lossy(&units[start..end]))
}
