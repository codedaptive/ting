//! Collect one definition group's immediate callers or callees, with all list annotations.

use crate::{call_site_location, edge_label, NeighbourRows, NeighbourSide};
use graph::graph::traversal::{CallSiteDirection, GraphTraverser};
use shared::{Edge, Node};
use std::collections::HashMap;
use tool_support_project::IndexedProject;

/// The fork's collectors (src/mcp/tools.ts, 4fdda779): merge callers' sites across overloads, keeping
/// first-row labels and recursion. Callees keep declaration locations. Callers keep every call-site edge by caller id
/// in `sites`, and their `locations` are read from those edges. Read failures remain in the graph's error slot for
/// `neighbour_answer` to report on this call.
pub(crate) fn neighbour_nodes(project: &IndexedProject, group: &[Node], side: NeighbourSide) -> NeighbourRows {
    let traverser = GraphTraverser::new(project.graph());
    let direction = match side {
        NeighbourSide::Callers => CallSiteDirection::Callers,
        NeighbourSide::Callees => CallSiteDirection::Callees,
    };
    let mut found = NeighbourRows::default();
    let mut sites: HashMap<String, Vec<Edge>> = HashMap::new();
    for node in group {
        for hit in traverser.get_call_sites(&node.id, direction) {
            if let Some(known) = sites.get_mut(&hit.node.id) {
                if side == NeighbourSide::Callers {
                    known.extend(hit.edges);
                }
                continue;
            }
            if let Some(label) = edge_label(&hit.edges[0]) {
                found.labels.insert(hit.node.id.clone(), label);
            }
            if hit.recursive {
                found.recursive.insert(hit.node.id.clone());
            }
            sites.insert(hit.node.id.clone(), hit.edges);
            found.nodes.push(hit.node);
        }
    }
    if side == NeighbourSide::Callers {
        found.locations =
            found.nodes.iter().map(|node| (node.id.clone(), call_site_location(node, &sites[&node.id]))).collect();
        found.sites = sites;
    }
    found
}
