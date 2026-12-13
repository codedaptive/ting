//! `nearest_swift_members`: of the members a bare Swift call could mean, the nearest.

use crate::is_swift_member_kind::is_swift_member_kind;
use crate::owner_of::owner_of;
use shared_model::Node;
use shared_model::NodeKind;

/// Of the in-scope members a bare / `self.` / `super.` Swift call could mean, the nearest (fork
/// `nearestSwiftMembers`): the type's own, else its superclass's, by `hierarchy`'s distances. Alamofire's
/// `self.cancel()` in a DownloadRequest extension is DownloadRequest's override, not Request's. Candidates that are no
/// member of a type in the hierarchy stay; with fewer than two members at a distance, all stay.
pub(crate) fn nearest_swift_members(
    candidates: Vec<Node>,
    hierarchy: &[(String, usize)],
) -> Vec<Node> {
    let depth_of = |n: &Node| {
        let value = matches!(n.kind, NodeKind::Constant | NodeKind::Variable);
        if !is_swift_member_kind(n.kind) && !value {
            return None;
        }
        let owner = owner_of(n)?;
        hierarchy.iter().find(|(t, _)| t == owner).map(|(_, d)| *d)
    };
    let depths: Vec<usize> = candidates.iter().filter_map(depth_of).collect();
    if depths.len() < 2 {
        return candidates;
    }
    let nearest = depths.iter().copied().min();
    candidates
        .into_iter()
        .filter(|n| {
            let d = depth_of(n);
            d.is_none() || d == nearest
        })
        .collect()
}
