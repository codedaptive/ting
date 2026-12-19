use std::collections::HashSet;

use super::{go_embedders, go_types::GoTypes};
use crate::synthesis::ScopedSynthesisGraph;
use ::shared::{EdgeKind, Language, Node, NodeKind};
use crate::synthesis::{LayerHeld, LayerReach, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;

pub(crate) fn go_implements_reach(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    held: &LayerHeld,
) -> LayerReach {
    if !held.nodes.iter().any(|node| node.language == Language::Go) {
        return LayerReach::default();
    }
    let scope = ScopedSynthesisGraph::new(graph, held, LayerReach::default());
    let types = GoTypes::new(&scope, ctx);
    let mut names = method_names(&types, &types.implementers);
    names.extend(held.nodes.iter()
        .filter(|node| node.language == Language::Go && node.kind == NodeKind::Method)
        .map(|method| method.name.clone()));
    let reach = LayerReach { nodes: matching_types(graph, names, true), files: Vec::new() };
    let scope = ScopedSynthesisGraph::new(graph, held, reach);
    let types = GoTypes::new(&scope, ctx);
    let wanted = method_names(&types, &types.interfaces);
    let mut nodes = types.interfaces;
    nodes.extend(matching_types(graph, wanted, false));
    LayerReach { nodes, files: Vec::new() }
}

fn method_names(types: &GoTypes, nodes: &[Node]) -> HashSet<String> {
    nodes.iter().flat_map(|node| types.method_names(&node.id).methods)
        .map(|key| key.rsplit('\0').next().unwrap_or_default().to_owned())
        .collect()
}

fn matching_types(graph: &dyn SynthesisGraph, names: HashSet<String>, interfaces: bool) -> Vec<Node> {
    let owners = names.into_iter().flat_map(|name| graph.nodes_by_name(&name))
        .filter(|node| node.language == Language::Go && node.kind == NodeKind::Method)
        .flat_map(|method| graph.edges_in(&method.id, &[EdgeKind::Contains]))
        .filter_map(|edge| graph.node_by_id(&edge.source))
        .filter(|owner| !interfaces || owner.kind == NodeKind::Interface)
        .collect();
    go_embedders(graph, owners).into_iter()
        .filter(|node| (node.kind == NodeKind::Interface) == interfaces)
        .collect()
}
