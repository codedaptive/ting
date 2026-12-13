//! `body_open_after`: the fork's `bodyOpenAfter`.

use ::source_files::js::index_of;
use super::super::lex::{ident_end, matching, skip_blank};

/// Whether `word` is an attribute macro's name: `^[A-Z][A-Z0-9]*_[A-Z0-9_]*$`.
fn is_macro_name(word: &[u8]) -> bool {
    let rest = &word[1.min(word.len())..];
    word.first().is_some_and(u8::is_ascii_uppercase)
        && rest.contains(&b'_')
        && rest.iter().all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// After a definition's parameter list (from `at` in `view`): the offset of its body's `{`, past the qualifiers it
/// may write (`const`, `noexcept(…)`, `override`, `&&`, an attribute, an attribute macro, a trailing return type).
/// None for anything else: a declaration (`;`), `= default`, a constructor's initializer list.
pub(crate) fn body_open_after(view: &[u8], at: usize) -> Option<usize> {
    let mut j = skip_blank(view, at);
    loop {
        let rest = view.get(j..).unwrap_or_default();
        match rest.first() {
            Some(b'{') => return Some(j),
            Some(b'&') => {
                j = skip_blank(view, j + if rest.get(1) == Some(&b'&') { 2 } else { 1 });
                continue;
            }
            _ => {}
        }
        if rest.starts_with(b"[[") {
            let close = index_of(view, b"]]", j + 2)?;
            j = skip_blank(view, close + 2);
            continue;
        }
        if rest.starts_with(b"->") {
            // A trailing return type runs to the body.
            let mut depth = 0i64;
            for (k, &d) in view.iter().enumerate().skip(j + 2) {
                match d {
                    b'(' | b'<' | b'[' => depth += 1,
                    b')' | b'>' | b']' => depth -= 1,
                    b'{' if depth <= 0 => return Some(k),
                    b';' if depth <= 0 => return None,
                    _ => {}
                }
            }
            return None;
        }
        let end = ident_end(view, j)?;
        let word = &view[j..end];
        let plain = matches!(word, b"const" | b"volatile" | b"override" | b"final");
        if !(plain || matches!(word, b"noexcept" | b"throw") || is_macro_name(word)) {
            return None;
        }
        j = skip_blank(view, end);
        if view.get(j) == Some(&b'(') && !plain {
            let close = matching(view, j, b'(', b')')?;
            j = skip_blank(view, close + 1);
        }
    }
}
