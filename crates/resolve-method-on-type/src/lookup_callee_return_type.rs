//! `lookup_callee_return_type`: the type a called function or method declares it returns.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

/// The declared return type (the node's `return_type`) of the callee `callee` names (fork `lookupCalleeReturnType`):
/// for `Class::method`, the method or function of the reference's language whose qualified name is that, ends with
/// it, or is a `::` suffix of it (the call may name the class with more or fewer namespaces than the node); for a bare
/// name, the first function of the name. Only nodes that carry a return type count.
pub(crate) fn lookup_callee_return_type(
    callee: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let parts: Vec<&str> = callee.split("::").filter(|p| !p.is_empty()).collect();
    let method = if callee.contains("::") {
        parts.last().copied().unwrap_or(callee)
    } else {
        callee
    };
    let candidates = ctx.get_nodes_by_name(method).into_iter().filter(|n| {
        matches!(n.kind, NodeKind::Method | NodeKind::Function)
            && n.language == r.language
            && n.return_type.as_deref().is_some_and(|t| !t.is_empty())
    });
    if !callee.contains("::") {
        return candidates
            .filter(|n| n.kind == NodeKind::Function)
            .find_map(|n| n.return_type);
    }
    let want = format!(
        "{}::{}",
        parts[..parts.len().saturating_sub(1)].join("::"),
        method
    );
    let tail = format!("::{want}");
    candidates
        .filter(|n| {
            n.qualified_name == want
                || n.qualified_name.ends_with(&tail)
                || want.ends_with(&format!("::{}", n.qualified_name))
        })
        .find_map(|n| n.return_type)
}
