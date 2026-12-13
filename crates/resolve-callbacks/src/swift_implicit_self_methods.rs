//! `swift_implicit_self_methods`: the methods a bare Swift identifier may name through implicit `self`.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// The scope part of a qualified name: everything before its last `::`, unless that `::` opens the name.
fn scope_prefix(qualified_name: &str) -> Option<&str> {
    match qualified_name.rfind("::") {
        Some(sep) if sep > 0 => Some(&qualified_name[..sep]),
        _ => None,
    }
}

/// Keeps a method candidate only when it belongs to the type around the reference: its scope equals the from node's
/// scope, or either scope ends with `::` and the other, so an extension's `Holder::m` matches a nested
/// `Module::Holder::wire` and back. Without a from scope (top-level code, an unknown from node) there is no implicit
/// `self` and every method goes. Non-methods stay (fork `name-matcher.ts:1623-1650`).
pub(crate) fn swift_implicit_self_methods(
    candidates: Vec<Node>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Vec<Node> {
    let from = ctx.get_node_by_id(&r.from_node_id);
    let from_scope = from.as_ref().and_then(|n| scope_prefix(&n.qualified_name));
    candidates
        .into_iter()
        .filter(|n| {
            if n.kind != NodeKind::Method {
                return true;
            }
            match (from_scope, scope_prefix(&n.qualified_name)) {
                (Some(from), Some(method)) => {
                    method == from
                        || method.ends_with(&format!("::{from}"))
                        || from.ends_with(&format!("::{method}"))
                }
                _ => false,
            }
        })
        .collect()
}
