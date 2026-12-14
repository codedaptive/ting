//! Store read ordering and file languages (fork 4fdda779, callback-synthesizer.ts's QueryBuilder reads).

use std::collections::BTreeSet;

use ::resolve_synthesis_graph::{StoreSynthesisGraph, SynthesisGraph};
use ::resolve_base_model::test_support::node;
use ::shared_model::{Edge, EdgeKind, FileRecord, Language, NodeKind};
use ::store::StoreBatch;

fn file(path: &str, language: Language) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: "hash".into(),
        language,
        size: 0,
        modified_at: 0,
        indexed_at: 0,
        node_count: 0,
        errors: None,
        generated: None,
    }
}

fn edge(source: &str, target: &str, kind: EdgeKind, line: Option<u32>) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line,
        column: None,
        provenance: None,
    }
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_store_reads_preserve_node_and_edge_orders_and_kind_filters", || {
        let temp = crate::support::temp_store("synthesis-store-order");
        let nodes = [
            node(
                "z",
                NodeKind::Function,
                "go",
                "z",
                "z.swift",
                Language::Swift,
                1,
            ),
            node(
                "y",
                NodeKind::Function,
                "go",
                "y",
                "a.swift",
                Language::Swift,
                3,
            ),
            node(
                "b",
                NodeKind::Function,
                "go",
                "b",
                "a.swift",
                Language::Swift,
                1,
            ),
            node(
                "a",
                NodeKind::Function,
                "go",
                "a",
                "a.swift",
                Language::Swift,
                1,
            ),
        ];
        let edges = [
            edge("z", "b", EdgeKind::References, Some(4)),
            edge("z", "b", EdgeKind::Calls, Some(3)),
            Edge {
                column: Some(2),
                ..edge("z", "b", EdgeKind::Calls, Some(1))
            },
            edge("z", "b", EdgeKind::Calls, Some(1)),
            edge("z", "b", EdgeKind::Calls, None),
            edge("z", "a", EdgeKind::Calls, Some(8)),
            edge("a", "b", EdgeKind::Calls, None),
        ];
        temp.store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                ..StoreBatch::default()
            })
            .unwrap();
        let stored = temp.store.nodes_by_kind(NodeKind::Function).unwrap();
        assert_eq!(
            stored
                .iter()
                .map(|node| node.id.as_str())
                .collect::<Vec<_>>(),
            ["a", "b", "y", "z"]
        );
        let graph = StoreSynthesisGraph::new(&temp.store);
        assert_eq!(graph.nodes_of_kind(NodeKind::Function), stored);
        assert_eq!(
            graph.nodes_by_name("go"),
            graph.nodes_of_kind(NodeKind::Function)
        );
        assert_eq!(graph.node_by_id("a"), Some(stored[0].clone()));
        assert!(graph.node_by_id("absent").is_none());
        assert_eq!(
            graph.edges_out("z", &[]),
            [
                edges[5].clone(),
                edges[4].clone(),
                edges[3].clone(),
                edges[2].clone(),
                edges[1].clone(),
                edges[0].clone()
            ]
        );
        assert_eq!(
            graph.edges_in("b", &[EdgeKind::References]),
            [edges[0].clone()]
        );
        assert_eq!(
            graph.edges_in("b", &[EdgeKind::Calls]),
            [
                edges[6].clone(),
                edges[4].clone(),
                edges[3].clone(),
                edges[2].clone(),
                edges[1].clone()
            ]
        );
        assert!(graph.edges_out("z", &[EdgeKind::Contains]).is_empty());
        assert!(graph.file_languages().is_empty());
        assert!(graph.errors.take().is_none());
    }),
    ("rit_languages_come_from_files_even_when_there_are_no_nodes", || {
        let temp = crate::support::temp_store("synthesis-store-languages");
        temp.store
            .write_batch(&StoreBatch {
                files: &[
                    file("a.swift", Language::Swift),
                    file("b.swift", Language::Swift),
                    file("lib.rs", Language::Rust),
                ],
                ..StoreBatch::default()
            })
            .unwrap();
        let graph = StoreSynthesisGraph::new(&temp.store);
        assert_eq!(
            graph.file_languages(),
            BTreeSet::from([Language::Rust, Language::Swift])
        );
        assert!(graph.errors.take().is_none());
    }),
];
