use std::collections::{BTreeSet, HashMap};

use shared::EdgeKind;

use crate::fake_store_reads::{edge, ids, node, Reads};
use tool_support_edges::{store_over, BlastNode, BlastStore, IncomingEdge};

#[test]
fn file_node_requires_file_kind_and_converts_span() {
    let reads = Reads {
        nodes: vec![node("file:a", "file", "a", 1, 24), node("file:b", "function", "b", 3, 8)],
        ..Default::default()
    };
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
    let reads = Reads {
        nodes: vec![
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
        ],
        ..Default::default()
    };
    let result = store_over(&reads).symbols_overlapping("a", 5, 10).unwrap();
    assert_eq!(result.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), vec!["early", "a", "z", "short"]);
    assert_eq!(result[0].span, "L2-L5");
}

#[path = "blast_store_over_blast_store_incoming.rs"]
mod incoming;
