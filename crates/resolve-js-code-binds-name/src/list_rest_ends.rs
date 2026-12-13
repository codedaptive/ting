//! `list_rest_ends`: where a parameter list that names a name can go on to its `)`: the name's own type and default,
//! then the rest of the list (4fdda779 name-matcher.ts:14065-14066). `list_match_end.rs` reads the list up
//! to the name; `closes_list.rs` reads the `)` and what follows it.

use crate::chain_ends::chain_ends;
use crate::group_end::group_end;
use crate::param_part::param_part;
use resolve_framework_object_literal::skip_js_space as ws;

/// `(?:\s*\??\s*:PART*)?(?:\s*=PART*)?(?:\s*,(?:[^()]|PAREN)*)?`: every place the name's own type, default and the
/// rest of the list can end, in the order the backtracking regex tries them: each optional group present before
/// absent, and each repetition longest first.
pub(crate) fn list_rest_ends(text: &str, end: usize) -> Vec<usize> {
    let t = text.as_bytes();
    let q = ws(text, end);
    let colon = if t.get(q) == Some(&b'?') { ws(text, q + 1) } else { q };
    let mut typed = if t.get(colon) == Some(&b':') { chain_ends(text, colon + 1, 0, param_part) } else { Vec::new() };
    typed.reverse();
    typed.push(end);
    let mut rest = Vec::new();
    for x in typed {
        for d in then_optional(text, x, b'=', |s, k| chain_ends(s, k, 0, param_part)) {
            rest.extend(then_optional(text, d, b',', |s, k| {
                chain_ends(s, k, 0, |s, k| match *s.as_bytes().get(k)? {
                    b'(' => group_end(s.as_bytes(), k, b'(', b')'),
                    b')' => None,
                    _ => Some(k + 1),
                })
            }));
        }
    }
    rest
}

/// `(?:\s*<lead>REPEAT)?` after `x`: the repetition's ends longest first when `lead` follows the blanks, then `x`.
fn then_optional(text: &str, x: usize, lead: u8, repeat: impl Fn(&str, usize) -> Vec<usize>) -> Vec<usize> {
    let q = ws(text, x);
    let mut ends = if text.as_bytes().get(q) == Some(&lead) { repeat(text, q + 1) } else { Vec::new() };
    ends.reverse();
    ends.push(x);
    ends
}
