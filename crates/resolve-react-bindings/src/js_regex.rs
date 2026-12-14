//! `js_regex`: a regex written as the fork's JavaScript pattern, read with JavaScript's classes.

use regex::Regex;

/// JavaScript's `\s`: White_Space without U+0085, plus U+FEFF.
const JS_SPACE: &str = r"[\s\x{FEFF}&&[^\x{85}]]";

/// `pattern` with `\s`, `\w` and `\b` given JavaScript's meaning (Rust's are Unicode-wide; JavaScript's `\w` and
/// `\b` are ASCII). Look-arounds and back-references are not supported by `regex`: callers check those by hand.
pub fn js_regex(pattern: &str) -> Result<Regex, regex::Error> {
    let translated = pattern
        .replace(r"\s", JS_SPACE)
        .replace(r"\w", "[0-9A-Za-z_]")
        .replace(r"\b", r"(?-u:\b)");
    // A clone shares the cached compiled program; a pattern that does not compile is compiled again for its error.
    match ::resolve_base_cache::cached_regex::cached_regex(&translated) {
        Some(re) => Ok((*re).clone()),
        None => Regex::new(&translated),
    }
}
