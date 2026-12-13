use super::*;

#[test]
fn incoming_edges_sort_and_classify_questionable_calls() {
    let reads = Reads {
        nodes: vec![
            node("t", "function", "a", 1, 2),
            node("u", "function", "b", 1, 2),
            node("same", "function", "a", 1, 2),
            node("different", "function", "b", 1, 2),
            node("fuzzy", "function", "a", 1, 2),
        ],
        edges: vec![
            edge("same", "t", EdgeKind::Calls, Some("exact-match")),
            edge("fuzzy", "t", EdgeKind::Calls, Some("fuzzy")),
            edge("different", "t", EdgeKind::Calls, Some("exact-match")),
            edge("same", "t", EdgeKind::Contains, Some("fuzzy")),
            edge("same", "u", EdgeKind::Calls, None),
        ],
        ..Default::default()
    };
    let result = store_over(&reads).incoming_edges(&ids(&["t", "u"]), &["contains", "calls"]).unwrap();
    assert_eq!(
        result,
        vec![
            IncomingEdge {
                source: "different".into(),
                target: "t".into(),
                kind: "calls".into(),
                questionable: true
            },
            IncomingEdge { source: "fuzzy".into(), target: "t".into(), kind: "calls".into(), questionable: true },
            IncomingEdge { source: "same".into(), target: "t".into(), kind: "calls".into(), questionable: false },
            IncomingEdge {
                source: "same".into(),
                target: "t".into(),
                kind: "contains".into(),
                questionable: false
            },
            IncomingEdge { source: "same".into(), target: "u".into(), kind: "calls".into(), questionable: false },
        ]
    );
}

#[test]
fn empty_or_unknown_incoming_filter_never_reads_all_kinds() {
    let reads = Reads::default();
    let store = store_over(&reads);
    assert!(store.incoming_edges(&[], &["calls"]).unwrap().is_empty());
    assert!(store.incoming_edges(&ids(&["t"]), &[]).unwrap().is_empty());
    assert!(store.incoming_edges(&ids(&["t"]), &["unknown"]).unwrap().is_empty());
    assert_eq!(reads.edge_calls.get(), 0);
}

#[test]
fn nodes_by_ids_drops_missing_nodes_and_converts_fields() {
    let reads = Reads { nodes: vec![node("one", "method", "a.rs", 7, 19)], ..Default::default() };
    assert_eq!(
        store_over(&reads).nodes_by_ids(&ids(&["missing", "one"])).unwrap(),
        vec![BlastNode {
            id: "one".into(),
            name: "one".into(),
            kind: "method".into(),
            path: "a.rs".into(),
            span: "L7-L19".into(),
        }]
    );
}

#[test]
fn source_paths_include_all_kinds_and_drop_missing_sources() {
    let reads = Reads {
        nodes: vec![node("a", "function", "a.rs", 1, 1), node("b", "function", "b.rs", 1, 1)],
        edges: vec![
            edge("a", "t", EdgeKind::Calls, None),
            edge("a", "t", EdgeKind::Contains, None),
            edge("b", "t", EdgeKind::Imports, None),
            edge("missing", "t", EdgeKind::Returns, None),
        ],
        ..Default::default()
    };
    assert_eq!(
        store_over(&reads).incoming_source_paths(&ids(&["t", "none"])).unwrap(),
        HashMap::from([("t".into(), BTreeSet::from(["a.rs".into(), "b.rs".into()]))])
    );
}

#[test]
fn in_degree_counts_rows_of_every_kind_including_missing_sources() {
    let reads = Reads {
        edges: vec![
            edge("a", "t", EdgeKind::Calls, None),
            edge("a", "t", EdgeKind::Contains, None),
            edge("missing", "t", EdgeKind::Returns, None),
            edge("a", "u", EdgeKind::Imports, None),
        ],
        ..Default::default()
    };
    assert_eq!(
        store_over(&reads).in_degree(&ids(&["t", "u", "none"])).unwrap(),
        HashMap::from([("t".into(), 3), ("u".into(), 1)])
    );
}
