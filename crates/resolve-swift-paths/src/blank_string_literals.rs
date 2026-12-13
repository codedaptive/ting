//! `blank_string_literals`: empty the double-quoted strings of a declaration head.

use std::sync::OnceLock;

use regex::Regex;

/// `head` with every `"..."` literal replaced by `""`, so a keyword or a brace inside a string (an attribute's
/// `message: "use class Foo"`) is not read as syntax.
pub fn blank_string_literals(head: &str) -> String {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    let pattern = PATTERN.get_or_init(|| {
        Regex::new(r#""(?:[^"\\\n]|\\.)*""#).expect("the string-literal pattern is a valid regex")
    });
    pattern.replace_all(head, "\"\"").into_owned()
}
