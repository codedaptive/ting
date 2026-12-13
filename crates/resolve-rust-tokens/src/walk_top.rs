//! `walk_top`: walk a span over what lies outside brackets.

use std::collections::HashMap;

/// Walks `code` from `from` to `to` over what lies outside brackets (the fork's `walkTop`): `stop` sees each such
/// offset, a bracket opening a group too, and a true answer ends the walk there; past it a `(`, `[` or `{` group is
/// jumped over whole (to `to` when it does not close before `to`), and with `angles` so is a `<…>` one. Returns that
/// offset, or `to`.
pub fn walk_top(
    code: &[u8],
    from: usize,
    to: usize,
    close: &HashMap<usize, usize>,
    angles: bool,
    stop: &dyn Fn(usize) -> bool,
) -> usize {
    let mut depth = 0u32;
    let mut i = from;
    while i < to && i < code.len() {
        let c = code[i];
        if depth == 0 && stop(i) {
            return i;
        }
        if matches!(c, b'(' | b'[' | b'{') {
            match close.get(&i) {
                Some(&end) if end < to => {
                    i = end + 1;
                    continue;
                }
                _ => return to,
            }
        }
        let prev = if i > 0 { code[i - 1] } else { 0 };
        if angles && c == b'<' {
            depth += 1;
        } else if angles && c == b'>' && prev != b'-' && prev != b'=' && depth > 0 {
            depth -= 1;
        }
        i += 1;
    }
    to
}
