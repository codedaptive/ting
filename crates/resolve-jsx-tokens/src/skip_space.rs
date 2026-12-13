//! The first char at or after an index that is not white space (4fdda779 jsx-code.ts:66-69).

use crate::at::at;
use crate::is_space::is_space;

pub fn skip_space(src: &[char], mut k: usize) -> usize {
    while k < src.len() && is_space(at(src, k)) {
        k += 1;
    }
    k
}
