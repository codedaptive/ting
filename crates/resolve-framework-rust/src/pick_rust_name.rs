//! The fork's name heuristic with same-directory ranking disabled and Rust scope acceptance.

use resolve_visibility::is_name_pick_eligible;
use resolve_rust_scope::is_rust_name_in_scope;
use resolve_rust_context::RustCx;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{Node, NodeKind};

/// Shares eligibility with pick_by_name_and_kind, adding Rust scope acceptance and omitting
/// the same-directory rank: Rust siblings are separate modules.
pub(crate) fn pick_rust_name(
    r: &UnresolvedRef,
    kinds: &[NodeKind],
    dirs: &[&str],
    cx: RustCx,
) -> Option<String> {
    let candidates: Vec<Node> = cx.ctx.get_nodes_by_name(&r.reference_name).into_iter().filter(|node| {
        kinds.contains(&node.kind)
            && is_name_pick_eligible(node, r, cx.ctx)
            && is_rust_name_in_scope(node, r, cx)
    }).collect();
    candidates.iter().find(|node| node.file_path == r.file_path)
        .or_else(|| candidates.iter().find(|node| dirs.iter().any(|dir| node.file_path.contains(dir))))
        .or_else(|| candidates.first())
        .map(|node| node.id.clone())
}
