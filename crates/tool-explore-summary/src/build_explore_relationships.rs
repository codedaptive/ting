//! Relationship metadata is tier-gated and preserves the subgraph's edge order; each edge's line carries its
//! uncertainty marks (`[name only]`, `[low confidence <n>]`; SPEC rule 49).
use graph::graph::traversal::Subgraph;
use shared::EdgeKind;
use tool_explore_diagnostics::ExploreOutputBudget;
pub(crate) fn build_explore_relationships(graph: &Subgraph, budget: ExploreOutputBudget) -> String {
    if !budget.include_relationships {
        return String::new();
    }
    let mut groups: Vec<(EdgeKind, Vec<String>)> = Vec::new();
    for edge in &graph.edges {
        if edge.kind == EdgeKind::Contains {
            continue;
        }
        let (Some(source), Some(target)) = (graph.get(&edge.source), graph.get(&edge.target)) else {
            continue;
        };
        let line = format!(
            "- {} → {}{}",
            source.name,
            target.name,
            tool_explore_flow::flow_edge_marks(edge, source, target)
        );
        match groups.iter_mut().find(|(kind, _)| *kind == edge.kind) {
            Some((_, lines)) => lines.push(line),
            None => groups.push((edge.kind, vec![line])),
        }
    }
    if groups.is_empty() {
        return String::new();
    }
    let mut lines = vec!["**Relationships**".into(), String::new()];
    for (kind, edges) in groups {
        lines.push(format!("**{kind}:**"));
        lines.extend(edges.iter().take(budget.max_edges_per_relationship_kind).cloned());
        if edges.len() > budget.max_edges_per_relationship_kind {
            lines.push(format!("- ... and {} more", edges.len() - budget.max_edges_per_relationship_kind));
        }
        lines.push(String::new());
    }
    lines.join("\n")
}
