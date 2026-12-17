// codechi:test zit
mod integration {
    use crate::database::test_store::{file, node, seeded, writer};
    use crate::{FileWrites, Store, StoreBatch, StoreError};

    #[test]
    fn zit_write_batch_stores_the_supplied_rows() {
        let (_dir, store) = writer("layer-write-batch");
        let writer: &dyn FileWrites = &store;
        let nodes = [node("n1", "alpha", "a.ts", 1)];
        let files = [file("a.ts", "hash-a")];
        let report = writer.write_batch(&StoreBatch { nodes: &nodes, files: &files, ..Default::default() }).unwrap();
        assert_eq!((report.nodes, report.files), (1, 1));
        assert_eq!(store.node_by_id("n1").unwrap().unwrap().name, "alpha");
        assert_eq!(store.file_by_path("a.ts").unwrap().unwrap().content_hash, "hash-a");
    }

    #[test]
    fn zit_replace_file_rows_deletes_old_nodes_and_writes_new_rows() {
        let (_dir, store) = seeded("layer-replace-file");
        let writer: &dyn FileWrites = &store;
        let nodes = [node("b9", "gamma", "b.ts", 3)];
        let files = [file("b.ts", "new-hash")];
        let report = writer.replace_file_rows(&["b.ts"], &StoreBatch { nodes: &nodes, files: &files, ..Default::default() }).unwrap();
        assert_eq!((report.deleted_nodes, report.written.nodes, report.written.files), (1, 1, 1));
        assert!(store.node_by_id("b1").unwrap().is_none());
        assert_eq!(store.node_by_id("b9").unwrap().unwrap().name, "gamma");
        assert_eq!(store.file_by_path("b.ts").unwrap().unwrap().content_hash, "new-hash");
    }

    #[test]
    fn zit_delete_file_rows_removes_the_file_and_its_nodes() {
        let (_dir, store) = seeded("layer-delete-file");
        let writer: &dyn FileWrites = &store;
        assert_eq!(writer.delete_file_rows("b.ts").unwrap(), 1);
        assert!(store.file_by_path("b.ts").unwrap().is_none());
        assert!(store.node_by_id("b1").unwrap().is_none());
        assert!(store.node_by_id("a1").unwrap().is_some());
    }

    #[test]
    fn zit_reader_refuses_trait_writes_like_the_inherent_method() {
        let (dir, store) = writer("layer-file-read-only");
        store.close().unwrap();
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        assert!(matches!(reader.delete_file_rows("a.ts"), Err(StoreError::ReadOnly)));
        let writer: &dyn FileWrites = &reader;
        assert!(matches!(writer.delete_file_rows("a.ts"), Err(StoreError::ReadOnly)));
    }
}
