//! `rust_block_at`: the innermost inline module around an offset.

use crate::rust_mod_block::RustModBlock;

/// The index of the innermost inline module whose braces hold `offset` (its `{` included), or `None` for the file's top
/// level (the fork's `rustBlockAt`). `blocks` are in source order.
pub fn rust_block_at(blocks: &[RustModBlock], offset: usize) -> Option<usize> {
    let mut at = None;
    for (i, b) in blocks.iter().enumerate() {
        if b.open > offset {
            break;
        }
        if offset < b.close {
            at = Some(i);
        }
    }
    at
}
