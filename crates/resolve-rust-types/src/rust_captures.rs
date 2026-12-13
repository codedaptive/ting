//! `rust_captures`: owned captures of a source-reader regex, compiled through `resolve_base`'s shared regex cache.

use ::resolve_base::cached_regex::cached_regex;

/// Captures, including the full match, with unmatched optional groups represented by empty text. Names enter some
/// patterns (`rust_name_captures` builds those only for a text holding the name); `pattern` compiles through
/// `cached_regex`, whose per-thread cache keeps repeated and recently used patterns. `None` when `pattern` does not
/// compile or does not match.
pub fn rust_captures(pattern: &str, text: &str) -> Option<Vec<String>> {
    Some(
        cached_regex(pattern)?
            .captures(text)?
            .iter()
            .map(|m| m.map_or(String::new(), |m| m.as_str().to_string()))
            .collect(),
    )
}
