//! `trailing_identifier`: the last word of a C++ template parameter.

use std::sync::OnceLock;

use regex::Regex;

/// The identifier ending `text`, trailing space ignored: `int N` gives `N`, `detail::fixed_string S` gives `S`.
pub(super) fn trailing_identifier(text: &str) -> Option<&str> {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    let pattern = PATTERN.get_or_init(|| {
        Regex::new(r"([A-Za-z_][A-Za-z0-9_]*)\s*$")
            .expect("the trailing-identifier pattern is a valid regex")
    });
    pattern
        .captures(text)
        .map(|c| c.get(1).map_or("", |m| m.as_str()))
}
