//! `cpp_code_scan`: the fork's `cppCodeScan`.

use std::collections::HashSet;

use ::extract_base::cppmacro::text::block_comment_end;
use ::extract_base::cppmacro::text::is_raw_string_prefix;
use ::extract_base::cppmacro::text::line_comment_end;
use ::extract_base::cppmacro::text::raw_string_end;
use ::source_files::js::index_of;
use super::super::lex::literal_close;
use ::source_files::js::is_js_space;
use ::source_files::js::is_word;

/// A raw string's delimiter for this scan: up to 16 units, none of them whitespace, `(`, `)`, `\` or `"`
/// (`/^[^\s()\\"]{0,16}$/`).
fn delimiter_ok(d: &[u8]) -> bool {
    d.len() <= 16 && d.iter().all(|&c| !is_js_space(c) && !matches!(c, b'(' | b')' | b'\\' | b'"'))
}

/// One pass over the C/C++ `units` (`view` their `js_view`), skipping comments and string, character and raw string
/// literals: the `[start, end)` of each preprocessor directive (with its `\` continuations), and, when `names` is
/// given, of each identifier among them in code. A `'` right after an identifier unit that ends no word read as one
/// (`1'000`) is a digit separator, no character literal.
pub(crate) fn cpp_code_scan(units: &[u16], view: &[u8], names: Option<&HashSet<String>>) -> (Vec<(usize, usize)>, Vec<(usize, usize)>) {
    let (mut directives, mut words) = (Vec::new(), Vec::new());
    let n = view.len();
    let mut line_start = true;
    let mut last_word: Option<(usize, usize)> = None;
    let mut i = 0;
    while i < n {
        let c = view[i];
        if c == b'\n' {
            line_start = true;
            i += 1;
        } else if matches!(c, b' ' | b'\t' | b'\r' | 0x0B | 0x0C) {
            i += 1;
        } else if c == b'/' && view.get(i + 1) == Some(&b'/') {
            i = line_comment_end(view, i);
        } else if c == b'/' && view.get(i + 1) == Some(&b'*') {
            i = block_comment_end(view, i + 2);
        } else if c == b'#' && line_start {
            let end = directive_end(view, i);
            directives.push((i, end));
            i = end;
        } else {
            line_start = false;
            if c == b'"' {
                let raw = last_word.filter(|&(s, e)| e == i && is_raw_string_prefix(&view[s..i]));
                i = raw
                    .and_then(|_| raw_string_end(units, view, i, delimiter_ok))
                    .unwrap_or_else(|| literal_close(view, i));
            } else if c == b'\'' {
                let separator = i > 0 && is_word(view[i - 1]) && last_word.is_none_or(|(_, e)| e != i);
                i = if separator { i + 1 } else { literal_close(view, i) };
            } else if is_word(c) {
                let j = i + 1 + view[i + 1..].iter().take_while(|&&b| is_word(b)).count();
                if c.is_ascii_alphabetic() || c == b'_' {
                    last_word = Some((i, j));
                    let name = std::str::from_utf8(&view[i..j]).unwrap_or_default();
                    if names.is_some_and(|names| names.contains(name)) {
                        words.push((i, j));
                    }
                }
                i = j;
            } else {
                i += 1;
            }
        }
    }
    (directives, words)
}

/// The end of the directive whose `#` is at `hash`: its newline (none before a `\`, a `\r` aside), past
/// `/* … */` comments, which may cross lines.
fn directive_end(view: &[u8], hash: usize) -> usize {
    let n = view.len();
    let mut j = hash + 1;
    while j < n {
        let d = view[j];
        if d == b'/' && view.get(j + 1) == Some(&b'*') {
            j = index_of(view, b"*/", j + 2).map_or(n - 1, |end| end + 1);
        } else if d == b'\n' {
            let mut k = j - 1;
            if view[k] == b'\r' {
                k -= 1;
            }
            if view[k] != b'\\' {
                break;
            }
        }
        j += 1;
    }
    j
}
