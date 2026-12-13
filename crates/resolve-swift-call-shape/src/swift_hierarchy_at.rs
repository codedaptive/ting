//! `swift_hierarchy_at`: the Swift types around a call and what they inherit, by distance.

use crate::is_swift_owner_kind::is_swift_owner_kind;
use crate::max_swift_types::MAX_SWIFT_TYPES;
use crate::swift_decl_of::swift_decl_of;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// The Swift types around a call (depth 0) and what they inherit or conform to, each at its distance, nearest first
/// (fork `swiftHierarchyAt`): the type and extension nodes of the reference's file whose lines hold it, by their last
/// name segment, then `swift_decl_of`'s supertypes breadth first.
pub(crate) fn swift_hierarchy_at(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Vec<(String, usize)> {
    let mut queue: Vec<(String, usize)> = ctx
        .shared_nodes_in_file(&r.file_path)
        .iter()
        .filter(|n| is_swift_owner_kind(n.kind) && n.start_line <= r.line && n.end_line >= r.line)
        .map(|n| (n.name.rsplit('.').next().unwrap_or(&n.name).to_string(), 0))
        .collect();
    let mut depths: Vec<(String, usize)> = Vec::new();
    let mut next = 0;
    while next < queue.len() && depths.len() < MAX_SWIFT_TYPES {
        let (name, depth) = queue[next].clone();
        next += 1;
        if depths.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let (supers, _) = swift_decl_of(&name, ctx);
        queue.extend(supers.into_iter().map(|s| (s, depth + 1)));
        depths.push((name, depth));
    }
    depths
}
