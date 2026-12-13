//! `go_block_at`: the innermost Go block holding an offset.

use crate::go_scope_index::GoScopeIndex;

/// The innermost `{…}` open just before `offset`, as `(open, close)`, its close the text's end when unclosed;
/// `None` outside every block (fork `goBlockAt`, `src/resolution/name-matcher.ts:3632-3642`).
pub(crate) fn go_block_at(index: &GoScopeIndex, offset: usize) -> Option<(usize, usize)> {
    let before = index.events.partition_point(|&event| event < offset);
    let open = (*index.open.get(before.checked_sub(1)?)?)?;
    Some((open, index.close.get(&open).copied().unwrap_or(index.code.len())))
}
