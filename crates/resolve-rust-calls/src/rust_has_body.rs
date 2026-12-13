//! `rust_has_body`: a trait method that provides a default body.

use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_context::RustCx;
use shared_model::Node;

/// Whether the scope reader records a body-bearing function whose `fn` starts within the method's source span.
/// Bare signatures and unreadable files yield false (the fork's `rustHasBody`).
pub(crate) fn rust_has_body(m: &Node, cx: RustCx) -> bool {
    let Some(scopes) = rust_scopes_of(&m.file_path, cx) else {
        return false;
    };
    let at = rust_node_offset(m, &scopes.line_starts, cx);
    let end = scopes
        .line_starts
        .get(usize::try_from(m.end_line).unwrap_or(0))
        .copied()
        .unwrap_or(scopes.code.len());
    scopes.fns.iter().any(|f| f.at >= at && f.at <= end)
}
