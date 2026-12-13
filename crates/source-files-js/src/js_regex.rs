//! `js_regex`: a JavaScript regular expression without lookaround or backreferences, compiled for a `js_view`.

use regex::bytes::Regex;

/// `\s` as JavaScript reads it on a `js_view`: the ASCII spaces and 0xA0 (the non-ASCII spaces).
const SPACE: &str = r"[\t\n\x0B\x0C\r \xA0]";
const NOT_SPACE: &str = r"[^\t\n\x0B\x0C\r \xA0]";
/// `.` outside a class: JavaScript's excludes `\r` as well as `\n`.
const DOT: &str = r"[^\n\r]";

/// `pattern`, written in JavaScript's syntax, compiled to match a `js_view` as JavaScript matches the string:
/// ASCII-only `\w`, `\d` and `\b` (`(?-u)`), `\s` and `\S` with the non-ASCII spaces, and `.` without `\r`. `flags`
/// go in front as inline flags (`"m"` for JavaScript's `m`; it reads `\r` as a line end too, as JavaScript does).
/// None when the pattern does not compile, which a pass treats as no match; each pattern's tests compile it.
/// Lookaround and backreferences have no translation: a pass that needs them scans by hand.
pub fn js_regex(pattern: &str, flags: &str) -> Option<Regex> {
    let mut out = String::from("(?-u)");
    if flags.contains('m') {
        out.push_str("(?mR)");
    }
    let mut in_class = false;
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('s') => out.push_str(if in_class { &SPACE[1..SPACE.len() - 1] } else { SPACE }),
                Some('S') => out.push_str(NOT_SPACE),
                Some(next) => {
                    out.push('\\');
                    out.push(next);
                }
                None => out.push('\\'),
            },
            '[' if !in_class => {
                in_class = true;
                out.push(c);
            }
            // A `[` inside a class is a literal in JavaScript and opens a nested class in Rust.
            '[' => out.push_str("\\["),
            ']' if in_class => {
                in_class = false;
                out.push(c);
            }
            '.' if !in_class => out.push_str(DOT),
            _ => out.push(c),
        }
    }
    Regex::new(&out).ok()
}
