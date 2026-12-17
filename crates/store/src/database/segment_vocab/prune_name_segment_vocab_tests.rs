// codechi:test zit
mod integration {
    use ::shared::NodeKind;
    use crate::database::segment_vocab::test_vocab::rows;
    use crate::database::test_store::{node, writer};
    use crate::database::{Store, StoreBatch, StoreError};
    use rusqlite::Connection;

    #[test]
    fn zit_segment_vocab_prune_removes_orphan_and_import_only_name() {
        let (_dir, store) = writer("segment-prune");
        let mut import = node("import", "external-unindexed-pkg", "b.ts", 2);
        import.kind = NodeKind::Import;
        let nodes = [node("a", "OrderStateMachine", "a.ts", 1), node("b", "CheckoutService", "b.ts", 1), import];
        store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
        store.replace_file_rows(&["a.ts"], &StoreBatch { nodes: &[node("new", "RenamedWorkflowEngine", "a.ts", 1)], ..StoreBatch::default() }).unwrap();
        Connection::open(store.path()).unwrap().execute("INSERT INTO name_segment_vocab (segment,name) VALUES ('external','external-unindexed-pkg')", []).unwrap();
        store.prune_name_segment_vocab().unwrap();
        assert_eq!(rows(store.path()), [("checkout", "CheckoutService"), ("engine", "RenamedWorkflowEngine"),
            ("renamed", "RenamedWorkflowEngine"), ("service", "CheckoutService"), ("workflow", "RenamedWorkflowEngine")]
            .into_iter().map(|(a,b)| (a.to_string(), b.to_string())).collect::<Vec<_>>());
    }

    #[test]
    fn zit_segment_vocab_prune_refuses_reader() {
        let (_dir, store) = writer("segment-prune-reader");
        let reader = Store::open_reader(store.path()).unwrap();
        assert!(matches!(reader.prune_name_segment_vocab(), Err(StoreError::ReadOnly)));
    }
}
