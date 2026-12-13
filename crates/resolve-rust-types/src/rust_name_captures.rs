//! `rust_name_captures`: captures of a pattern built from a name, built only for a text that holds the name.

use resolve_base_cache::owned_captures;

/// `owned_captures` of the pattern `pattern` builds from the escaped `name`, against `text`. Each such pattern needs
/// the escaped name as a literal and none is case-insensitive, so a text without `name` cannot match: the pattern is
/// then neither built nor compiled, and the answer is `None`, the same as matching would give.
pub fn rust_name_captures(
    name: &str,
    text: &str,
    pattern: impl FnOnce(&str) -> String,
) -> Option<Vec<String>> {
    if !text.contains(name) {
        return None;
    }
    owned_captures(&pattern(&regex::escape(name)), text)
}
