//! `is_decisive_same_file_match`: is the best match THE definition in the call site's own file?

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// Whether `best` was picked because it is the one definition in the call site's own file, so the edge deserves a
/// same-file confidence rather than a directory-proximity one (fork `isDecisiveSameFileMatch`). Decisive only when
/// `best` is the ONLY same-file candidate; a member belongs to a type, module or namespace the caller is inside
/// (a method's owner always counts as such a scope; another kind's owner is judged unless the file declares the
/// owner as a function or method only); and `best` is not the caller itself.
pub(crate) fn is_decisive_same_file_match(
    best: &Node,
    r: &UnresolvedRef,
    candidates: &[&Node],
    ctx: &dyn ResolutionContext,
) -> bool {
    if best.file_path != r.file_path || best.id == r.from_node_id {
        return false;
    }
    if candidates
        .iter()
        .any(|c| c.id != best.id && c.file_path == r.file_path)
    {
        return false;
    }
    let Some(sep) = best.qualified_name.rfind("::").filter(|&i| i > 0) else {
        return best.kind != NodeKind::Method;
    };
    let owner = &best.qualified_name[..sep];
    if best.kind != NodeKind::Method {
        let declared: Vec<Node> = ctx
            .get_nodes_in_file(&best.file_path)
            .into_iter()
            .filter(|n| n.qualified_name == owner)
            .collect();
        if declared
            .iter()
            .all(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method))
        {
            return true;
        }
    }
    ctx.get_node_by_id(&r.from_node_id).is_some_and(|from| {
        from.qualified_name == owner || from.qualified_name.starts_with(&format!("{owner}::"))
    })
}
