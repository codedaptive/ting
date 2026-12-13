//! `blank_annotation_macro_calls`: the fork's `blankCppAnnotationMacroCalls`.

use super::is_c_return_type_macro;
use ::source_files::cpp::RawStrings;
use ::source_files::js::blank_units;
use ::source_files::js::is_js_space;
use ::source_files::js::is_line_start;
use ::source_files::js::js_view;
use ::source_files::js::quoted_paren_close;

/// Blank a line-leading ALL-CAPS macro call that decorates the declaration after it and carries no `;`: Unreal's
/// `UPROPERTY(…)`, `UFUNCTION(…)`, `GENERATED_BODY()`, redis's `REDIS_NO_SANITIZE("bounds")`. tree-sitter does not
/// know the macro, and in a big reflected class the errors collapse the whole class. Name-list-free and tight: the
/// macro is the first token on its line, its name is ALL-CAPS of at least three units, its parentheses balance
/// (literals skipped), and what follows starts a declaration (a letter, `_`, `~`, `#`); a statement call (`;`), an
/// initializer item or an expression is left alone. With `keep_c_return_types` (C), a column-0 macro that is the
/// return type of the function declared right after it (`CJSON_PUBLIC(char *) cJSON_Print(…)`) stays
/// (`is_c_return_type_macro`). Raw strings are masked while scanning, so a raw argument cannot unbalance it.
pub fn blank_annotation_macro_calls(units: &[u16], keep_c_return_types: bool) -> Vec<u16> {
    let raw = RawStrings::mask(units);
    let source = js_view(&raw.masked);
    if !(0..source.len()).any(|at| is_line_start(&source, at) && macro_call_at(&source, at).is_some()) {
        return units.to_vec();
    }
    let mut chars = raw.masked.clone();
    let mut at = 0;
    while at < source.len() {
        let Some((macro_start, open)) = macro_call_at(&source, at).filter(|_| is_line_start(&source, at)) else {
            at += 1;
            continue;
        };
        let Some(close) = quoted_paren_close(&source, open) else {
            at = open + 1;
            continue;
        };
        let end = close + 1;
        let mut j = end;
        while j < source.len() && is_js_space(source[j]) {
            j += 1;
        }
        let declaration_follows = source.get(j).is_some_and(|&c| c.is_ascii_alphabetic() || b"_~#".contains(&c));
        let return_type = keep_c_return_types && macro_start == at && is_c_return_type_macro(&source, at, open, end, j);
        if !declaration_follows || return_type {
            at = open + 1;
            continue;
        }
        blank_units(&mut chars, macro_start, end, b"\r\n");
        at = end;
    }
    raw.restore(chars)
}

/// `([ \t]*)([A-Z][A-Z0-9_]{2,})(\s*)\(` at `at`: where the macro starts, and its `(`.
fn macro_call_at(source: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut i = at;
    while i < source.len() && (source[i] == b' ' || source[i] == b'\t') {
        i += 1;
    }
    let start = i;
    if !source.get(i).is_some_and(u8::is_ascii_uppercase) {
        return None;
    }
    while i < source.len() && (source[i].is_ascii_uppercase() || source[i].is_ascii_digit() || source[i] == b'_') {
        i += 1;
    }
    if i - start < 3 {
        return None;
    }
    while i < source.len() && is_js_space(source[i]) {
        i += 1;
    }
    (source.get(i) == Some(&b'(')).then_some((start, i))
}
