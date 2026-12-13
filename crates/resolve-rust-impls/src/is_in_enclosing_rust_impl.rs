//! `is_in_enclosing_rust_impl`: is a candidate declared in the `impl` or `trait` block around a reference?

use crate::rust_impl_line_at::rust_impl_line_at;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Whether `candidate` is declared in the same `impl` / `trait` block as `r`, at or below its header and above the
/// reference (the fork's `isInEnclosingRustImpl`).
pub fn is_in_enclosing_rust_impl(candidate: &Node, r: &UnresolvedRef, cx: RustCx) -> bool {
    let header = rust_impl_line_at(&r.file_path, r.line, cx);
    header > 0 && candidate.file_path == r.file_path && candidate.start_line >= header && candidate.start_line <= r.line
}
