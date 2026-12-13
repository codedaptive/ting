//! `pair_brackets`: each opening bracket and the one closing it.

use std::collections::HashMap;

/// Each `(`, `[` and `{` of `code` → the offset of the bracket closing it (the fork's `pairBrackets`). A stray closer
/// (a macro's unbalanced tokens) closes nothing, and an opener nothing closes is left out.
pub fn pair_brackets(code: &str) -> HashMap<usize, usize> {
    let mut close = HashMap::new();
    let mut stack: Vec<(usize, u8)> = Vec::new();
    for (i, &c) in code.as_bytes().iter().enumerate() {
        let want = match c {
            b'(' | b'[' | b'{' => {
                stack.push((i, c));
                continue;
            }
            b')' => b'(',
            b']' => b'[',
            b'}' => b'{',
            _ => continue,
        };
        if stack.last().is_some_and(|&(_, open)| open == want) {
            if let Some((at, _)) = stack.pop() {
                close.insert(at, i);
            }
        }
    }
    close
}
