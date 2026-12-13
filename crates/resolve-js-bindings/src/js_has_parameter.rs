//! `js_has_parameter`: whether JS/TS source declares a name as a parameter.

use crate::js_parameter_binds::js_parameter_binds;

/// How far back a name may sit from the `(` of its parameter list (fork `enclosingOpenParen`, `name-matcher.ts:14120`).
const PARAMETER_LIST_REACH: usize = 2000;

/// Whether some function or arrow in `text` takes `name` as a parameter (fork `bindsAtSites`, `14153-14161`): at each
/// mention of `name` followed as a parameter's name is, the `(` of the list it sits in is tried with
/// `js_parameter_binds`, a list the previous mention opened not again.
pub(crate) fn js_has_parameter(text: &str, name: &str) -> bool {
    let mut tried = None;
    let step = name.chars().next().map_or(1, char::len_utf8);
    let mut from = 0;
    while let Some(found) = text[from..].find(name) {
        let at = from + found;
        from = at + step;
        if !parameter_may_follow(text.as_bytes(), at + name.len()) {
            continue;
        }
        let Some(open) = enclosing_open_paren(text, at) else {
            continue;
        };
        if tried != Some(open) {
            tried = Some(open);
            if js_parameter_binds(text, open, name) {
                return true;
            }
        }
    }
    false
}

/// Fork `jsParameterMayFollow` (`13747-13752`): after ASCII blanks, `?`, `:`, `=`, `,`, `)` or a character past ASCII.
fn parameter_may_follow(b: &[u8], end: usize) -> bool {
    let after = end + b[end..].iter().take_while(|&&c| c == b' ' || (9..=13).contains(&c)).count();
    b.get(after).is_some_and(|&c| c >= 128 || matches!(c, b'?' | b':' | b'=' | b',' | b')'))
}

/// Fork `enclosingOpenParen` (`14118-14129`): the `(` of the parenthesized list `at` sits in, read back over balanced
/// groups; `None` inside a block, an object or an array, past a statement's `;`, or over 2000 characters back.
fn enclosing_open_paren(text: &str, at: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in text[..at].char_indices().rev().take(PARAMETER_LIST_REACH) {
        match c {
            ')' | ']' | '}' => depth += 1,
            '(' | '[' | '{' if depth == 0 => return (c == '(').then_some(i),
            '(' | '[' | '{' => depth -= 1,
            ';' if depth == 0 => return None,
            _ => {}
        }
    }
    None
}
