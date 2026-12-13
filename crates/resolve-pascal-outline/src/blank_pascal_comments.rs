//! `blank_pascal_comments`: a Pascal line with its comments blanked.

use std::sync::OnceLock;

use regex::Regex;

fn comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"//.*$|\{[^}]*\}|\(\*.*?\*\)").expect("literal regex"))
}

/// The line with each `//` comment, `{ }` comment (directives included) and `(* *)` comment on it replaced by one
/// space (the fork's `.replace(/\/\/.*$|\{[^}]*\}|\(\*.*?\*\)/g, ' ')`, pascal-scope.ts:403, 1101, 1204).
pub fn blank_pascal_comments(line: &str) -> String {
    comment_re().replace_all(line, " ").into_owned()
}
