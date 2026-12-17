use blast_store_api::{BlastNode, BlastStore, IncomingEdge};
use std::collections::{BTreeSet, HashMap};

use shared_model::EdgeKind;

use crate::rows::{edge, graph, ids, node};
use tool_support_edges::store_over;

#[test]
fn file_node_requires_file_kind_and_converts_span() {
    let reads = graph(&[node("file:a", "file", "a", 1, 24), node("file:b", "function", "b", 3, 8)], &[]);
    let store = store_over(&reads);
    assert_eq!(
        store.file_node("a").unwrap(),
        Some(BlastNode {
            id: "file:a".into(),
            name: "file:a".into(),
            kind: "file".into(),
            path: "a".into(),
            span: "L1-L24".into()
        })
    );
    assert_eq!(store.file_node("b").unwrap(), None);
    assert_eq!(store.file_node("missing").unwrap(), None);
}

#[test]
fn overlapping_symbols_filter_nonseeds_and_sort_start_end_id() {
    let reads = graph(&[
            node("z", "function", "a", 5, 10),
            node("short", "method", "a", 5, 6),
            node("a", "class", "a", 5, 10),
            node("early", "function", "a", 2, 5),
            node("outside", "function", "a", 11, 12),
            node("other", "function", "b", 5, 8),
            node("f", "file", "a", 1, 20),
            node("i", "import", "a", 5, 7),
            node("e", "export", "a", 5, 7),
            node("p", "parameter", "a", 5, 7),
            node("r", "route", "a", 5, 7),
        ], &[]);
    let result = store_over(&reads).symbols_overlapping("a", 5, 10).unwrap();
    assert_eq!(result.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), vec!["early", "a", "z", "short"]);
    assert_eq!(result[0].span, "L2-L5");
}

#[path = "blast_store_over_blast_store_incoming.rs"]
mod incoming;

#[test]
fn graph_satisfies_blast_contract() {
    use graph_api::FileWrites;
    use graph_data::StoreBatch;
    let reads = graph_memory::MemoryGraph::default();
    blast_store_api::contracts::blast_store(|nodes, edges| {
        let rows: Vec<_> = nodes.iter().map(|n| {
            let (start, end) = n.span[1..].split_once("-L").unwrap();
            node(&n.id, &n.kind, &n.path, start.parse().unwrap(), end.parse().unwrap())
        }).collect();
        let links: Vec<_> = edges.iter().map(|e| {
            edge(&e.source, &e.target, e.kind.parse().unwrap(), e.questionable.then_some("fuzzy"))
        }).collect();
        reads.write_batch(&StoreBatch { nodes: &rows, edges: &links, ..Default::default() }).unwrap();
        store_over(&reads)
    });
}
