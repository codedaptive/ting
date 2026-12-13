//! `paren_group_end`: the fork's nested-parentheses regex pieces, matched by depth.

/// Past the `(…)` group at `open` when its parentheses nest at most `max_depth` deep, or None. With `max_depth` 2
/// this is the fork's `\((?:[^()]|\([^()]*\))*\)`, with 3 it is `\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)`: a group
/// nested deeper than that, or not closed, does not match. Every other unit (newlines too) may stand inside.
pub fn paren_group_end(text: &[u8], open: usize, max_depth: usize) -> Option<usize> {
    if text.get(open) != Some(&b'(') {
        return None;
    }
    let mut depth = 0usize;
    for (i, &c) in text.iter().enumerate().skip(open) {
        if c == b'(' {
            depth += 1;
            if depth > max_depth {
                return None;
            }
        } else if c == b')' {
            depth -= 1;
            if depth == 0 {
                return Some(i + 1);
            }
        }
    }
    None
}
