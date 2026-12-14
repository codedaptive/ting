use crate::cppmacro::text::{block_comment_end, line_comment_end};

// `number_end`: past a number, as the brace scanner reads one.

/// Past the number starting at `at` in `view` (a digit, or a `.` before one): identifier units and `.`, a digit
/// separator (`1'000'000`) before an identifier unit, and a sign after an exponent letter (`1e+5`, `0x1p-3`).
pub(crate) fn number_end(view: &[u8], at: usize) -> usize {
    let word_char = |c: u8| c.is_ascii_digit() || scope_word_end(&[c], 0).is_some();
    let mut j = at + 1;
    while j < view.len() {
        let d = view[j];
        if word_char(d) || d == b'.' {
            j += 1;
        } else if d == b'\'' && view.get(j + 1).is_some_and(|&e| word_char(e)) {
            j += 2;
        } else if (d == b'+' || d == b'-') && matches!(view[j - 1], b'e' | b'E' | b'p' | b'P') {
            j += 1;
        } else {
            break;
        }
    }
    j
}

// `quoted_end`: the brace scanner's `quotedEnd`.

/// Past the string or character literal whose quote is at `quote` in `view`: past its closing quote, or at the
/// newline that ends it unclosed (a `\` escapes the next unit, or a `\r\n` pair); the text's length when it runs
/// out.
pub(crate) fn quoted_end(view: &[u8], quote: usize) -> usize {
    let q = view[quote];
    let mut j = quote + 1;
    while j < view.len() {
        let c = view[j];
        if c == b'\\' {
            j += if view.get(j + 1) == Some(&b'\r') && view.get(j + 2) == Some(&b'\n') {
                3
            } else {
                2
            };
        } else if c == q {
            return j + 1;
        } else if c == b'\n' {
            return j;
        } else {
            j += 1;
        }
    }
    view.len()
}

// `scope_paren_end`: the brace scanner's `parenGroupEnd`.

/// Past the `(…)` group whose `(` is at `open` in `view`, nested groups and string and character literals inside
/// it skipped; None when it is not closed.
pub(crate) fn scope_paren_end(view: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut j = open;
    while j < view.len() {
        match view[j] {
            b'"' | b'\'' => j = quoted_end(view, j) - 1,
            b'(' => depth += 1,
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(j + 1);
                }
            }
            _ => {}
        }
        j += 1;
    }
    None
}

// `scope_word_end`: the brace scanner's `wordEnd`.

/// Whether `c` may start an identifier for the brace scanner: an ASCII letter, `_`, `$` or any non-ASCII unit.
fn is_word_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b'$' || c >= 0x80
}

/// The end of the identifier starting at `at` in `view` (its start units as `is_word_start` takes them, then those
/// and digits), or None when none starts there.
pub(crate) fn scope_word_end(view: &[u8], at: usize) -> Option<usize> {
    if !view.get(at).is_some_and(|&c| is_word_start(c)) {
        return None;
    }
    let mut j = at + 1;
    while view.get(j).is_some_and(|&c| is_word_start(c) || c.is_ascii_digit()) {
        j += 1;
    }
    Some(j)
}

// `is_scan_blank`: the brace scanner's `isBlank`.

/// Whether `c` is a blank the brace scanner steps over on a line: space, tab, `\r`, form feed or vertical tab (a
/// newline is read apart, as it ends a directive; the non-ASCII spaces count as identifier units there).
pub(crate) fn is_scan_blank(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | 0x0B | 0x0C)
}

// `skip_scope_blank`: the brace scanner's `skipBlank`.

/// Past the blanks (`is_scan_blank`), newlines and comments from `at` in `view`.
pub(crate) fn skip_scope_blank(view: &[u8], at: usize) -> usize {
    let mut i = at;
    while i < view.len() {
        let c = view[i];
        if is_scan_blank(c) || c == b'\n' {
            i += 1;
        } else if c == b'/' && view.get(i + 1) == Some(&b'/') {
            i = line_comment_end(view, i + 2);
        } else if c == b'/' && view.get(i + 1) == Some(&b'*') {
            i = block_comment_end(view, i + 2);
        } else {
            break;
        }
    }
    i
}
