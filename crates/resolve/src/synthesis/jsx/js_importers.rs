use std::collections::{BTreeSet, HashSet};

use super::is_js_family;
use crate::synthesis::{LayerHeld, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::REEXPORT_MAX_DEPTH;
use ::shared::{EdgeKind, Node, NodeKind};

pub(crate) fn js_importers(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    held: &LayerHeld,
) -> BTreeSet<String> {
    let mut files = BTreeSet::new();
    let mut frontier = direct_sources(graph, &held.nodes);
    for depth in 0..=REEXPORT_MAX_DEPTH {
        if frontier.is_empty() {
            break;
        }
        for path in std::mem::take(&mut frontier) {
            if held.paths.contains(&path) || files.contains(&path) || !ctx.is_indexed_file(&path) {
                continue;
            }
            if depth < REEXPORT_MAX_DEPTH && ctx.read_file(&path).is_some_and(|text| may_forward(&text)) {
                let nodes = ctx.get_nodes_in_file(&path);
                frontier.extend(sources(graph, &nodes, &[EdgeKind::Imports]));
            }
            files.insert(path);
        }
    }
    files
}

fn direct_sources(graph: &dyn SynthesisGraph, nodes: &[Node]) -> BTreeSet<String> {
    let mut files = sources(graph, nodes, &[EdgeKind::Imports, EdgeKind::References, EdgeKind::Calls]);
    for target in nodes.iter().filter(|n| n.kind != NodeKind::File && is_js_family(n.language)) {
        files.extend(graph.nodes_by_name(&target.name).into_iter()
            .filter(|n| n.kind == NodeKind::Import && is_js_family(n.language))
            .map(|n| n.file_path));
    }
    files
}

fn sources(graph: &dyn SynthesisGraph, nodes: &[Node], kinds: &[EdgeKind]) -> BTreeSet<String> {
    if nodes.is_empty() {
        return BTreeSet::new();
    }
    let ids: Vec<_> = nodes.iter().map(|node| node.id.as_str()).collect();
    let edges = graph.edges_into(&ids, kinds);
    if edges.is_empty() {
        return BTreeSet::new();
    }
    let mut seen = HashSet::new();
    let sources: Vec<_> = edges.iter().map(|edge| edge.source.as_str()).filter(|id| seen.insert(*id)).collect();
    graph.nodes_by_ids(&sources)
        .into_iter()
        .filter(|node| is_js_family(node.language))
        .map(|node| node.file_path)
        .collect()
}

fn may_forward(text: &str) -> bool {
    text.split("export").skip(1).any(|tail| {
        let declaration = tail.trim_start();
        let binding = declaration.strip_prefix("default").unwrap_or(declaration).trim_start();
        !binding.starts_with("function ") && !binding.starts_with("class ")
    })
}
