//! The first line break at or after an index, else the text's end (4fdda779 jsx-code.ts:76-79).

use crate::at::at;

pub fn line_end(src: &[char], mut k: usize) -> usize {
    while k < src.len() && !matches!(at(src, k), 10 | 13) {
        k += 1;
    }
    k
}
