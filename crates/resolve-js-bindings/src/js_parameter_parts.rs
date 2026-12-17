//! `js_parameter_parts`: the run of a JS/TS parameter's type or default.

use crate::js_balanced_group::js_balanced_group;
use shared_text::is_js_whitespace as is_js_space;

/// The end of the longest run of the fork's `PARAM_PART`s from `at` (`name-matcher.ts:14036`), when it holds at
/// least `min` of them. Each `PART` has one parse, picked by its first character (`14028-14035`), so the run is read
/// greedily, and its longest end is the only one a `,` or `)` can follow: no `PART` starts with either.
pub(crate) fn js_parameter_parts(text: &str, at: usize, min: usize) -> Option<usize> {
    let mut i = at;
    let mut count = 0;
    while let Some(next) = part(text, i) {
        i = next;
        count += 1;
    }
    (count >= min).then_some(i)
}

/// One `PARAM_PART` at `i`: `=>`, `=`, a character other than `,(){}[]<>=`, a `<` or `>` spaced like an operator, or
/// a balanced `(…)`, `{…}`, `[…]` or `<…>`.
fn part(text: &str, i: usize) -> Option<usize> {
    let b = text.as_bytes();
    let space_after = || text.get(i + 1..).and_then(|rest| rest.chars().next()).is_some_and(is_js_space);
    match *b.get(i)? {
        b'=' => Some(if b.get(i + 1) == Some(&b'>') { i + 2 } else { i + 1 }),
        b'<' if space_after() => Some(i + 1),
        b'<' => angle(b, i),
        b'>' => (space_after() || b.get(i + 1) == Some(&b'=')).then_some(i + 1),
        b'(' => js_balanced_group(b, i, b'(', b')'),
        b'{' => js_balanced_group(b, i, b'{', b'}'),
        b'[' => js_balanced_group(b, i, b'[', b']'),
        b',' | b')' | b'}' | b']' => None,
        _ => Some(i + 1),
    }
}

/// A type-argument group `<…>` at `i`, two levels deep, where `=>` is an arrow and not a close (fork `PARAM_ANGLE`,
/// `14027`): the end past its `>`.
fn angle(b: &[u8], i: usize) -> Option<usize> {
    let mut j = i + 1;
    let mut inner = false;
    loop {
        match *b.get(j)? {
            b'=' if b.get(j + 1) == Some(&b'>') => j += 1,
            b'>' if !inner => return Some(j + 1),
            b'>' => inner = false,
            b'<' if !inner => inner = true,
            b'<' => return None,
            _ => {}
        }
        j += 1;
    }
}
