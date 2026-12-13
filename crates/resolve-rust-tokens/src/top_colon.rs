//! `top_colon`: a top-level `:` that is no part of a `::`.

use std::collections::HashMap;

use crate::walk_top::walk_top;

/// The first `:` between `from` and `to` outside brackets and `<…>` that is no half of a `::` (the fork's
/// `topColon`): what parts a parameter's pattern from its type.
pub fn top_colon(
    code: &[u8],
    from: usize,
    to: usize,
    close: &HashMap<usize, usize>,
) -> Option<usize> {
    let colon = |i: usize| {
        code[i] == b':' && code.get(i + 1) != Some(&b':') && (i == 0 || code[i - 1] != b':')
    };
    let at = walk_top(code, from, to, close, true, &colon);
    (at < to).then_some(at)
}
