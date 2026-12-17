//! `cross_file_paths`: the files a file depends on, or that depend on it, from three batched store reads.

use std::collections::HashMap;

use ::shared_model::Edge;
use ::shared_model::EdgeKind;

use super::in_near_order::in_near_order;
use super::store_graph::StoreGraph;

/// Distinct files at the far end of the edges of `file_path`'s nodes, `contains` edges and the file itself left out:
/// the targets' files when `outgoing` (the fork's `getDependencyFilePaths`), else the sources' (its
/// `getDependentFilePaths`). Listed first seen over the file's nodes in `nodes_by_file` order, each node's edges in
/// the store's read order (kind, then `edges.id`), which is the order the fork's plan walks them in. `InMemoryGraph`
/// lists them the same way: each node's edges sorted by kind only, insertion order kept. An edge whose far node is
/// not stored is skipped, as the fork's `JOIN` drops it.
///
/// The fork does this in one SQL join. The store has no join, so this composes reads it has: the file's nodes, their
/// edges in one batch (every kind but `contains`), and the far nodes in one batch.
pub(super) fn cross_file_paths(graph: &StoreGraph, file_path: &str, outgoing: bool) -> Vec<String> {
    let store = &graph.store;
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
