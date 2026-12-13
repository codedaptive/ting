//! `nearest_dart_members`: of the members a bare Dart call could mean, the nearest.

use crate::dart_hierarchy_at::dart_hierarchy_at;
use crate::dart_member_depth::dart_member_depth;
use crate::is_dart_member::is_dart_member;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Of the members a bare Dart call could mean, the nearest (fork `nearestDartMembers`, `name-matcher.ts:5166-5172`):
/// with two or more members among the candidates, only the members at the least supertype distance from the classes
/// around the call (`dart_member_depth`; out of the hierarchy is farthest) stay, so a subclass's override, or the
/// class that implements what an interface only declares, wins: bloc's `emit(…)` in a `Cubit` is `BlocBase.emit`, not
/// the `Emittable` interface's. Candidates that are no members stay.
pub(crate) fn nearest_dart_members(candidates: Vec<Node>, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Vec<Node> {
    if candidates.iter().filter(|n| is_dart_member(n)).count() < 2 {
        return candidates;
    }
    let hierarchy = dart_hierarchy_at(r, ctx);
    // `u32::MAX` is the fork's Infinity: no real depth comes near it.
    let depths: Vec<Option<u32>> = candidates
        .iter()
        .map(|n| is_dart_member(n).then(|| dart_member_depth(n, &hierarchy, ctx).unwrap_or(u32::MAX)))
        .collect();
    let nearest = depths.iter().flatten().min().copied();
    candidates
        .into_iter()
        .zip(depths)
        .filter(|(_, depth)| depth.is_none() || *depth == nearest)
        .map(|(n, _)| n)
        .collect()
}
