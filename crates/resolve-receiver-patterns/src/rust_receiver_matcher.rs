//! `rust_receiver_matcher`: the fork's two shared Rust receiver patterns, in declaration-pattern order.

use resolve_base_cache::cached_regex::cached_regex;

/// Tries constructed `let` before annotation/parameter, reading only the capitalized head, not binding identity.
/// Match fork name-matcher.ts:20264 literally: an unannotated binding has no whitespace before `=`.
pub fn rust_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let constructed = cached_regex(&format!(
        r"(?-u:\b)let\s+(?:mut\s+)?{r}(?-u:\b)(?:\s*:[^=]+)?=\s*&?(?:mut\s+)?([A-Z][A-Za-z0-9_]*)"
    ))?;
    let annotated = cached_regex(&format!(
        r"(?-u:\b){r}\s*:\s*&?(?:mut\s+)?([A-Z][A-Za-z0-9_]*)"
    ))?;
    Some(move |line: &str| {
        [&constructed, &annotated]
            .iter()
            .filter_map(|pattern| pattern.captures(line).map(|c| c[1].to_string()))
            .collect()
    })
}
