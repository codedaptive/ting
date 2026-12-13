//! Where a JSX name starting at an index ends (4fdda779 jsx-code.ts:71-74).

use crate::at::at;
use crate::is_name_part::is_name_part;

pub fn name_end(src: &[char], mut k: usize) -> usize {
    while k < src.len() && is_name_part(at(src, k)) {
        k += 1;
    }
    k
}
