//! Scope-aware selection for framework naming conventions.

use resolve_base_model::context::ResolutionContext;
use crate::is_name_pick_eligible::is_name_pick_eligible;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Node, NodeKind};

/// Same file, same directory, preferred folder, then the first eligible indexed declaration.
/// Preferred folders share one rank; index order, not the folder list's order, breaks ties.
pub fn pick_by_name_and_kind(
    r: &UnresolvedRef,
    kinds: &[NodeKind],
    preferred_dirs: &[&str],
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let named = ctx.shared_nodes_by_name(&r.reference_name);
    let candidates: Vec<&Node> = named
        .iter()
        .filter(|node| kinds.contains(&node.kind) && is_name_pick_eligible(node, r, ctx))
        .collect();
    let directory = r.file_path.rsplit_once('/').map_or("", |(dir, _)| dir);
    candidates
        .iter()
        .find(|node| node.file_path == r.file_path)
        .or_else(|| {
            candidates.iter().find(|node| {
                node.file_path.rsplit_once('/').map_or("", |(dir, _)| dir) == directory
            })
        })
        .or_else(|| {
            candidates.iter().find(|node| {
                preferred_dirs
                    .iter()
                    .any(|dir| node.file_path.contains(dir))
            })
        })
        .or_else(|| candidates.first())
        .map(|node| node.id.clone())
}
