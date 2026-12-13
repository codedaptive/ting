//! `scan_expression`: the fork's `scanExpression` (`src/extraction/vue-template-calls.ts`).

use std::collections::HashSet;

use ::source_files::js::index_of;
use ::source_files::js::is_js_space;
use super::{is_ident_start, skip_regex, skip_string, skip_template_literal, ExprScan, PrevToken, VueTemplateCall};

/// Appends to `out` the calls in the template expression `s[start..end]` (a `js_view` of the masked component
/// file), in order: a small JavaScript lexer that names each call's callee the way a script-side call is named,
/// skipping strings, comments and regex literals, and reading into each template literal substitution (whose
/// calls go to `out` first). `outer` says which names the template binds (aliases and slot props in force); the
/// arrow and function parameters the expression binds join them as they are met. A call dropped as an object
/// literal's method is not appended.
pub(crate) fn scan_expression(
    s: &[u8],
    start: usize,
    end: usize,
    outer: &dyn Fn(&str) -> bool,
    out: &mut Vec<VueTemplateCall>,
) {
    let mut st = ExprScan {
        s,
        start,
        end,
        outer,
        params: HashSet::new(),
        found: Vec::new(),
        parens: Vec::new(),
        last_group: None,
        last_ident: None,
        function_pending: false,
        prev: PrevToken::Start,
    };
    let mut i = start;
    while i < end {
        let c = s[i];
        let next = s.get(i + 1).copied();
        if is_js_space(c) {
            i += 1;
        } else if c == b'"' || c == b'\'' {
            i = skip_string(s, i, end);
            st.prev = PrevToken::Operand;
        } else if c == b'`' {
            let params = st.params.clone();
            let local = |name: &str| params.contains(name) || outer(name);
            i = skip_template_literal(s, i, end, &mut |a, b| scan_expression(s, a, b, &local, out));
            st.prev = PrevToken::Operand;
        } else if c == b'/' && next == Some(b'/') {
            i = index_of(s, b"\n", i).filter(|&nl| nl <= end).unwrap_or(end);
        } else if c == b'/' && next == Some(b'*') {
            i = index_of(s, b"*/", i + 2).filter(|&close| close <= end).map_or(end, |close| close + 2);
        } else if c == b'/' && st.prev != PrevToken::Operand {
            i = skip_regex(s, i, end);
            st.prev = PrevToken::Operand;
        } else if c == b'/' {
            i += 1;
            st.prev = PrevToken::Start;
        } else if c.is_ascii_digit() || (c == b'.' && next.is_some_and(|b| b.is_ascii_digit())) {
            i += 1;
            while i < end && (s[i].is_ascii_alphanumeric() || s[i] == b'_' || s[i] == b'.') {
                i += 1;
            }
            st.prev = PrevToken::Operand;
        } else if is_ident_start(Some(&c)) {
            i = st.word(i);
        } else {
            i = st.punct(i);
        }
    }
    out.extend(st.found.into_iter().filter(|(_, dropped)| !dropped).map(|(call, _)| call));
}
