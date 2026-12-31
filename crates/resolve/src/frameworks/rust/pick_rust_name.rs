use crate::frameworks::is_name_pick_eligible_with_rust::is_name_pick_eligible_with_rust;
use crate::rust::{scope::is_rust_name_in_scope, RustCx};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Node, NodeKind};

pub(super) fn pick_rust_name(
    r: &UnresolvedRef,
    kinds: &[NodeKind],
    dirs: &[&str],
    cx: RustCx,
) -> Option<String> {
    let named = cx.ctx.shared_nodes_by_name(&r.reference_name);
    let candidates: Vec<&Node> = named.iter().filter(|node| {
        kinds.contains(&node.kind)
            && is_name_pick_eligible_with_rust(node, r, cx.ctx, cx.memo)
            && is_rust_name_in_scope(node, r, cx)
    }).collect();
    candidates.iter().find(|node| node.file_path == r.file_path)
        .or_else(|| candidates.iter().find(|node| dirs.iter().any(|dir| node.file_path.contains(dir))))
        .or_else(|| candidates.first())
        .map(|node| node.id.clone())
}
