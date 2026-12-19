// codechi:test zut
use super::cold_graph_from_bundles::cold_graph_from_bundles;
use super::cold_search_nodes_tests::node;
use super::{FileBundle, FileOutcome};
use ::shared::{Edge, EdgeKind, FileRecord, Language, UnresolvedReference};

fn bundle(id: &str, path: Option<&str>) -> FileBundle {
    FileBundle {
        path: id.into(),
        outcome: FileOutcome::Indexed,
        nodes: vec![node(id, id, "a.rs", 1)],
        edges: vec![Edge {
            source: id.into(),
            target: "target".into(),
            kind: EdgeKind::Calls,
            metadata: None,
            line: None,
            column: None,
            provenance: None,
        }],
        references: vec![UnresolvedReference {
            from_node_id: id.into(),
            row_id: Some(99),
            file_path: path.map(String::from),
            language: path.map(|_| Language::Rust),
            ..Default::default()
        }],
        record: path.map(|path| FileRecord {
            path: path.into(),
            content_hash: "hash".into(),
            language: Language::Rust,
            size: 1,
            modified_at: 0,
            indexed_at: 0,
            node_count: 1,
            errors: None,
            test_level: Some("zut".into()),
            generated: None,
            reads_env: None,
        }),
        errors: vec![],
        text: Some("source".into()),
    }
}

#[test]
fn zut_cold_graph_from_bundles() {
    for (label, bundles, count, ids, files, references) in [
        ("empty", vec![], 0, vec![], vec![], vec![]),
        (
            "mixed",
            vec![bundle("b", None), bundle("a", Some("a.rs"))],
            2,
            vec!["b", "a"],
            vec![("a.rs", Some("zut"))],
            vec![
                ("b", Some(1), Some(""), Some(Language::Unknown)),
                ("a", Some(2), Some("a.rs"), Some(Language::Rust)),
            ],
        ),
    ] {
        let graph = cold_graph_from_bundles(bundles);
        assert_eq!(graph.bundles, count, "{label}");
        assert_eq!(graph.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ids, "{label}");
        assert_eq!(graph.edges.iter().map(|e| e.source.as_str()).collect::<Vec<_>>(), ids, "{label}");
        let records: Vec<_> = graph.files.iter().map(|f| (f.path.as_str(), f.test_level.as_deref())).collect();
        assert_eq!(records, files, "{label}");
        let refs: Vec<_> = graph.references.iter()
            .map(|r| (r.from_node_id.as_str(), r.row_id, r.file_path.as_deref(), r.language))
            .collect();
        assert_eq!(refs, references, "{label}");
    }
}
