// codechi:test zit
mod integration {
    use std::time::{SystemTime, UNIX_EPOCH};

    use ::shared::{EdgeKind, ExtractionError, Language, Severity};
    use persistence_kit::StoragePredicate;

    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::database::{Store, StoreBatch, StoreError};
    use crate::HideCauses;

    fn error() -> ExtractionError {
        ExtractionError {
            message: "parse error".into(),
            file_path: Some("a.ts".into()),
            line: Some(3),
            column: Some(4),
            severity: Severity::Error,
            code: Some("E1".into()),
        }
    }

    #[test]
    fn zit_fresh_content_revision_is_zero() {
        let (_dir, store) = writer("content-fresh");
        assert_eq!(store.content_revision().unwrap(), 0);
    }

    #[test]
    fn zit_content_revision_starts_at_clock_and_increments_once() {
        let (_dir, store) = writer("content-clock");
        let before = u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_micros()).unwrap();
        store.write_batch(&StoreBatch { files: &[file("a.ts", "a")], ..Default::default() }).unwrap();
        let first = store.content_revision().unwrap();
        assert!(first >= before);
        assert_eq!(store.metadata("content_revision").unwrap(), Some(first.to_string()));
        store.write_batch(&StoreBatch { files: &[file("b.ts", "b")], ..Default::default() }).unwrap();
        assert_eq!(store.content_revision().unwrap(), first + 1);
    }

    #[test]
    fn zit_content_revision_ignores_file_stat_refresh_but_revision_moves() {
        let (_dir, store) = writer("content-stats");
        let mut original = file("a.ts", "hash");
        original.errors = Some(vec![error()]);
        original.generated = Some(true);
        store.write_batch(&StoreBatch { files: &[original.clone()], ..Default::default() }).unwrap();
        let content = store.content_revision().unwrap();
        let revision = store.revision().unwrap();
        let mut refreshed = store.file_by_path("a.ts").unwrap().unwrap();
        assert_eq!(refreshed, original);
        refreshed.size = 999;
        refreshed.modified_at = 1234;
        store.write_batch(&StoreBatch { files: &[refreshed.clone()], ..Default::default() }).unwrap();
        assert_eq!(store.file_by_path("a.ts").unwrap(), Some(refreshed));
        assert_eq!(store.content_revision().unwrap(), content);
        assert_eq!(store.revision().unwrap(), revision + 1);
    }

    #[test]
    fn zit_content_revision_moves_for_each_file_content_field() {
        let (_dir, store) = writer("content-fields");
        store.set_metadata("content_revision", "7", 1).unwrap();
        let mut record = file("a.ts", "hash");
        store.write_batch(&StoreBatch { files: &[record.clone()], ..Default::default() }).unwrap();
        assert_eq!(store.content_revision().unwrap(), 8);
        record.content_hash = "new hash".into();
        store.write_batch(&StoreBatch { files: &[record.clone()], ..Default::default() }).unwrap();
        assert_eq!(store.content_revision().unwrap(), 9);
        record.language = Language::Rust;
        store.write_batch(&StoreBatch { files: &[record.clone()], ..Default::default() }).unwrap();
        assert_eq!(store.content_revision().unwrap(), 10);
        record.indexed_at = 42;
        store.write_batch(&StoreBatch { files: &[record.clone()], ..Default::default() }).unwrap();
        assert_eq!(store.content_revision().unwrap(), 10);
        record.node_count = 4;
        store.write_batch(&StoreBatch { files: &[record.clone()], ..Default::default() }).unwrap();
        assert_eq!(store.content_revision().unwrap(), 11);
        record.errors = Some(vec![error()]);
        store.write_batch(&StoreBatch { files: &[record.clone()], ..Default::default() }).unwrap();
        assert_eq!(store.content_revision().unwrap(), 12);
        record.generated = Some(true);
        store.write_batch(&StoreBatch { files: &[record], ..Default::default() }).unwrap();
        assert_eq!(store.content_revision().unwrap(), 13);
    }

    #[test]
    fn zit_content_revision_moves_for_node_batch() {
        let (_dir, store) = writer("content-node");
        store.set_metadata("content_revision", "7", 1).unwrap();
        store.write_batch(&StoreBatch { nodes: &[node("n", "n", "a.ts", 1)], ..Default::default() }).unwrap();
        assert_eq!(store.content_revision().unwrap(), 8);
    }

    #[test]
    fn zit_content_revision_moves_for_edge_batch() {
        let (_dir, store) = writer("content-edge");
        store.set_metadata("content_revision", "7", 1).unwrap();
        store.write_batch(&StoreBatch { edges: &[edge("a", "b", EdgeKind::Calls, Some(1))], ..Default::default() }).unwrap();
        assert_eq!(store.content_revision().unwrap(), 8);
    }

    #[test]
    fn zit_content_revision_moves_for_reference_batch() {
        let (_dir, store) = writer("content-reference");
        store.set_metadata("content_revision", "7", 1).unwrap();
        store.write_batch(&StoreBatch { references: &[reference("a", "b", "a.ts")], ..Default::default() }).unwrap();
        assert_eq!(store.content_revision().unwrap(), 8);
    }

    #[test]
    fn zit_content_revision_moves_when_stored_file_is_deleted() {
        let (_dir, store) = writer("content-delete");
        store.write_batch(&StoreBatch { files: &[file("a.ts", "hash")], ..Default::default() }).unwrap();
        store.set_metadata("content_revision", "7", 1).unwrap();
        store.delete_file_rows("a.ts").unwrap();
        assert_eq!(store.content_revision().unwrap(), 8);
    }

    #[test]
    fn zit_content_revision_holds_when_absent_file_is_deleted() {
        let (_dir, store) = writer("content-delete-absent");
        store.set_metadata("content_revision", "7", 1).unwrap();
        store.set_metadata("revision", "3", 1).unwrap();
        let revision = store.revision().unwrap();
        assert_eq!(revision, 3);
        assert_eq!(store.delete_file_rows("absent.ts").unwrap(), 0);
        assert_eq!(store.content_revision().unwrap(), 7);
        assert_eq!(store.revision().unwrap(), revision + 1);
    }

    #[test]
    fn zit_content_revision_moves_when_pending_reference_is_parked() {
        let (_dir, store) = writer("content-park");
        store.write_batch(&StoreBatch { references: &[reference("a", "b", "a.ts")], ..Default::default() }).unwrap();
        store.set_metadata("content_revision", "7", 1).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(store.park_references(&pending, &HideCauses::new()).unwrap(), 1);
        assert_eq!(store.content_revision().unwrap(), 8);
    }

    #[test]
    fn zit_content_revision_and_revision_hold_on_rollback() {
        let (_dir, store) = writer("content-rollback");
        store.write_batch(&StoreBatch { nodes: &[node("n", "n", "a.ts", 1)], ..Default::default() }).unwrap();
        store.set_metadata("content_revision", "7", 1).unwrap();
        let revision = store.revision().unwrap();
        let result: Result<(), StoreError> = store.write_transaction(|rows| {
            assert_eq!(rows.delete("nodes", &StoragePredicate::IsTrue).map_err(StoreError::Kit)?, 1);
            Err(StoreError::ReadOnly)
        });
        assert!(result.is_err());
        assert_eq!(store.content_revision().unwrap(), 7);
        assert_eq!(store.revision().unwrap(), revision);
        assert!(store.node_by_id("n").unwrap().is_some());
    }

    #[test]
    fn zit_content_revision_holds_on_set_metadata() {
        let (_dir, store) = writer("content-metadata");
        store.set_metadata("content_revision", "7", 1).unwrap();
        store.set_metadata("other", "value", 1).unwrap();
        assert_eq!(store.content_revision().unwrap(), 7);
    }

    #[test]
    fn zit_content_revision_reader_sees_committed_writer_values() {
        let (dir, store) = writer("content-reader");
        store.set_metadata("content_revision", "7", 1).unwrap();
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        assert_eq!(reader.content_revision().unwrap(), 7);
        store.write_batch(&StoreBatch { files: &[file("a.ts", "hash")], ..Default::default() }).unwrap();
        assert_eq!(reader.content_revision().unwrap(), 8);
    }
}
