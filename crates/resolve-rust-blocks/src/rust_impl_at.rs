//! `rust_impl_at`: the impl or trait body holding an offset.

use crate::rust_impl_block::RustImplBlock;
use crate::rust_scopes::RustScopes;

/// Innermost impl or trait, strictly inside its braces (fork `rustImplAt`).
pub fn rust_impl_at(scopes: &RustScopes, at: usize) -> Option<&RustImplBlock> {
    scopes
        .impls
        .iter()
        .filter(|b| at > b.from && at < b.to)
        .max_by_key(|b| b.from)
}
