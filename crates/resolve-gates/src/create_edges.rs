//! Build resolved edges and preserve the metadata of each target.

use crate::edge_metadata::edge_metadata;
use crate::promote_edge_kind::promote_edge_kind;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedRef;
use shared_model::Edge;

/// One edge per resolved reference, plus one per `also_targets` entry sharing the kind and confidence (fork
/// `createEdges`). The edge runs from the reference's node, at its line and column; its kind is
/// `promote_edge_kind`'s and its metadata `edge_metadata`'s.
pub fn create_edges(ctx: &dyn ResolutionContext, resolved: &[ResolvedRef]) -> Vec<Edge> {
    let mut edges = Vec::new();
    for m in resolved {
        let kind = promote_edge_kind(m, ctx);
        let primary = (&m.target_node_id, m.metadata.as_ref());
        let others = m
            .also_targets
            .iter()
            .map(|t| (&t.target_node_id, t.metadata.as_ref()));
        for (target, metadata) in std::iter::once(primary).chain(others) {
            edges.push(Edge {
                source: m.original.from_node_id.clone(),
                target: target.clone(),
                kind,
                metadata: Some(edge_metadata(m, metadata, kind)),
                line: Some(m.original.line),
                column: Some(m.original.column),
                provenance: None,
            });
        }
    }
    edges
}
