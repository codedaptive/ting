use super::hidden_totals::HiddenTotals;
use crate::database::counts::GraphCounts;
use super::remaining::remaining;

pub(super) fn merged_hidden_graph(base: GraphCounts, hidden: &HiddenTotals, overlay: GraphCounts) -> GraphCounts {
    GraphCounts {
        nodes: remaining(base.nodes, hidden.nodes.values().sum()) + overlay.nodes,
        edges: remaining(base.edges, hidden.edges.values().sum()) + overlay.edges,
        files: remaining(base.files, hidden.files.values().sum()) + overlay.files,
        pending_references: remaining(base.pending_references, hidden.pending) + overlay.pending_references,
    }
}
