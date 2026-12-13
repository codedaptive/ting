//! Imports and exports contribute their definitions, not unresolved declaration stubs.
use graph::graph::reader::GraphReader;
use search::search::rank::SearchResult;
use shared::{EdgeKind, NodeKind};
use std::collections::HashSet;
use tool_support_project::IndexedProject;
pub(super) fn resolve_context_imports(project: &IndexedProject, results: Vec<SearchResult>) -> Vec<SearchResult> {
    let graph = project.graph();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for r in results {
        let kind = match r.node.kind {
            NodeKind::Import => EdgeKind::Imports,
            NodeKind::Export => EdgeKind::Exports,
            _ => {
                if seen.insert(r.node.id.clone()) {
                    out.push(r);
                }
                continue;
            }
        };
        for e in graph.outgoing_edges(&r.node.id, &[kind]) {
            if let Some(node) = graph.node_by_id(&e.target) {
                if seen.insert(node.id.clone()) {
                    out.push(SearchResult { node, score: r.score });
                }
            }
        }
    }
    out
}
