//! `split_camel_case`: a name's words.

use std::sync::OnceLock;

use regex::Regex;

/// A name split into its camel-case and separator words of two characters or more (fork `splitCamelCase`):
/// `permissionEngine` gives `permission`, `Engine`; `HTTPServer` gives `HTTP`, `Server`; `a.b_c` gives nothing.
pub fn split_camel_case(s: &str) -> Vec<String> {
    static LOWER_UPPER: OnceLock<Regex> = OnceLock::new();
    static ACRONYM: OnceLock<Regex> = OnceLock::new();
    static SEPARATORS: OnceLock<Regex> = OnceLock::new();
    let lower_upper =
        LOWER_UPPER.get_or_init(|| Regex::new(r"([a-z])([A-Z])").expect("valid regex"));
    let acronym = ACRONYM.get_or_init(|| Regex::new(r"([A-Z]+)([A-Z][a-z])").expect("valid regex"));
    let separators = SEPARATORS.get_or_init(|| Regex::new(r"[\s._:/\\]+").expect("valid regex"));
    let spaced = lower_upper.replace_all(s, "$1 $2");
    let spaced = acronym.replace_all(&spaced, "$1 $2");
    separators
        .split(&spaced)
        .filter(|w| w.chars().count() > 1)
        .map(String::from)
        .collect()
}
