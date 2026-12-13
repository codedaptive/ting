//! `expression_end`: where an expression ends.

use std::collections::HashMap;

/// Where the expression starting at `from` ends (the fork's `expressionEnd`): its first `,` or `;` outside brackets,
/// or the bracket closing around it; the text's end when a bracket in it never closes.
pub fn expression_end(code: &[u8], from: usize, close: &HashMap<usize, usize>) -> usize {
    let mut i = from;
    while i < code.len() {
        match code[i] {
            b'(' | b'[' | b'{' => match close.get(&i) {
                Some(&end) => i = end,
                None => return code.len(),
            },
            b',' | b';' | b')' | b']' | b'}' => return i,
            _ => {}
        }
        i += 1;
    }
    code.len()
}
