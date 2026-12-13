//! `block_at`: the innermost `{…}` holding an offset.

use std::collections::HashMap;

/// The innermost `{…}` holding `offset`, as `(open, close)` (the fork's `blockAt`): the block open after the last
/// brace before `offset`; one that never closes runs to `code_len`. `None` outside every block.
pub fn block_at(
    events: &[usize],
    open_after: &[Option<usize>],
    close: &HashMap<usize, usize>,
    code_len: usize,
    offset: usize,
) -> Option<(usize, usize)> {
    let at = events.partition_point(|&e| e < offset);
    let open = (*open_after.get(at.checked_sub(1)?)?)?;
    Some((open, close.get(&open).copied().unwrap_or(code_len)))
}
