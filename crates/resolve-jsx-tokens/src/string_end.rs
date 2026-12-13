//! Where a string literal closes (4fdda779 jsx-code.ts:97-107).

use crate::at::at;

/// The quote closing the string opened at `start`, or `None` when the string doesn't close.
pub fn string_end(src: &[char], start: usize) -> Option<usize> {
    let quote = at(src, start);
    let mut k = start + 1;
    while k < src.len() {
        let c = at(src, k);
        if c == quote {
            return Some(k);
        }
        if c == 92 {
            k += if at(src, k + 1) == 13 && at(src, k + 2) == 10 {
                2
            } else {
                1
            };
        } else if c == 10 || c == 13 {
            return None;
        }
        k += 1;
    }
    None
}
