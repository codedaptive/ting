// codechi:test rit
mod integration {
    use persistence_kit::TypedValue;
    use ::shared::{Edge, EdgeKind, FileRecord, Node};
    use crate::database::test_store::{edge, file, node, writer};
    use crate::{EdgeReads, FileReads, FileWrites, IndexLayer, LayeredStore, NodeReads, Store, StoreBatch, StoreError};

    #[test]
    fn zit_deleting_base_file_twice_leaves_one_tombstone() {
        let (dir, base) = writer("write-delete-tombstone");
        base.write_batch(&StoreBatch { nodes: &[node("a", "alpha", "a.ts", 1)], files: &[file("a.ts", "old")], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let before = layer.content_revision().unwrap();
        assert_eq!(FileWrites::delete_file_rows(&layer, "a.ts").unwrap(), 1);
        let changed = layer.content_revision().unwrap();
        assert!(changed > before);
        assert_eq!(FileWrites::delete_file_rows(&layer, "a.ts").unwrap(), 0);
        assert_eq!(layer.content_revision().unwrap(), changed);
        let rows = layer.overlay.rows().query_projected("path_tombstones", &["path"], None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("path"), Some(&TypedValue::Text("a.ts".into())));
    }

    #[test]
    fn zit_replacing_base_file_with_held_path_has_file_without_tombstone() {
        let (dir, base) = writer("write-replace-file");
        base.write_batch(&StoreBatch { nodes: &[node("a", "alpha", "a.ts", 1)], files: &[file("a.ts", "old")], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let files = [file("a.ts", "new")];
        let batch = StoreBatch { files: &files, ..Default::default() };
        assert_eq!(FileWrites::replace_file_rows(&layer, &["a.ts"], &batch).unwrap().deleted_nodes, 1);
        assert!(layer.overlay.rows().query_projected("path_tombstones", &["path"], None, &[], None, None).unwrap().is_empty());
        assert_eq!(layer.overlay.file_by_path("a.ts").unwrap(), Some(files[0].clone()));
    }

    #[test]
    fn zit_replacing_base_file_with_same_hash_record_only_hides_its_base_content() {
        let (dir, base) = writer("write-replace-same-hash");
        let base_nodes = [node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1)];
        let base_edges = [edge("a", "b", EdgeKind::Calls, Some(1))];
        base.write_batch(&StoreBatch { nodes: &base_nodes, edges: &base_edges, files: &[file("a.ts", "same"), file("b.ts", "b")], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let files = [FileRecord { modified_at: 9, ..file("a.ts", "same") }];
        let batch = StoreBatch { files: &files, ..Default::default() };
        assert_eq!(FileWrites::replace_file_rows(&layer, &["a.ts"], &batch).unwrap().deleted_nodes, 1);
        assert_eq!(layer.nodes_by_file("a.ts").unwrap(), Vec::<Node>::new());
        assert_eq!(layer.edges_in("b", &[EdgeKind::Calls]).unwrap(), Vec::<Edge>::new());
        assert_eq!(layer.file_by_path("a.ts").unwrap().map(|record| record.modified_at), Some(9));
        assert_eq!(layer.nodes_by_file("b.ts").unwrap().len(), 1);
    }

    #[test]
    fn zit_writes_succeed_while_base_pin_is_stale() {
        let (dir, base) = writer("write-stale-pin");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let writer = Store::open_writer(layer.base.layer_id().path()).unwrap();
        writer.write_batch(&StoreBatch { files: &[file("base.ts", "base")], ..Default::default() }).unwrap();
        assert!(matches!(layer.all_files(), Err(StoreError::StaleLayer { .. })));
        let added = [file("overlay.ts", "new")];
        assert_eq!(FileWrites::write_batch(&layer, &StoreBatch { files: &added, ..Default::default() }).unwrap().files, 1);
        layer.write_batch_pinned(&StoreBatch::default(), writer.content_revision().unwrap()).unwrap();
        assert_eq!(layer.file_by_path("overlay.ts").unwrap(), Some(added[0].clone()));
        assert!(layer.file_by_path("base.ts").unwrap().is_some());
    }
}
