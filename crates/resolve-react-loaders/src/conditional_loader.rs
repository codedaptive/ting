//! `conditional_loader`: the loader of a conditional's one loading branch (4fdda779 frameworks/react.ts:788-817).

use crate::loader_of::loader_of;
use resolve_framework_object_literal::match_bracket;
use resolve_framework_object_literal::skip_string;

/// SigNoz's `IS_DEV ? React.lazy(() => import(…)) : null`: the loader of the one branch that has one. `None` when
/// neither branch loads, or both do (the value is then one or the other), or `text` is no conditional.
pub(crate) fn conditional_loader(text: &str) -> Option<String> {
    let (yes, no) = conditional_branches(text)?;
    let loaders: Vec<String> = [yes, no].into_iter().filter_map(loader_of).collect();
    match <[String; 1]>::try_from(loaders) {
        Ok([loader]) => Some(loader),
        Err(_) => None,
    }
}

/// The two branches of a conditional expression, `test ? yes : no`; `None` for any other expression.
fn conditional_branches(text: &str) -> Option<(&str, &str)> {
    let b = text.as_bytes();
    let mut question = 0;
    let mut open = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' | b'`' => i = skip_string(text, i)?,
            b'{' | b'(' | b'[' => i = match_bracket(text, i)?,
            b'?' => {
                // `??` and `?.` are no conditional.
                let next = b.get(i + 1).copied();
                if next == Some(b'?')
                    || (next == Some(b'.') && !b.get(i + 2).is_some_and(u8::is_ascii_digit))
                {
                    i += 1;
                } else {
                    if open == 0 {
                        question = i;
                    }
                    open += 1;
                }
            }
            b':' if open > 0 => {
                open -= 1;
                if open == 0 {
                    return Some((&text[question + 1..i], &text[i + 1..]));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}
