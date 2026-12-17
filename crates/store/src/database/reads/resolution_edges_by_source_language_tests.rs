// codechi:test zit
//! Source-language selection keeps null provenance and dangling targets, not dangling sources.

mod integration {
    use ::shared::EdgeKind;
    use ::shared::Language;
    use ::shared::Provenance;
    use crate::database::test_store::edge;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::database::Store;
    use crate::database::StoreBatch;

    #[test]
    fn zit_resurrect_reads_source_language_filters_and_preserves_edge_context() {
        let (dir, store) = writer("source-language");
        let mut other = node("other", "other", "other.rs", 1);
        other.language = Language::Rust;
        let nodes = [node("s", "s", "s.ts", 1), other];
        let mut resolved = edge("s", "missing-target", EdgeKind::Imports, Some(2));
        resolved.provenance = Some(Provenance::TreeSitter);
        resolved.column = Some(7);
        resolved.metadata = Some(serde_json::Map::from_iter([(
            "refName".into(),
            "pkg.name".into(),
        )]));
        let mut heuristic = edge("s", "t", EdgeKind::Calls, Some(3));
        heuristic.provenance = Some(Provenance::Heuristic);
        let edges = [
            edge("s", "t", EdgeKind::Calls, Some(1)),
            resolved.clone(),
            heuristic,
            edge("s", "t", EdgeKind::Contains, Some(4)),
            edge("missing-source", "t", EdgeKind::Calls, Some(5)),
            edge("other", "s", EdgeKind::Calls, Some(6)),
        ];
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                ..StoreBatch::default()
            })
            .unwrap();
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        let before = reader.revision().unwrap();
        let found = reader
            .resolution_edges_by_source_language(Language::Typescript)
            .unwrap();
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|e| e.source_file_path == "s.ts"
            && e.source_language == Language::Typescript
            && e.edge_id > 0));
        assert!(found.iter().any(|e| e.edge == edges[0]));
        assert!(found.iter().any(|e| e.edge == resolved));
        let rust = reader
            .resolution_edges_by_source_language(Language::Rust)
            .unwrap();
        assert_eq!(rust.len(), 1);
        assert_eq!(rust[0].edge, edges[5]);
        assert!(reader
            .resolution_edges_by_source_language(Language::Python)
            .unwrap()
            .is_empty());
        assert_eq!(reader.revision().unwrap(), before);
    }
}
