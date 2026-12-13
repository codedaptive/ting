//! `rust_method_owners`: types spanning multiple files need exactly one owner with the requested method.

use resolve_rust_calls::rust_owned_methods;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// `None` leaves cross-file ownership unread; same-file candidates retain the lookup's selection.
pub(crate) fn rust_method_owners(
    name: &str,
    method: &str,
    nodes: &[Node],
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<Vec<Node>> {
    let types: Vec<_> = nodes
        .iter()
        .filter(|n| matches!(n.kind, NodeKind::Struct | NodeKind::Enum | NodeKind::Union))
        .cloned()
        .collect();
    let files: std::collections::HashSet<_> = types.iter().map(|t| &t.file_path).collect();
    if types.len() <= 1 || files.len() <= 1 {
        return Some(types);
    }
    let having: Vec<_> = types
        .into_iter()
        .filter(|t| !rust_owned_methods(name, method, std::slice::from_ref(t), r, cx).is_empty())
        .collect();
    (having.len() == 1).then_some(having)
}
