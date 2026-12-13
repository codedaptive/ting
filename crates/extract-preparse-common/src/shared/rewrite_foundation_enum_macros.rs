//! `rewrite_foundation_enum_macros`: the fork's `rewriteFoundationEnumMacros`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use super::super::mask::mask_cpp_code;
use ::source_files::js::blank_units;
use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_regex;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

const MACROS: [&[u8]; 7] =
    [b"NS_ENUM", b"NS_OPTIONS", b"NS_CLOSED_ENUM", b"NS_ERROR_ENUM", b"CF_ENUM", b"CF_OPTIONS", b"CF_CLOSED_ENUM"];

/// Rewrite a Foundation enum macro as the enum it declares, in place: `typedef NS_ENUM(NSInteger, Kind) {` becomes
/// `        enum               Kind  {`. The parser reads the macro as a broken typedef, so the enum and its values
/// were missing. The `typedef`, the rest of the macro's name, its parentheses and its first argument become spaces
/// (line endings kept), so every offset stays. Matched on `mask_cpp_code`, so the macro's own `#define` is left
/// alone. Shared by C, C++ and Objective-C.
pub fn rewrite_foundation_enum_macros(units: &[u16]) -> Vec<u16> {
    // The fork's quick test, on the source as written.
    static QUICK: LazyLock<Option<Regex>> =
        LazyLock::new(|| js_regex(r"\b(?:NS|CF)_[A-Z_]*(?:ENUM|OPTIONS)\s*\(", ""));
    let mut out = units.to_vec();
    if !QUICK.as_ref().is_some_and(|re| re.is_match(&js_view(units))) {
        return out;
    }
    let code = mask_cpp_code(units);
    let mut at = 0;
    while at < code.len() {
        if !(is_word(code[at]) && (at == 0 || !is_word(code[at - 1]))) {
            at += 1;
            continue;
        }
        match enum_macro_at(&code, at) {
            Some(m) => {
                if let Some(t) = m.typedef_end {
                    blank_units(&mut out, at, t, b"\r\n");
                }
                for (k, &b) in b"enum".iter().enumerate() {
                    out[m.macro_start + k] = u16::from(b);
                }
                blank_units(&mut out, m.macro_start + 4, m.macro_end, b"\r\n");
                blank_units(&mut out, m.open, m.comma + 1, b"\r\n");
                blank_units(&mut out, m.close, m.close + 1, b"\r\n");
                at = m.close + 1;
            }
            None => at += 1,
        }
    }
    out
}

struct EnumMacro {
    typedef_end: Option<usize>,
    macro_start: usize,
    macro_end: usize,
    open: usize,
    comma: usize,
    close: usize,
}

/// `(?:(typedef)(\s+))?(NS_ENUM|…)(\s*)\(([^(),]*),(\s*)([A-Za-z_]\w*)(\s*)\)` at the word start `at`.
fn enum_macro_at(code: &[u8], at: usize) -> Option<EnumMacro> {
    let skip = |mut i: usize| {
        while i < code.len() && is_js_space(code[i]) {
            i += 1;
        }
        i
    };
    let mut typedef_end = None;
    let mut macro_start = at;
    if code[at..].starts_with(b"typedef") && code.get(at + 7).is_some_and(|&b| is_js_space(b)) {
        typedef_end = Some(at + 7);
        macro_start = skip(at + 7);
    }
    let name = MACROS.iter().find(|m| code[macro_start..].starts_with(m))?;
    let macro_end = macro_start + name.len();
    let open = skip(macro_end);
    if code.get(open) != Some(&b'(') {
        return None;
    }
    let comma = open + 1 + code[open + 1..].iter().position(|&b| matches!(b, b'(' | b')' | b','))?;
    if code[comma] != b',' {
        return None;
    }
    let word = skip(comma + 1);
    if !code.get(word).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') {
        return None;
    }
    let close = skip(word_end(code, word));
    (code.get(close) == Some(&b')')).then_some(EnumMacro { typedef_end, macro_start, macro_end, open, comma, close })
}
