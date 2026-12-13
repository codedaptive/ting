//! `closes_list`: a parameter list's `)`, a return type and the body or arrow (4fdda779 name-matcher.ts:14066, its
//! return type replaced as :13794-13795 does).

use crate::chain_ends::chain_ends;
use crate::group_end::group_end;
use resolve_framework_object_literal::skip_js_space as ws;

/// `\)\s*(?::(?:[^=;{}()\n]|PARAM_BRACE)*)?(?:=>|\{)` at `p`: where the match ends, past the `=>` or `{` that
/// follows the list's `)` and a return type that stays on its line; `None` when it does not match. The return type
/// is greedy, so the regex ends at the last place in it where `=>` or `{` starts.
pub(crate) fn closes_list(text: &str, p: usize) -> Option<usize> {
    let t = text.as_bytes();
    if t.get(p) != Some(&b')') {
        return None;
    }
    let r = ws(text, p + 1);
    let mut bodies = vec![r];
    if t.get(r) == Some(&b':') {
        bodies.extend(chain_ends(text, r + 1, 0, |s, k| {
            match *s.as_bytes().get(k)? {
                b'{' => group_end(s.as_bytes(), k, b'{', b'}'),
                b'=' | b';' | b'}' | b'(' | b')' | b'\n' => None,
                _ => Some(k + 1),
            }
        }));
    }
    bodies.into_iter().rev().find_map(|x| match t.get(x..)? {
        [b'=', b'>', ..] => Some(x + 2),
        [b'{', ..] => Some(x + 1),
        _ => None,
    })
}
