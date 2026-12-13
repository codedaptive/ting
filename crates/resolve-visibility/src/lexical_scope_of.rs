//! `lexical_scope_of`: the function body that scopes a declaration.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use shared_model::NodeKind;

/// The lines (first, last) of the innermost function or method body that scopes the candidate, walking out through
/// its qualified name (`test_x::Request::has_perm` up to `test_x`), the container in the same file and holding the
/// candidate's lines (fork `lexicalScopeOf`). A method directly on a class is reached through its instances, so its
/// own parent stops the walk with no scope. `None` when nothing scopes it.
pub(crate) fn lexical_scope_of(
    candidate: &Node,
    ctx: &dyn ResolutionContext,
) -> Option<(u32, u32)> {
    let own = candidate.qualified_name.as_str();
    let parent = own.rsplit_once("::").map_or("", |(p, _)| p);
    let mut qn = own;
    while let Some((up, _)) = qn.rsplit_once("::") {
        qn = up;
        let container = ctx.get_nodes_by_qualified_name(qn).into_iter().find(|p| {
            p.file_path == candidate.file_path
                && matches!(p.kind, NodeKind::Function | NodeKind::Method)
                && p.start_line <= candidate.start_line
                && p.end_line >= candidate.end_line
        });
        let Some(container) = container else {
            continue;
        };
        if candidate.kind == NodeKind::Method && qn == parent {
            return None;
        }
        return Some((container.start_line, container.end_line));
    }
    None
}
