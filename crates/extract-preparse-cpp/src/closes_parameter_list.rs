//! `closes_parameter_list`: the fork's `closesParameterList`.

use super::is_cpp_paren_keyword;
use ::source_files::js::is_js_space;
use ::source_files::js::is_word;

/// Whether the `)` at `code[close]` closes a function declarator's parameter list: the `(` it matches (within 4000
/// units, no `;`, `{` or `}` between) follows a function name or an `operator…`, not a keyword (`if (x)`), a cast
/// or an ALL-CAPS macro call.
pub(crate) fn closes_parameter_list(code: &[u8], close: usize) -> bool {
    let mut depth = 0i32;
    let mut open = None;
    let mut i = close as isize;
    while i >= 0 && close as isize - i < 4000 {
        match code[i as usize] {
            b')' => depth += 1,
            b'(' => {
                depth -= 1;
                if depth == 0 {
                    open = Some(i as usize);
                    break;
                }
            }
            b';' | b'{' | b'}' => return false,
            _ => {}
        }
        i -= 1;
    }
    let Some(open) = open else { return false };
    let before = &code[open.saturating_sub(200)..open];
    if names_operator(before) {
        return true;
    }
    let text = &before[..before.len() - before.iter().rev().take_while(|&&b| is_js_space(b)).count()];
    let run = text.iter().rev().take_while(|&&b| is_word(b)).count();
    let word = &text[text.len() - run..];
    let Some(first) = word.iter().position(|&b| b.is_ascii_alphabetic() || b == b'_') else { return false };
    let name = &word[first..];
    let all_caps = name[0].is_ascii_uppercase() && name.iter().all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
    !is_cpp_paren_keyword(name) && !all_caps
}

/// `\boperator\s*(?:\(\s*\)|\[\s*\]|[^\s\w()[\]]{1,3}|\s+[A-Za-z_][\w\s:<>*&]*)\s*$` anywhere in `before`.
fn names_operator(before: &[u8]) -> bool {
    (0..before.len()).any(|at| {
        if !before[at..].starts_with(b"operator") || (at > 0 && is_word(before[at - 1])) {
            return false;
        }
        let rest = &before[at + 8..];
        let ws = rest.iter().take_while(|&&b| is_js_space(b)).count();
        let t = &rest[ws..];
        let trimmed = &t[..t.len() - t.iter().rev().take_while(|&&b| is_js_space(b)).count()];
        let pair = |o: u8, c: u8| {
            trimmed.first() == Some(&o) && trimmed.last() == Some(&c) && trimmed.len() >= 2
                && trimmed[1..trimmed.len() - 1].iter().all(|&b| is_js_space(b))
        };
        let symbol = (1..=3).contains(&trimmed.len())
            && trimmed.iter().all(|&b| !is_js_space(b) && !is_word(b) && !b"()[]".contains(&b));
        let named = ws > 0
            && t.first().is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_')
            && t.iter().all(|&b| is_word(b) || is_js_space(b) || b":<>*&".contains(&b));
        pair(b'(', b')') || pair(b'[', b']') || symbol || named
    })
}
