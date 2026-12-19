use std::collections::HashMap;

use ::shared::Edge;
use ::shared::EdgeKind;

use super::in_near_order::in_near_order;
use super::store_graph::StoreGraph;

pub(super) fn cross_file_paths(graph: &StoreGraph, file_path: &str, outgoing: bool) -> Vec<String> {
    let store = graph.store();
    let nodes = graph.settle(store.nodes_by_file(file_path), Vec::new());
    let near: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    if near.is_empty() {
        return Vec::new();
    }
    let kinds: Vec<EdgeKind> = EdgeKind::ALL
        .iter()
        .copied()
        .filter(|k| *k != EdgeKind::Contains)
        .collect();
    let read = if outgoing {
        store.edges_out_of(&near, &kinds)
    } else {
        store.edges_into(&near, &kinds)
    };
    let mut edges = graph.settle(read, Vec::new());
    in_near_order(&mut edges, &near, outgoing);
    let far_end = |e: &Edge| {
        if outgoing {
            e.target.clone()
        } else {
            e.source.clone()
        }
    };
    let far: Vec<String> = edges.iter().map(far_end).collect();
    let far_refs: Vec<&str> = far.iter().map(String::as_str).collect();
    let far_files: HashMap<String, String> = graph
        .settle(store.nodes_by_ids(&far_refs), Vec::new())
        .into_iter()
        .map(|n| (n.id, n.file_path))
        .collect();
    let mut paths: Vec<String> = Vec::new();
    for id in &far {
        if let Some(path) = far_files.get(id) {
            if path != file_path && !paths.contains(path) {
                paths.push(path.clone());
            }
        }
    }
    paths
}
