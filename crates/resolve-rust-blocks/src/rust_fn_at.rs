//! `rust_fn_at`: the innermost function with a body around an offset.

use resolve_scope_data::RustFn;
use resolve_scope_data::RustScopes;

/// The innermost function with a body whose parameters-to-body span holds `offset` (both ends included), if any (the
/// fork's `rustFnAt`).
pub fn rust_fn_at(scopes: &RustScopes, offset: usize) -> Option<&RustFn> {
    let mut best: Option<&RustFn> = None;
    for f in &scopes.fns {
        if offset >= f.from && offset <= f.to && best.is_none_or(|b| f.from > b.from) {
            best = Some(f);
        }
    }
    best
}
