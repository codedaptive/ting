//! CLI aggregation of call-site results, preserving JavaScript Map order.

use super::collected_definition::CollectedDefinition;
use ::shared::Edge;
use ::shared::Node;
use ::graph::graph::traversal::CallSiteDirection;
use ::graph::graph::traversal::GraphTraverser;
use ::tool_support::project::IndexedProject;

/// Collects the call-site rows of `command` (`callers`, else callees) for each definition and their union.
pub(super) fn collect_graph_definitions(
    project: &IndexedProject,
    groups: Vec<Vec<Node>>,
    command: &str,
) -> (Vec<CollectedDefinition>, CollectedDefinition) {
    let traverser = GraphTraverser::new(project.graph());
    let direction = match command {
        "callers" => CallSiteDirection::Callers,
        _ => CallSiteDirection::Callees,
    };
    let mut collected = Vec::new();
    let mut union = CollectedDefinition::default();
    for group in groups {
        let mut entry = CollectedDefinition::default();
        for target in &group {
            for row in traverser.get_call_sites(&target.id, direction) {
                if row.recursive {
                    entry.recursive.insert(row.node.id.clone());
                }
                merge(&mut entry, &[row.node], &row.edges);
            }
        }
        merge(&mut union, &entry.nodes, &entry.edges);
        union.recursive.extend(entry.recursive.iter().cloned());
        entry.group = group;
        collected.push(entry);
    }
    (collected, union)
}

/// Nodes keyed by id; edges by source, target, kind, line and column, so distinct call sites stay apart.
fn merge(into: &mut CollectedDefinition, nodes: &[Node], edges: &[Edge]) {
    for node in nodes {
        match into.nodes.iter_mut().find(|kept| kept.id == node.id) {
            Some(kept) => *kept = node.clone(),
            None => into.nodes.push(node.clone()),
        }
    }
    for edge in edges {
        match into.edges.iter_mut().find(|kept| {
            kept.source == edge.source
                && kept.target == edge.target
                && kept.kind == edge.kind
                && kept.line == edge.line
                && kept.column == edge.column
        }) {
            Some(kept) => *kept = edge.clone(),
            None => into.edges.push(edge.clone()),
        }
    }
}
