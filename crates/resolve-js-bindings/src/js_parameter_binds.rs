//! `js_parameter_binds`: whether a parenthesized list is a function's parameter list that declares a name.

use crate::js_balanced_group::js_balanced_group;
use crate::js_name_at::js_name_at;
use crate::js_parameter_parts::js_parameter_parts;
use resolve_framework_object_literal::skip_js_space;
use ::resolve_base::source_text::is_js_word_char;

/// A TypeScript parameter property's modifiers (fork `PARAM_MODIFIERS`, `name-matcher.ts:14038`).
const MODIFIERS: [&str; 5] = ["public", "private", "protected", "readonly", "override"];

/// Whether the list opening at the `(` at `open` declares `name` as a parameter and is followed by a function body
/// or an arrow (the fork's `param` pattern, `name-matcher.ts:14062-14067`, tried sticky at `open` as `bindsAtSites`
/// does, `14153-14161`). Every parameter before the name must itself read as one: an identifier (with modifiers or
/// `...`) or a destructuring, then an optional type or default (`js_parameter_parts`). The fork's regex is matched
/// here by hand: a type or default runs to its longest end, the only end a `,` or `)` can follow
/// (`js_parameter_parts`); only the modifiers, which parameter is the name and whether a type, default or later
/// parameters follow it are tried more than one way, and each parameter start is tried once.
pub(crate) fn js_parameter_binds(text: &str, open: usize, name: &str) -> bool {
    let b = text.as_bytes();
    if b.get(open) != Some(&b'(') || name.is_empty() {
        return false;
    }
    let mut todo = vec![skip_js_space(text, open + 1)];
    let mut seen = Vec::new();
    while let Some(at) = todo.pop() {
        if seen.contains(&at) {
            continue;
        }
        seen.push(at);
        if modifier_ends(text, at).into_iter().any(|m| js_name_at(b, m, name) && tail_closes(text, m + name.len())) {
            return true;
        }
        let commas = earlier_parameter_ends(text, at).into_iter().filter(|&e| b.get(e) == Some(&b','));
        todo.extend(commas.map(|e| skip_js_space(text, e + 1)));
    }
    false
}

/// Every end of `PARAM_MODIFIERS` from `at`: none, then after each `modifier\s+`.
fn modifier_ends(text: &str, at: usize) -> Vec<usize> {
    let mut ends = vec![at];
    let mut i = at;
    while let Some(kw) = MODIFIERS.iter().find(|kw| text.as_bytes()[i..].starts_with(kw.as_bytes())) {
        let next = skip_js_space(text, i + kw.len());
        if next == i + kw.len() {
            break;
        }
        i = next;
        ends.push(i);
    }
    ends
}

/// The ends of one earlier parameter from `at` (fork `14063-14064`): its head (modifiers, `...` and an identifier, or
/// a balanced `{…}` or `[…]`), then `\s*` and a `?:` type or an `=` default of at least one `PART`, else the end of
/// the `\s*`.
fn earlier_parameter_ends(text: &str, at: usize) -> Vec<usize> {
    let b = text.as_bytes();
    let mut heads: Vec<usize> = modifier_ends(text, at)
        .into_iter()
        .filter_map(|m| {
            let from = if b[m..].starts_with(b"...") { m + 3 } else { m };
            let end = from + b[from..].iter().take_while(|&&c| is_js_word_char(char::from(c))).count();
            (end > from).then_some(end)
        })
        .collect();
    heads.extend(js_balanced_group(b, at, b'{', b'}'));
    heads.extend(js_balanced_group(b, at, b'[', b']'));
    let typed_or_defaulted = |h: usize| {
        let s = skip_js_space(text, h);
        let colon = if b.get(s) == Some(&b'?') { skip_js_space(text, s + 1) } else { s };
        let typed = (b.get(colon) == Some(&b':')).then(|| js_parameter_parts(text, colon + 1, 1)).flatten();
        let defaulted = || (b.get(s) == Some(&b'=')).then(|| js_parameter_parts(text, s + 1, 1)).flatten();
        typed.or_else(defaulted).unwrap_or(s)
    };
    heads.into_iter().map(typed_or_defaulted).collect()
}

/// After the name: `(?:\s*\??\s*:PART*)?(?:\s*=PART*)?(?:\s*,(?:[^()]|PAREN)*)?\)\s*(?::[^=;{]*)?(?:=>|\{)`
/// (fork `14065-14067`): each end the type, the default and the rest can reach, tried for the `)` and the body.
fn tail_closes(text: &str, at: usize) -> bool {
    let b = text.as_bytes();
    let mut ends = typed_ends(text, at);
    let defaulted: Vec<usize> = ends.iter().filter_map(|&e| default_end(text, e)).collect();
    ends.extend(defaulted);
    let rests: Vec<usize> = ends.iter().filter_map(|&e| rest_end(text, e)).collect();
    ends.extend(rests);
    ends.into_iter().any(|e| b.get(e) == Some(&b')') && opens_body(text, e + 1))
}

/// `(?:\s*\??\s*:PART*)?` at `at`: `at` itself, and the end of a type when one follows.
fn typed_ends(text: &str, at: usize) -> Vec<usize> {
    let b = text.as_bytes();
    let s = skip_js_space(text, at);
    let colon = if b.get(s) == Some(&b'?') { skip_js_space(text, s + 1) } else { s };
    let typed = (b.get(colon) == Some(&b':')).then(|| js_parameter_parts(text, colon + 1, 0)).flatten();
    std::iter::once(at).chain(typed).collect()
}

/// `\s*=PART*` at `at`: the end of a default, when one follows.
fn default_end(text: &str, at: usize) -> Option<usize> {
    let s = skip_js_space(text, at);
    (text.as_bytes().get(s) == Some(&b'=')).then(|| js_parameter_parts(text, s + 1, 0)).flatten()
}

/// `\s*,(?:[^()]|PAREN)*` at `at`: after a `,`, the later parameters up to the list's `)` or the text's end.
fn rest_end(text: &str, at: usize) -> Option<usize> {
    let b = text.as_bytes();
    let s = skip_js_space(text, at);
    if b.get(s) != Some(&b',') {
        return None;
    }
    let mut i = s + 1;
    while let Some(next) = match b.get(i) {
        None | Some(b')') => None,
        Some(b'(') => js_balanced_group(b, i, b'(', b')'),
        Some(_) => Some(i + 1),
    } {
        i = next;
    }
    Some(i)
}

/// `\s*(?::[^=;{]*)?(?:=>|\{)` at `at`: a return type, then the arrow or the body.
fn opens_body(text: &str, at: usize) -> bool {
    let b = text.as_bytes();
    let mut i = skip_js_space(text, at);
    if b.get(i) == Some(&b':') {
        i += 1 + b[i + 1..].iter().take_while(|c| !matches!(c, b'=' | b';' | b'{')).count();
    }
    b[i..].starts_with(b"=>") || b.get(i) == Some(&b'{')
}
