use tool_explore_budget::ExploreAllocationCandidate;
use tool_explore_gather::ExploreGather;
use tool_explore_rank::RankedExplore;

pub(crate) fn explore_allocation_candidates(
    ranked: &RankedExplore,
    gather: &ExploreGather,
) -> Vec<ExploreAllocationCandidate> {
    ranked
        .files
        .iter()
        .map(|f| ExploreAllocationCandidate {
            path: f.path.clone(),
            score: f.meta.score,
            worth: if f.meta.pinned { 1.0 } else { f.meta.penalty },
            spine: f.meta.spine
                || f.nodes.iter().any(|n| gather.exact_ids.contains(&n.id))
                || gather.anchor_spans.contains_key(&f.path),
            pinned: f.meta.pinned,
            named: f.meta.named,
        })
        .collect::<Vec<_>>()
}
