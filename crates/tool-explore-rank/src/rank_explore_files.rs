//! Composes relative floor, restart mass, signature-type rescue and pinned comparator stages, each in its own file.
use crate::{group_explore_files, RankedExplore};
use std::collections::HashSet;
use tool_explore_flow::ExploreFlow;
use tool_explore_gather::ExploreGather;
use tool_support_project::IndexedProject;
pub fn rank_explore_files(
    project: &IndexedProject,
    g: &mut ExploreGather,
    flow: &ExploreFlow,
    prefixes: Option<&[String]>,
) -> Result<RankedExplore, String> {
    let mut all = group_explore_files(project, g);
    let grouped = all.len();
    let (mut relevant, past_low_value, floor, past_floor) =
        crate::select_explore_rank_candidates(&all, &g.match_query);
    let mut terms = Vec::new();
    for t in g.match_query.to_lowercase().split_whitespace().filter(|t| t.len() >= 3) {
        if !terms.iter().any(|s| s == t) {
            terms.push(t.to_string());
        }
    }
    for f in &mut relevant {
        let hay = format!(
            "{} {}",
            f.path.to_lowercase(),
            f.nodes.iter().map(|n| n.name.to_lowercase()).collect::<Vec<_>>().join(" ")
        );
        f.meta.term_hits = terms.iter().filter(|t| hay.contains(t.as_str())).count();
    }
    let (entries, masses, max_graph) = crate::compute_explore_file_mass(g, &all);
    let mut central = relevant
        .iter()
        .filter(|f| f.meta.term_hits >= 1 && masses.get(&f.path).copied().unwrap_or(0.0) > 0.0)
        .collect::<Vec<_>>();
    central
        .sort_by(|a, b| masses[&b.path].total_cmp(&masses[&a.path]).then(b.meta.term_hits.cmp(&a.meta.term_hits)));
    let central = central.into_iter().take(2).map(|f| f.path.clone()).collect::<HashSet<_>>();
    let entry_files = g
        .subgraph
        .nodes()
        .iter()
        .filter(|n| entries.contains(&n.id))
        .map(|n| n.file_path.clone())
        .collect::<HashSet<_>>();
    let mut named_files = g
        .subgraph
        .nodes()
        .iter()
        .filter(|n| g.tier_ids.contains(&n.id))
        .map(|n| n.file_path.clone())
        .collect::<HashSet<_>>();
    let rescued = crate::rescue_explore_signature_types(
        project,
        g,
        &mut relevant,
        &all,
        &masses,
        max_graph,
        &mut named_files,
        prefixes,
    );
    for f in &mut relevant {
        f.meta.graph_score = masses.get(&f.path).copied().unwrap_or(0.0);
        f.meta.central = central.contains(&f.path);
        f.meta.entry = entry_files.contains(&f.path);
        f.meta.named = named_files.contains(&f.path);
        f.meta.spine = f.nodes.iter().any(|n| flow.chain.iter().any(|s| s.node.id == n.id));
    }
    let gated = relevant
        .iter()
        .filter(|f| {
            f.meta.pinned
                || f.meta.graph_score >= max_graph * 0.06
                || f.meta.central
                || f.meta.entry
                || rescued.contains(&f.path)
                || f.meta.term_hits >= 2
        })
        .cloned()
        .collect::<Vec<_>>();
    let gate_applied = max_graph > 0.0 && gated.len() >= 2;
    if gate_applied {
        relevant = gated;
    }
    let multiterm = std::env::var("CCTING_RANK_NO_MULTITERM").ok().as_deref() != Some("1");
    relevant.sort_by(|a, b| crate::compare_explore_files(a, b, &g.pinned, max_graph, multiterm));
    for (i, f) in relevant.iter_mut().enumerate() {
        f.meta.rank = i + 1;
        f.meta.nodes = f.nodes.len();
    }
    all.retain(|f| f.meta.score < floor && !relevant.iter().any(|r| r.path == f.path));
    all.sort_by(|a, b| b.meta.score.total_cmp(&a.meta.score));
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    Ok(RankedExplore {
        files: relevant,
        peripheral: all,
        grouped,
        past_low_value,
        past_floor,
        score_floor: floor,
        max_graph,
        gate_applied,
    })
}
