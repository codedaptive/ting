//! Where a regex literal closes (4fdda779 jsx-code.ts:81-95).

use crate::at::at;

/// The `/` closing the regex literal opened at `start`, or `None` when it doesn't close on its line.
pub fn regex_end(src: &[char], start: usize) -> Option<usize> {
    let mut in_class = false;
    let mut k = start + 1;
    while k < src.len() {
        match at(src, k) {
            10 | 13 => return None,
            92 => {
                k += 1;
                if matches!(at(src, k), 10 | 13) {
                    return None;
                }
            }
            91 => in_class = true,
            93 => in_class = false,
            47 if !in_class => return Some(k),
            _ => {}
        }
        k += 1;
    }
    None
}
