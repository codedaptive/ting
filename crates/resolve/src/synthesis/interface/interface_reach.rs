use crate::synthesis::go_implements::go_embedders;
use ::shared::{EdgeKind, Language, NodeKind};
use crate::synthesis::{LayerHeld, LayerReach, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;

pub(crate) fn interface_reach(
    graph: &dyn SynthesisGraph,
    _ctx: &dyn ResolutionContext,
    held: &LayerHeld,
) -> LayerReach {
    let mut bases = Vec::new();
    for node in &held.nodes {
        match node.kind {
            NodeKind::Method => bases.extend(graph.edges_in(&node.id, &[EdgeKind::Contains])
                .into_iter().filter_map(|edge| graph.node_by_id(&edge.source))),
            NodeKind::Class | NodeKind::Interface | NodeKind::Struct | NodeKind::Union
            | NodeKind::TypeAlias | NodeKind::Trait => bases.push(node.clone()),
            _ => {}
        }
    }
    let mut nodes = go_embedders(graph, bases.iter().filter(|base| base.language == Language::Go).cloned().collect());
    let protocols: Vec<_> = bases.iter()
        .filter(|base| base.language == Language::Swift && base.kind == NodeKind::Class)
        .flat_map(|base| graph.nodes_by_name(&base.name))
        .filter(|node| node.language == Language::Swift && node.kind == NodeKind::Interface)
        .collect();
    bases.extend(protocols);
    for base in bases {
        nodes.extend(graph.edges_in(&base.id, &[EdgeKind::Implements, EdgeKind::Extends])
            .into_iter().filter_map(|edge| graph.node_by_id(&edge.source)));
        nodes.push(base);
    }
    LayerReach { nodes, files: Vec::new() }
}
