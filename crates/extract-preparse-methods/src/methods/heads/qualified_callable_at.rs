//! `qualified_callable_at`: the fork's `qualifiedCallableAt`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use super::super::lex::{ident_end, matching, skip_blank};
use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_regex;

/// The qualified name starting at `at` in `units` (`view` their `js_view`) that an argument list follows
/// (`Descriptor::file(`, `internal::ExtensionSet::Has(`, `Box<T>::get(`, `Matrix::operator()(`): its segments, a
/// segment's template arguments kept on it, and the offset of the `(`. None when no such name starts there, or it
/// has no `::`. A leading `::` is skipped; a destructor (`~Name`) ends the name.
pub(crate) fn qualified_callable_at(units: &[u16], view: &[u8], at: usize) -> Option<(Vec<String>, usize)> {
    static OPERATOR: LazyLock<Option<Regex>> =
        LazyLock::new(|| js_regex(r"^operator\s*(\(\s*\)|\[\s*\]|[^\s\w(]+|\w+)\s*\(", ""));
    let text = |a: usize, b: usize| String::from_utf16_lossy(&units[a..b]);
    let mut segments: Vec<String> = Vec::new();
    let mut j = at;
    if view[j..].starts_with(b"::") {
        j = skip_blank(view, j + 2);
    }
    loop {
        if view[j..].starts_with(b"operator") && !view.get(j + 8).is_some_and(|&b| is_word(b)) {
            let m = OPERATOR.as_ref()?.captures(&view[j..])?;
            let (whole, op) = (m.get(0)?, m.get(1)?);
            if segments.is_empty() {
                return None;
            }
            let symbol: Vec<u16> = (j + op.start()..j + op.end()).filter(|&k| !is_js_space(view[k])).map(|k| units[k]).collect();
            segments.push(format!("operator{}", String::from_utf16_lossy(&symbol)));
            return Some((segments, j + whole.end() - 1));
        }
        let tilde = view.get(j) == Some(&b'~');
        let start = if tilde { skip_blank(view, j + 1) } else { j };
        let end = ident_end(view, start)?;
        let word = text(start, end);
        segments.push(if tilde { format!("~{word}") } else { word });
        let mut k = skip_blank(view, end);
        if view.get(k) == Some(&b'<') && !tilde {
            let close = matching(view, k, b'<', b'>')?;
            if let Some(last) = segments.last_mut() {
                last.push_str(&text(k, close + 1));
            }
            k = skip_blank(view, close + 1);
        }
        if view[k..].starts_with(b"::") {
            if tilde {
                return None;
            }
            j = skip_blank(view, k + 2);
            continue;
        }
        return (view.get(k) == Some(&b'(') && segments.len() > 1).then_some((segments, k));
    }
}
