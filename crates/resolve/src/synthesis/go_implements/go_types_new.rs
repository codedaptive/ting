
use std::collections::HashMap;

use ::resolve_base::context::ResolutionContext;
use ::shared::{EdgeKind, Language, Node, NodeKind};

use super::go_types::GoTypes;
use super::is_go_embedding;
use crate::synthesis::SynthesisGraph;

impl<'a> GoTypes<'a> {
    pub(super) fn new(graph: &'a dyn SynthesisGraph, ctx: &'a dyn ResolutionContext) -> GoTypes<'a> {
        let implementers = go_nodes(graph, &[NodeKind::Struct, NodeKind::TypeAlias]);
        let interfaces = go_nodes(graph, &[NodeKind::Interface]);
        let mut kinds: HashMap<_, _> = implementers.iter().chain(&interfaces)
            .map(|node| (node.id.clone(), node.kind)).collect();
        let mut pending: Vec<_> = kinds.keys().cloned().collect();
        let mut embeds: HashMap<String, Vec<String>> = HashMap::new();
        while let Some(id) = pending.pop() {
            for edge in graph.edges_out(&id, &[EdgeKind::Extends, EdgeKind::Implements]) {
                let target = kinds.get(&edge.target).copied().or_else(|| {
                    graph.node_by_id(&edge.target).filter(|node| node.language == Language::Go)
                        .map(|node| node.kind)
                        .filter(|kind| matches!(kind, NodeKind::Struct | NodeKind::TypeAlias | NodeKind::Interface))
                });
                let Some(kind) = target else { continue };
                let kind_of = |key: &str| kinds.get(key).copied().or(target);
                if !is_go_embedding(&edge, &kind_of) {
                    continue;
                }
                if let std::collections::hash_map::Entry::Vacant(entry) = kinds.entry(edge.target.clone()) {
                    pending.push(edge.target.clone());
                    entry.insert(kind);
                }
                embeds.entry(edge.source).or_default().push(edge.target);
            }
        }
        let mut ids: Vec<_> = implementers.iter().chain(&interfaces)
            .filter(|node| kinds.remove(&node.id).is_some())
            .map(|node| node.id.as_str())
            .collect();
        let first_embedded = ids.len();
        ids.extend(kinds.keys().map(String::as_str));
        ids[first_embedded..].sort_unstable();
        let outside = GoTypes::outside(graph, ctx, &ids);
        GoTypes {
            graph,
            ctx,
            implementers,
            interfaces,
            embeds,
            outside,
            own: Default::default(),
            arities: Default::default(),
            types: Default::default(),
            aliases: Default::default(),
            parameters: Default::default(),
        }
    }
}

fn go_nodes(graph: &dyn SynthesisGraph, kinds: &[NodeKind]) -> Vec<Node> {
    let mut nodes: Vec<Node> = kinds
        .iter()
        .flat_map(|kind| graph.nodes_of_kind(*kind))
        .filter(|n| n.language == Language::Go)
        .collect();
    nodes.sort_by(|a, b| (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id)));
    nodes
}
