use super::RustToken;
use super::TokenKind;

/// The deepest nesting of `(`, `[` and `{` in `tokens`, in one iterative pass. A stray close never takes the count
/// below zero, as grouping drops it.
pub(crate) fn bracket_depth(tokens: &[RustToken]) -> usize {
    let mut depth = 0usize;
    let mut deepest = 0;
    for token in tokens {
        match token.kind {
            TokenKind::Open(_) => {
                depth += 1;
                deepest = deepest.max(depth);
            }
            TokenKind::Close => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    deepest
}

/// The index of the last `<` or `<<` in `before` that later `>` and `>>` tokens do not fully close, including a
/// `<<` whose second half alone a later `>` closes (`Mask<<u8 as Bits>::Repr`). Any `<` counts, generic or
/// comparison; callers decide what it opens.
pub(crate) fn unclosed_angle(source: &str, before: &[RustToken]) -> Option<usize> {
    let mut closes = 0usize;
    for index in (0..before.len()).rev() {
        match &source[before[index].start..before[index].end] {
            ">" => closes += 1,
            ">>" => closes += 2,
            "<" if closes == 0 => return Some(index),
            "<<" if closes < 2 => return Some(index),
            "<" => closes -= 1,
            "<<" => closes -= 2,
            _ => {}
        }
    }
    None
}

/// `tokens` with each `Open` and everything up to its `Close` folded into one `Group`. A stray `Close` is dropped
/// and a group left open holds the tokens to the end, so unbalanced source still yields a tree.
pub(crate) fn group_rust_tokens(tokens: Vec<RustToken>) -> Vec<RustToken> {
    let mut top = Vec::new();
    let mut open: Vec<RustToken> = Vec::new();
    for token in tokens {
        match token.kind {
            TokenKind::Open(delimiter) => open.push(RustToken {
                kind: TokenKind::Group(delimiter),
                ..token
            }),
            TokenKind::Close => {
                if let Some(mut group) = open.pop() {
                    group.end = token.end;
                    place(&mut open, &mut top, group);
                }
            }
            _ => place(&mut open, &mut top, token),
        }
    }
    while let Some(group) = open.pop() {
        place(&mut open, &mut top, group);
    }
    top
}

fn place(open: &mut [RustToken], top: &mut Vec<RustToken>, token: RustToken) {
    match open.last_mut() {
        Some(group) => group.children.push(token),
        None => top.push(token),
    }
}
