//! `stale_block`: the `Stale:` lines of an answer's stale files as a block that ends with a newline.

use crate::stale_file_lines;

/// `stale_file_lines(stale)` with a closing newline, or "" when `stale` is empty, so a caller can put it straight
/// before the lines that follow it.
pub fn stale_block(stale: &[String]) -> String {
    if stale.is_empty() {
        String::new()
    } else {
        format!("{}\n", stale_file_lines(stale))
    }
}
