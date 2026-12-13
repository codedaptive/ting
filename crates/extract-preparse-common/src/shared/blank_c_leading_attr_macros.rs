//! `blank_c_leading_attr_macros`: the fork's `blankCLeadingAttrMacros`.

use ::source_files::js::is_js_space;
use ::source_files::js::is_line_start;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// Blank an unknown attribute macro in front of a function definition's return type, `SEC_ATTR UINT32
/// LostName(VOID) {` (#1211): tree-sitter-c reads the macro as the type and stores the parameter list as the name.
/// Keyed on structure: a line-leading ALL-CAPS token of at least three units followed by exactly the
/// `MACRO Ret name(` shape (two identifiers, `*` allowed between, then `(`). Calls (`MACRO name(`), directives and
/// multi-word builtin return types are left alone. C and C++ both run it.
pub fn blank_c_leading_attr_macros(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    let mut out = units.to_vec();
    let mut at = 0;
    while at < view.len() {
        if !is_line_start(&view, at) {
            at += 1;
            continue;
        }
        let mut i = at;
        while i < view.len() && (view[i] == b' ' || view[i] == b'\t') {
            i += 1;
        }
        let start = i;
        while i < view.len() && (view[i].is_ascii_uppercase() || view[i].is_ascii_digit() || view[i] == b'_') {
            i += 1;
        }
        if i - start < 3 || !view[start].is_ascii_uppercase() || !definition_follows(&view, i) {
            at += 1;
            continue;
        }
        for unit in &mut out[start..i] {
            *unit = u16::from(b' ');
        }
        at = i;
    }
    out
}

/// `\s+[A-Za-z_]\w*[\s*]+[A-Za-z_]\w*\s*\(` at `i`.
fn definition_follows(view: &[u8], i: usize) -> bool {
    let ident = |at: usize| view.get(at).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_');
    let mut j = i;
    while j < view.len() && is_js_space(view[j]) {
        j += 1;
    }
    if j == i || !ident(j) {
        return false;
    }
    let mut k = word_end(view, j);
    let sep = k;
    while k < view.len() && (is_js_space(view[k]) || view[k] == b'*') {
        k += 1;
    }
    if k == sep || !ident(k) {
        return false;
    }
    let mut p = word_end(view, k);
    while p < view.len() && is_js_space(view[p]) {
        p += 1;
    }
    view.get(p) == Some(&b'(')
}
