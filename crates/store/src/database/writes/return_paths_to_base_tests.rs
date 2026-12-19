// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use shared::{EdgeKind, ReferenceKind};
    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::{EdgeKey, LayeredStore, StoreBatch};

    #[test]
    fn zit_return_paths_to_base_restores_rewritten_path_and_keeps_other_held_path() {
        let (dir, base) = writer("return-rewritten");
        base.write_batch(&StoreBatch {
            files: &[file("p", "base-p"), file("r", "base-r")],
            nodes: &[node("bp", "base", "p", 1), node("br", "other", "r", 1)],
            edges: &[edge("bp", "br", EdgeKind::Calls, Some(1)), edge("br", "bp", EdgeKind::Calls, Some(2))],
            references: &[reference("bp", "base-ref", "p")],
        }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        handle.delete_edges_by_key(&[EdgeKey::from(&edge("br", "bp", EdgeKind::Calls, Some(2)))]).unwrap();
        handle.write_batch(&StoreBatch {
            files: &[file("p", "layer-p"), file("q", "layer-q")],
            nodes: &[node("lp", "layer", "p", 1), node("lq", "keep", "q", 1)],
            edges: &[edge("lp", "br", EdgeKind::Calls, Some(3)), edge("lq", "lp", EdgeKind::Calls, Some(4)), edge("lq", "bp", EdgeKind::Calls, Some(5))],
            references: &[reference("lp", "layer-ref", "p")],
        }).unwrap();
        assert_eq!(handle.held_paths().unwrap(), BTreeSet::from(["p".into(), "q".into()]));
        assert_eq!(handle.file_by_path("p").unwrap().unwrap().content_hash, "layer-p");

        handle.return_paths_to_base(&["p"]).unwrap();

        assert_eq!(handle.file_by_path("p").unwrap().unwrap().content_hash, "base-p");
        assert_eq!(handle.nodes_by_file("p").unwrap().iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["bp"]);
        assert_eq!(handle.edges_out("bp", &[]).unwrap().iter().map(|e| e.target.as_str()).collect::<Vec<_>>(), ["br"]);
        assert!(handle.edges_out("lp", &[]).unwrap().is_empty());
        assert_eq!(handle.references_from("bp", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["base-ref"]);
        assert!(handle.references_from("lp", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().is_empty());
        assert_eq!(handle.edges_into(&["bp"], &[]).unwrap().iter().map(|e| e.source.as_str()).collect::<Vec<_>>(), ["br", "lq"]);
        assert!(handle.edges_into(&["lp"], &[]).unwrap().is_empty());
        assert_eq!(handle.file_by_path("q").unwrap().unwrap().content_hash, "layer-q");
        assert_eq!(handle.nodes_by_file("q").unwrap().iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["lq"]);
        assert_eq!(handle.held_paths().unwrap(), BTreeSet::from(["q".into()]));
    }

    #[test]
    fn zit_return_paths_to_base_reopens_base_edge_into_held_path() {
        let (dir, base) = writer("return-held-target");
        let stamped = |target: &str, name: &str, line| shared::Edge {
            metadata: serde_json::json!({"refName": name}).as_object().cloned(),
            ..edge("bp", target, EdgeKind::Calls, Some(line))
        };
        base.write_batch(&StoreBatch {
            files: &[file("p", "base-p"), file("q", "base-q"), file("r", "base-r")],
            nodes: &[node("bp", "caller", "p", 1), node("bq", "target", "q", 1), node("br", "other", "r", 1)],
            edges: &[
                stamped("bq", "target", 7),
                edge("bp", "bq", EdgeKind::Calls, Some(8)),
                stamped("br", "other", 9),
            ],
            ..Default::default()
        }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        handle.write_batch(&StoreBatch {
            files: &[file("p", "layer-p"), file("q", "layer-q")],
            nodes: &[node("lp", "caller", "p", 1), node("lq", "target", "q", 1)],
            ..Default::default()
        }).unwrap();

        handle.return_paths_to_base(&["p"]).unwrap();

        let calls = ReferenceKind::Edge(EdgeKind::Calls);
        let pending = handle.references_from("bp", &[calls]).unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].reference_name, "target");
        assert_eq!(pending[0].reference_kind, calls);
        assert_eq!(pending[0].line, 7);
        assert_eq!(pending[0].file_path.as_deref(), Some("p"));
        assert_eq!(handle.edges_out("bp", &[]).unwrap().iter().map(|e| e.target.as_str()).collect::<Vec<_>>(), ["br"]);
        assert_eq!(handle.held_paths().unwrap(), BTreeSet::from(["q".into()]));
    }

    #[test]
    fn zit_return_paths_to_base_restores_tombstoned_path() {
        let (dir, base) = writer("return-tombstone");
        base.write_batch(&StoreBatch { files: &[file("p", "base-p")], nodes: &[node("bp", "base", "p", 1)], ..Default::default() }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        handle.delete_file_rows("p").unwrap();
        assert!(handle.file_by_path("p").unwrap().is_none());
        assert_eq!(handle.held_paths().unwrap(), BTreeSet::from(["p".into()]));
        handle.return_paths_to_base(&["p"]).unwrap();
        assert_eq!(handle.file_by_path("p").unwrap().unwrap().content_hash, "base-p");
        assert_eq!(handle.nodes_by_file("p").unwrap().iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["bp"]);
        assert!(handle.held_paths().unwrap().is_empty());
    }

    #[test]
    fn zit_return_paths_to_base_removes_layer_only_path() {
        let (dir, base) = writer("return-layer-only");
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        handle.write_batch(&StoreBatch { files: &[file("p", "layer-p")], nodes: &[node("lp", "layer", "p", 1)], ..Default::default() }).unwrap();
        handle.return_paths_to_base(&["p"]).unwrap();
        assert!(handle.file_by_path("p").unwrap().is_none());
        assert!(handle.nodes_by_file("p").unwrap().is_empty());
        assert!(handle.held_paths().unwrap().is_empty());
    }

    #[test]
    fn zit_return_paths_to_base_leaves_plain_store_unchanged() {
        let (_dir, store) = writer("return-plain");
        store.write_batch(&StoreBatch { files: &[file("p", "hash-p"), file("q", "hash-q")], ..Default::default() }).unwrap();
        store.return_paths_to_base(&["p"]).unwrap();
        for (path, hash) in [("p", "hash-p"), ("q", "hash-q")] {
            assert_eq!(store.file_by_path(path).unwrap().unwrap().content_hash, hash);
        }
    }
}
