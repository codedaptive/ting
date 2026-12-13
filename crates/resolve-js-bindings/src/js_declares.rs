//! `js_declares`: whether JS/TS source declares a name with `const`, `let` or `var`, other than as an import.

use crate::is_js_regex_word_at::is_js_regex_word_at;
use crate::js_keyword_sites::js_keyword_sites;
use crate::js_name_at::js_name_at;
use resolve_framework_object_literal::skip_js_space;

/// Whether `text` holds the fork's `decl` pattern for `name` (`name-matcher.ts:14045-14048`) at a declaration site
/// (`VAR_DECL_SITE`, `13994`) whose value is not an import: `const name`, or a `{…}`/`[…]` destructuring holding
/// it, then an optional `= value` up to `;` or the line's end. A value read by `IMPORT_BINDING_VALUE` (`14021`),
/// `const { name } = require('./m')` or `= await import('./m')`, binds an import, not a shadow. Sites are tried in
/// order, resuming past each match as the fork's global search does (`14140-14148`).
pub(crate) fn js_declares(text: &str, name: &str) -> bool {
    let mut from = 0;
    for (at, start) in js_keyword_sites(text, &["const", "let", "var"]) {
        if at < from {
            continue;
        }
        let Some((end, value)) = declaration_at(text, start, name) else {
            continue;
        };
        from = end;
        if !value.is_some_and(is_import_value) {
            return true;
        }
    }
    false
}

/// From `start`, past `const\s+`: `name` or a destructuring holding it, then `\s*` and an optional `= value`. The
/// match's end and its value.
fn declaration_at<'a>(text: &'a str, start: usize, name: &str) -> Option<(usize, Option<&'a str>)> {
    let b = text.as_bytes();
    let after = if js_name_at(b, start, name) {
        start + name.len()
    } else if matches!(b.get(start), Some(b'{' | b'[')) {
        destructured_end(text, start + 1, name)?
    } else {
        return None;
    };
    let s = skip_js_space(text, after);
    if b.get(s) != Some(&b'=') {
        return Some((s, None));
    }
    let v = skip_js_space(text, s + 1);
    let end = text[v..].find([';', '\n']).map_or(text.len(), |e| v + e);
    Some((end, Some(&text[v..end])))
}

/// `[^;=]*?\bname(?![\w$])[^;=]*?[}\]]` from `from`: the end past the first closing bracket after the name.
fn destructured_end(text: &str, from: usize, name: &str) -> Option<usize> {
    let b = text.as_bytes();
    let run = text[from..].find([';', '=']).map_or(text.len(), |e| from + e);
    let at = text[from..run].match_indices(name).map(|(i, _)| from + i).find(|&at| {
        is_js_regex_word_at(b, at - 1) != is_js_regex_word_at(b, at) && js_name_at(b, at, name)
    })?;
    let close = b[at + name.len()..run].iter().position(|c| matches!(c, b'}' | b']'))?;
    Some(at + name.len() + close + 1)
}

/// The fork's `IMPORT_BINDING_VALUE` (`14021`): `^\s*(?:await\s+)?(?:require|import)\s*\(`.
fn is_import_value(value: &str) -> bool {
    let call_at = |at: usize| {
        ["require", "import"].iter().any(|callee| {
            let open = skip_js_space(value, at + callee.len());
            value[at..].starts_with(callee) && value.as_bytes().get(open) == Some(&b'(')
        })
    };
    let at = skip_js_space(value, 0);
    let awaited = skip_js_space(value, at + 5);
    (value[at..].starts_with("await") && awaited > at + 5 && call_at(awaited)) || call_at(at)
}
