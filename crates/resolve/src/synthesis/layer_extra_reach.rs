use std::collections::BTreeSet;

use super::{is_synthesized_edge, LayerHeld, LayerReach, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;

pub(crate) fn layer_extra_reach(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    held: &LayerHeld,
    base_changed: &BTreeSet<String>,
) -> LayerReach {
    let mut paths = base_changed.clone();
    for node in &held.nodes {
        let incoming = graph.edges_in(&node.id, &[]).into_iter()
            .filter(is_synthesized_edge).map(|edge| edge.source);
        let outgoing = graph.edges_out(&node.id, &[]).into_iter()
            .filter(is_synthesized_edge).map(|edge| edge.target);
        paths.extend(incoming.chain(outgoing)
            .filter_map(|id| graph.node_by_id(&id))
            .map(|other| other.file_path));
    }
    let files: Vec<_> = paths.into_iter()
        .filter(|path| !held.paths.contains(path) && ctx.is_indexed_file(path))
        .collect();
    let nodes = files.iter().flat_map(|path| ctx.get_nodes_in_file(path)).collect();
    LayerReach { nodes, files }
}
