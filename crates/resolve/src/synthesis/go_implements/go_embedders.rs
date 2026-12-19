use std::collections::HashSet;

use super::is_go_embedding;
use crate::synthesis::SynthesisGraph;
use ::shared::{EdgeKind, Language, Node, NodeKind};

pub(crate) fn go_embedders(graph: &dyn SynthesisGraph, mut pending: Vec<Node>) -> Vec<Node> {
    let mut seen = HashSet::new();
    let mut reached = Vec::new();
    while let Some(node) = pending.pop() {
        if !go_type(&node) || !seen.insert(node.id.clone()) {
            continue;
        }
        for edge in graph.edges_in(&node.id, &[EdgeKind::Extends, EdgeKind::Implements]) {
            let Some(source) = graph.node_by_id(&edge.source).filter(go_type) else { continue };
            let kind = |id: &str| Some(if id == node.id { node.kind } else { source.kind });
            if is_go_embedding(&edge, &kind) {
                pending.push(source);
            }
        }
        reached.push(node);
    }
    reached
}

fn go_type(node: &Node) -> bool {
    node.language == Language::Go
        && matches!(node.kind, NodeKind::Struct | NodeKind::TypeAlias | NodeKind::Interface)
}
