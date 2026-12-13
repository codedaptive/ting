//! `rust_inner_block_at`: the innermost block of a read file around an offset.

use crate::block_at::block_at;
use crate::rust_scopes::RustScopes;

/// The innermost `{…}` of a file read by `read_rust_scopes` holding `offset`, as `(open, close)`; `None` outside every
/// block (the fork's `rustInnerBlockAt`).
pub fn rust_inner_block_at(scopes: &RustScopes, offset: usize) -> Option<(usize, usize)> {
    block_at(
        &scopes.events,
        &scopes.open_after,
        &scopes.close,
        scopes.code.len(),
        offset,
    )
}
