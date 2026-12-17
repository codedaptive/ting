//! Per-run method lists and Swift protocol extensions (4fdda779, callback-synthesizer.ts:1744-1776).

use std::collections::HashMap;

use resolve_synthesis_graph::SynthesisGraph;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};

pub(crate) fn interface_base_methods(
    graph: &dyn SynthesisGraph,
) -> impl FnMut(&Node) -> Vec<Node> + '_ {
    let mut methods_memo = HashMap::new();
    let mut protocol_memo = HashMap::<String, Vec<Node>>::new();
    move |base| {
        if base.language != Language::Swift || base.kind != NodeKind::Interface {
            return methods_of(graph, &mut methods_memo, &base.id);
        }
        if let Some(methods) = protocol_memo.get(&base.id) {
            return methods.clone();
        }
        let mut methods = methods_of(graph, &mut methods_memo, &base.id);
        // Swift extension nodes share the protocol name (4fdda779:1758-1773).
        for extension in graph
            .nodes_by_name(&base.name)
            .into_iter()
            .filter(|node| node.language == Language::Swift && node.kind == NodeKind::Class)
        {
            methods.extend(methods_of(graph, &mut methods_memo, &extension.id));
        }
        protocol_memo.insert(base.id.clone(), methods.clone());
        methods
    }
}

/// The methods `id` contains, read once per memo (4fdda779:1748-1757); go-promotions reads through it too.
pub(crate) fn methods_of(
    graph: &dyn SynthesisGraph,
    memo: &mut HashMap<String, Vec<Node>>,
    id: &str,
) -> Vec<Node> {
    memo.entry(id.into())
        .or_insert_with(|| {
            graph
                .edges_out(id, &[EdgeKind::Contains])
                .into_iter()
                .filter_map(|edge| graph.node_by_id(&edge.target))
                .filter(|node| node.kind == NodeKind::Method)
                .collect()
        })
        .clone()
}
