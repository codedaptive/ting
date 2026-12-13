use tool_explore_budget::ExploreAllocation;
use tool_explore_diagnostics::ExploreDiagnostics;
use tool_explore_rank::RankedExplore;

pub(crate) fn observe_explore_selection(
    d: &mut ExploreDiagnostics,
    ranked: &RankedExplore,
    allocation: &ExploreAllocation,
) {
    d.set_low_value_filtered(ranked.grouped, ranked.past_low_value);
    d.set_score_floor(ranked.score_floor, ranked.past_floor);
    d.set_relevance_gate(ranked.max_graph, ranked.max_graph * 0.06, ranked.gate_applied, ranked.files.len());
    for f in &ranked.files {
        let mut meta = f.meta.clone();
        let mut kinds: Vec<(String, usize)> = Vec::new();
        for node in &f.nodes {
            let kind = node.kind.to_string();
            match kinds.iter_mut().find(|(k, _)| *k == kind) {
                Some((_, count)) => *count += 1,
                None => kinds.push((kind, 1)),
            }
        }
        kinds.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        meta.kinds = kinds.iter().map(|(kind, count)| format!("{kind}:{count}")).collect::<Vec<_>>().join(" ");
        d.note_candidate(&f.path, meta);
    }
    d.set_allocation(&allocation.allowances, &allocation.cliffed, allocation.cliff_at, allocation.pool);
}
