//! `ts_call_ends_statement`: whether a TS/JS call's value is what its statement assigns.

use regex::Regex;
use std::sync::LazyLock;

/// How many lines, the call's own first, are read for its closing `)` (fork `name-matcher.ts:30422`).
const CALL_LINES: usize = 12;

// Fork `name-matcher.ts:30438`: a next line starting with one of these takes a member of what the call returns, or
// goes on with an operator (`.event`, `?.x`, `[0]`, `as T`). JavaScript's ASCII `\b` is `(?-u:\b)`. A compile error
// reads every next line as going on.
static GOES_ON: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^\s*(?:[.?\[(!,:|&+*/%<>=-]|as(?-u:\b)|satisfies(?-u:\b))"));

/// The byte offset of the quote closing the string `bytes[open]` opens, a backslash skipping the byte after it;
/// None when the line ends first.
fn string_end(bytes: &[u8], open: usize) -> Option<usize> {
    let mut close = open + 1;
    while close < bytes.len() && bytes[close] != bytes[open] {
        close += if bytes[close] == b'\\' { 2 } else { 1 };
    }
    (close < bytes.len()).then_some(close)
}

/// Whether nothing after the `)` closing the call at byte `close` of `lines[row]` takes from its value: the rest of
/// the line is empty or starts with `;`, and when empty the first non-blank of the next three lines does not start
/// with `GOES_ON` (fork :30434-30438; trimmed, so a CRLF line's `\r` is no rest).
fn ends_after(lines: &[String], row: usize, close: usize) -> bool {
    let rest = lines[row][close + 1..].trim();
    if !rest.is_empty() {
        return rest.starts_with(';');
    }
    lines
        .iter()
        .skip(row + 1)
        .take(3)
        .find(|l| !l.trim().is_empty())
        .is_none_or(|next| !GOES_ON.as_ref().map_or(true, |re| re.is_match(next)))
}

/// Whether the call whose `(` is at byte `open` of `lines[row]` ends its statement, so what it returns is what the
/// statement assigns (fork `tsCallEndsStatement`, `name-matcher.ts:30420-30443`): its `)` is found counting
/// parentheses from `open`, strings (`"`, `'`, `` ` ``) skipped, then `ends_after` decides. False when a string is
/// not closed on its line, or the call is still open after `CALL_LINES` lines or at the last line.
pub(crate) fn ts_call_ends_statement(lines: &[String], row: usize, open: usize) -> bool {
    let mut depth = 0usize;
    for (r, line) in lines.iter().enumerate().skip(row).take(CALL_LINES) {
        let bytes = line.as_bytes();
        let mut i = if r == row { open } else { 0 };
        while i < bytes.len() {
            match bytes[i] {
                b'"' | b'\'' | b'`' => match string_end(bytes, i) {
                    Some(close) => i = close,
                    None => return false,
                },
                b'(' => depth += 1,
                b')' if depth == 1 => return ends_after(lines, r, i),
                b')' => depth = depth.saturating_sub(1),
                _ => {}
            }
            i += 1;
        }
    }
    false
}
