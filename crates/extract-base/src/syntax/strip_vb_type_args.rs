//! VB.NET's generic arguments removed from a written type name: `List(Of Foo)` is `List`, `IBar(Of T)` is `IBar`
//! (4fdda779 tree-sitter.ts:8249 and languages/vbnet.ts:40, the replace `/\(\s*Of\b[^)]*\)/gi`; `\s` is
//! JavaScript's whitespace set and `\b` its ASCII word boundary).

use crate::syntax::is_js_whitespace;
/// `text` with every `(Of …)` group removed, up to the first `)` after it; a `(` that opens no such group stays.
pub fn strip_vb_type_args(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('(') {
        out.push_str(&rest[..open]);
        let group = &rest[open..];
        match type_args_len(group) {
            Some(len) => rest = &group[len..],
            None => {
                out.push('(');
                rest = &group[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The byte length of the `(Of …)` group `text` starts with: `(`, whitespace, `Of` in any case and not followed by
/// a word character, then everything to the first `)`.
fn type_args_len(text: &str) -> Option<usize> {
    let inner = text[1..].trim_start_matches(is_js_whitespace);
    let keyword = inner.get(..2).filter(|k| k.eq_ignore_ascii_case("of"))?;
    let tail = &inner[keyword.len()..];
    if tail.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let close = tail.find(')')?;
    Some(text.len() - tail.len() + close + 1)
}
