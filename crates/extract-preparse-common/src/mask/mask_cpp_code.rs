//! `mask_cpp_code`: the fork's `maskCppCode`, the text the C++ macro scans match on.

use ::source_model::js::is_line_start;
use ::source_model::js::js_view;
use super::cpp_lexemes;

/// The `js_view` of `units` the macro scans match on, at the source's offsets: comments are spaces; a string or
/// character literal keeps its place as `0x01` units (a token, not space: a run of macros never reaches across a
/// literal); a preprocessor directive with its `\` continuation lines is spaces, so the `)` ending
/// `#if !defined(X)` closes no parameter list. Line endings stay everywhere. The fork memoizes the last mask; this
/// recomputes it, which gives the same text.
pub fn mask_cpp_code(units: &[u16]) -> Vec<u8> {
    let mut code = js_view(units);
    for (start, end, is_comment) in cpp_lexemes(&code.clone()) {
        let fill = if is_comment { b' ' } else { 0x01 };
        for b in &mut code[start..end] {
            if *b != b'\r' && *b != b'\n' {
                *b = fill;
            }
        }
    }
    let mut at = 0;
    while at < code.len() {
        if !is_line_start(&code, at) {
            at += 1;
            continue;
        }
        let mut i = at;
        while i < code.len() && (code[i] == b' ' || code[i] == b'\t') {
            i += 1;
        }
        if code.get(i) != Some(&b'#') {
            at += 1;
            continue;
        }
        while i < code.len() {
            if code[i] == b'\\' && code[i + 1..].starts_with(b"\r\n") {
                i += 3;
            } else if code[i] == b'\\' && code.get(i + 1) == Some(&b'\n') {
                i += 2;
            } else if code[i] == b'\r' || code[i] == b'\n' {
                break;
            } else {
                i += 1;
            }
        }
        for b in &mut code[at..i] {
            if *b != b'\r' && *b != b'\n' {
                *b = b' ';
            }
        }
        at = i.max(at + 1);
    }
    code
}
