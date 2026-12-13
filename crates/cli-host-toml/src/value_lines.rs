//! `value_lines`: which lines of TOML text continue a value begun on an earlier line.

use super::key_line::key_line;

/// For each line, true when it lies inside a value a key line above left open: an array or inline table whose
/// brackets are not yet closed, or a multi-line string (`"""` or `'''`) not yet closed. Such a line is part of
/// that value, never a table header or a key line, whatever it starts with. Brackets count only outside strings
/// and before a `#` comment; a basic string's `\` escapes the next character, a literal string has no escapes.
pub(crate) fn value_lines<'a>(lines: impl IntoIterator<Item = &'a str>) -> Vec<bool> {
    let mut open = None;
    lines
        .into_iter()
        .map(|line| match open {
            Some(state) => {
                open = scan(state, line);
                true
            }
            None => {
                open = key_line(line).and_then(|(_, value)| scan(Open::default(), value));
                false
            }
        })
        .collect()
}

/// What a value leaves open at the end of a line: its bracket depth, and the quote of an unclosed multi-line string.
#[derive(Clone, Copy, Default)]
struct Open {
    depth: usize,
    string: Option<u8>,
}

/// The characters the scan of a value stops at: a comment, a string's quote, or a bracket.
const STOPS: [char; 7] = ['#', '"', '\'', '[', ']', '{', '}'];

/// `open` after reading `text`; None when the value is closed at its end.
fn scan(mut open: Open, text: &str) -> Option<Open> {
    let mut rest = text;
    loop {
        if let Some(quote) = open.string {
            let Some(after) = close_string(rest, quote, true) else { return Some(open) };
            (open.string, rest) = (None, after);
        }
        let Some(at) = rest.find(STOPS) else { return (open.depth > 0).then_some(open) };
        let c = rest.as_bytes()[at];
        rest = &rest[at + 1..];
        match c {
            b'#' => return (open.depth > 0).then_some(open),
            b'[' | b'{' => open.depth += 1,
            b']' | b'}' => open.depth = open.depth.saturating_sub(1),
            quote => (open.string, rest) = open_string(rest, quote),
        }
    }
}

/// The string `quote` opens, `rest` being the text after that quote: the quote when it opens a multi-line string,
/// with the text after its opening quotes; else None, with the text after the single-line string. A single-line
/// string cannot continue on the next line, so an unclosed one ends this line's scan, and brackets opened before it
/// stay open.
fn open_string(rest: &str, quote: u8) -> (Option<u8>, &str) {
    match rest.strip_prefix(if quote == b'"' { "\"\"" } else { "''" }) {
        Some(body) => (Some(quote), body),
        None => (None, close_string(rest, quote, false).unwrap_or("")),
    }
}

/// The text after the string that `rest` is inside closes, or None when it stays open to the end. A multi-line
/// string closes at its first run of three or more quotes; TOML counts up to two quotes before the closing three
/// as content, so the whole run, up to five, is taken.
fn close_string(rest: &str, quote: u8, multi_line: bool) -> Option<&str> {
    let bytes = rest.as_bytes();
    let width = if multi_line { 3 } else { 1 };
    let mut at = 0;
    while at < bytes.len() {
        if quote == b'"' && bytes[at] == b'\\' {
            at += 2;
        } else if bytes[at..].starts_with(&[quote; 3][..width]) {
            let run = if multi_line { bytes[at..].iter().take_while(|&&b| b == quote).count().min(5) } else { 1 };
            return Some(&rest[at + run..]);
        } else {
            at += 1;
        }
    }
    None
}
