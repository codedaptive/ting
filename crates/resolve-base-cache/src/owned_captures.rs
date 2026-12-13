//! `owned_captures`: owned captures of a source-reader regex, compiled through the resolver's shared regex cache.

use crate::cached_regex::cached_regex;

/// Captures, including the full match, with unmatched optional groups represented by empty text. The pattern compiles through
/// `cached_regex`, whose per-thread cache keeps repeated and recently used patterns. `None` when `pattern` does not
/// compile or does not match.
pub fn owned_captures(pattern: &str, text: &str) -> Option<Vec<String>> {
    Some(
        cached_regex(pattern)?
            .captures(text)?
            .iter()
            .map(|m| m.map_or(String::new(), |m| m.as_str().to_string()))
            .collect(),
    )
}
