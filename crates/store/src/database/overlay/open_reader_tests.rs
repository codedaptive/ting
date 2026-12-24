// codechi:test rit
mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::writer;
    use crate::{EdgeReads, EdgeWrites, FileReads, FileWrites, LayeredStore, MetadataWrites, NodeReads, ReferenceReads, ReferenceWrites, Store, StoreBatch, StoreError, SynthesisWrites};
    use shared::{EdgeKind, Language, ReferenceKind};
    use std::path::Path;

    fn snapshot(store: &Store) -> (u64, u64, Vec<i64>) {
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        let counts = ["nodes", "edges", "files", "unresolved_refs", "path_tombstones", "edge_overrides", "reference_overrides", "project_metadata"]
            .iter().map(|table| raw.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)).unwrap()).collect();
        (store.revision().unwrap(), store.content_revision().unwrap(), counts)
    }

    #[test]
    fn zit_open_reader_merged_reads_and_refused_writes_leave_files_unchanged() {
        let f = fixture("layer-reader-merged");
        let base_path = f.layer.base.layer_id().path().to_path_buf();
        let overlay_path = f.layer.overlay.path().to_path_buf();
        let base_before = snapshot(&Store::open_reader(&base_path).unwrap());
        let overlay_before = snapshot(&f.layer.overlay);
        drop(f.layer);
        let layer = LayeredStore::open_reader(&overlay_path, Box::new(Store::open_reader(&base_path).unwrap())).unwrap();
        assert_eq!(layer.file_by_path("a.ts").unwrap().unwrap().content_hash, "new");
        assert!(layer.file_by_path("d.ts").unwrap().is_none());
        assert!(layer.node_by_id("old-a").unwrap().is_none());
        assert_eq!(layer.node_by_id("new-a").unwrap().unwrap().name, "match-e");
        assert!(!layer.edges_out("b1", &[]).unwrap().iter().any(|edge| edge.target == "b2"));
        let refs = layer.references_from("b1", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap();
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].reference_name, "replace");
        assert_eq!(refs[0].candidates, Some(vec!["replacement".into()]));
        assert_eq!(snapshot(&Store::open_reader(&base_path).unwrap()), base_before);
        assert_eq!(snapshot(&layer.overlay), overlay_before);

        for name in ["write_batch", "replace_file_rows", "delete_file_rows", "delete_edges_by_key", "park_references_by_key", "delete_references_by_key", "requeue_parked_references", "requeue_parked_references_by_language", "requeue_retryable_parked_references", "replace_edges_by_key_with_references", "set_metadata", "replace_synthesized_edges", "write_batch_pinned", "clear_overlay_removing"] {
            let result = match name {
                "write_batch" => layer.write_batch(&StoreBatch::default()).map(|_| ()),
                "replace_file_rows" => layer.replace_file_rows(&["b.ts"], &StoreBatch::default()).map(|_| ()),
                "delete_file_rows" => layer.delete_file_rows("b.ts").map(|_| ()),
                "delete_edges_by_key" => layer.delete_edges_by_key(&[]).map(|_| ()),
                "park_references_by_key" => layer.park_references_by_key(&[]).map(|_| ()),
                "delete_references_by_key" => layer.delete_references_by_key(&[]).map(|_| ()),
                "requeue_parked_references" => layer.requeue_parked_references(None).map(|_| ()),
                "requeue_parked_references_by_language" => layer.requeue_parked_references_by_language(Language::Typescript, None).map(|_| ()),
                "requeue_retryable_parked_references" => layer.requeue_retryable_parked_references(&["keep"], 10, 10).map(|_| ()),
                "replace_edges_by_key_with_references" => layer.replace_edges_by_key_with_references(&[], &[]).map(|_| ()),
                "set_metadata" => layer.set_metadata("key", "value", 1),
                "replace_synthesized_edges" => layer.replace_synthesized_edges(&[], &[]).map(|_| ()),
                "write_batch_pinned" => layer.write_batch_pinned(&StoreBatch::default(), 1).map(|_| ()),
                "clear_overlay_removing" => layer.clear_overlay_removing(&[]),
                _ => unreachable!(),
            };
            assert!(matches!(result, Err(StoreError::ReadOnly)), "{name}: {result:?}");
        }
        assert_eq!(snapshot(&Store::open_reader(&base_path).unwrap()), base_before);
        assert_eq!(snapshot(&layer.overlay), overlay_before);
    }

    #[test]
    fn zit_open_reader_stale_pin_fails_reads_and_writes_stay_read_only() {
        let (dir, base) = writer("layer-reader-stale");
        let base_path = base.path().to_path_buf();
        let path = dir.join("overlay.db");
        let top_path = dir.join("top.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        drop(LayeredStore::create(&top_path, Box::new(layer)).unwrap());
        let layer = LayeredStore::open(&path, Box::new(Store::open_reader(&base_path).unwrap())).unwrap();
        layer.write_batch_pinned(&StoreBatch::default(), 123).unwrap();
        drop(layer);
        let reader = LayeredStore::open_reader(&path, Box::new(Store::open_reader(&base_path).unwrap())).unwrap();
        assert!(matches!(reader.all_files(), Err(StoreError::StaleLayer { .. })));
        let top = LayeredStore::open_reader(&top_path, Box::new(reader)).unwrap();
        let result = top.delete_file_rows("x.ts");
        assert!(matches!(result, Err(StoreError::ReadOnly)), "{result:?}");
    }

    #[test]
    fn zit_open_reader_refuses_missing_plain_and_old_overlay() {
        use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
        use crate::schema::{store_schema, STORE_KIT_ID, STORE_SCHEMA_VERSION, LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
        let (dir, base) = writer("layer-reader-refusals");
        let base_path = base.path().to_path_buf();
        let missing = dir.join("missing.db");
        let make_base = || Box::new(Store::open_reader(&base_path).unwrap());
        assert!(matches!(LayeredStore::open_reader(&missing, make_base()), Err(StoreError::NoIndex { path }) if path == missing));
        assert!(!missing.exists());
        assert!(matches!(LayeredStore::open_reader(&base_path, make_base()), Err(StoreError::NotAnOverlay { path }) if path == base_path));
        let old = dir.join("old.db");
        let kit = SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), BackendConfiguration::Sqlite {
            path: old.to_str().unwrap().to_string(), busy_timeout_secs: 1.0,
        })).unwrap();
        let mut schema = store_schema();
        schema.version = 4;
        schema.tables.iter_mut().find(|table| table.name == "nodes").unwrap().columns.retain(|column| column.name != "row_id");
        schema.indices.retain(|index| index.name != "idx_nodes_row_id");
        schema.tables.retain(|table| table.name != "name_segment_vocab");
        kit.open(&schema).unwrap();
        let raw = rusqlite::Connection::open(&old).unwrap();
        raw.execute("INSERT INTO project_metadata (key,value,updated_at) VALUES (?1,?2,1)", [LAYER_KIND_KEY, LAYER_KIND_OVERLAY]).unwrap();
        drop(raw);
        assert!(matches!(LayeredStore::open_reader(Path::new(&old), make_base()), Err(StoreError::SchemaVersion { found: 4, expected: STORE_SCHEMA_VERSION })));
        assert_eq!(kit.current_schema_version_for(STORE_KIT_ID).unwrap(), 4);
    }
}
