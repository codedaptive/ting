//! `arguments_at`: a call's arguments as text (fork 4fdda779, tier-synthesizer.ts:121-153).

use crate::close_paren::close_paren;
use crate::template_end::template_end;
use shared_text::is_js_whitespace as is_js_space;

/// The arguments of the call whose `(` is at `open`, split at depth-0 commas and trimmed; empty arguments are
/// dropped except the first, so `f()` gives `[""]`. `None` when the `(` never closes (4fdda779 :121-153).
pub(crate) fn arguments_at(s: &str, open: usize) -> Option<Vec<&str>> {
    let inner = &s[open + 1..close_paren(s, open)?];
    let b = inner.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            q @ (b'"' | b'\'') => {
                i += 1;
                while i < b.len() && b[i] != q {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'`' => i = template_end(inner, i),
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                out.push(&inner[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(&inner[start..]);
    Some(
        out.into_iter()
            .map(|arg| arg.trim_matches(is_js_space))
            .enumerate()
            .filter(|(index, arg)| !arg.is_empty() || *index == 0)
            .map(|(_, arg)| arg)
            .collect(),
    )
}
