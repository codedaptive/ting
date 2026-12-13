//! `rust_scopes_of`: a Rust file read for its bindings, once per memo.

use std::sync::Arc;

use resolve_rust_bindings::read_rust_scopes;
use resolve_rust_blocks::RustScopes;
use resolve_rust_context::RustCx;

/// `file_path` read for its blocks, functions and bindings (`read_rust_scopes`, the fork's `rustScopesOf`), once per
/// memo; `None` for a file the context cannot read.
pub fn rust_scopes_of(file_path: &str, cx: RustCx) -> Option<Arc<RustScopes>> {
    if let Some(hit) = cx.memo.scopes.get(file_path) {
        return hit;
    }
    let scopes = cx.ctx.read_file(file_path).map(|source| Arc::new(read_rust_scopes(&source)));
    cx.memo.scopes.put(file_path.to_string(), scopes)
}
