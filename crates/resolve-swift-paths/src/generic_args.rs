//! `strip_generic_args`: drop `<...>` argument lists.

use std::sync::OnceLock;

use regex::Regex;

fn pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"<[^<>]*(?:<[^<>]*>[^<>]*)*>")
            .expect("the generic-arguments pattern is a valid regex")
    })
}

/// `text` without its `<...>` generic argument lists (`<Success>`, `<Key, [Value]>`): one level of nesting is all a
/// qualifier carries in practice.
pub fn strip_generic_args(text: &str) -> String {
    pattern().replace_all(text, "").into_owned()
}
