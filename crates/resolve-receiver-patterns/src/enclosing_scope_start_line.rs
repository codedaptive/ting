//! `enclosing_scope_start_line`: where the function around a reference starts.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

/// The 1-based start line of the innermost function or method of the reference's language whose lines hold the
/// reference (fork `enclosingScopeStartLine`), or 1 when none does: the receiver scan starts there, so a same-named
/// variable of another function cannot type the receiver.
pub fn enclosing_scope_start_line(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> u32 {
    let mut start = 1;
    for n in ctx.shared_nodes_in_file(&r.file_path).iter() {
        if !matches!(n.kind, NodeKind::Function | NodeKind::Method) || n.language != r.language {
            continue;
        }
        if n.start_line <= r.line && n.end_line.max(n.start_line) >= r.line && n.start_line >= start
        {
            start = n.start_line;
        }
    }
    start
}
