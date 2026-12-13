//! `split_top`: the spans of a span that top-level commas part.

use std::collections::HashMap;

use crate::walk_top::walk_top;

/// The spans of `code` between `from` and `to` that commas outside brackets part (with `angles`, outside `<…>` too),
/// a blank last span left out (the fork's `splitTop`).
pub fn split_top(
    code: &[u8],
    from: usize,
    to: usize,
    close: &HashMap<usize, usize>,
    angles: bool,
) -> Vec<(usize, usize)> {
    let mut parts = Vec::new();
    let mut start = from;
    loop {
        let comma = walk_top(code, start, to, close, angles, &|i| code[i] == b',');
        if comma >= to {
            break;
        }
        parts.push((start, comma));
        start = comma + 1;
    }
    let end = to.min(code.len());
    if start < end && code[start..end].iter().any(|c| !c.is_ascii_whitespace()) {
        parts.push((start, to));
    }
    parts
}
