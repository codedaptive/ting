// codechi:test zit
mod integration {
    use shared::{EdgeKind, ReferenceKind, UnresolvedReference};

    use crate::database::explore::record_reads::record_reads;
    use crate::database::test_store::{reference, writer};
    use crate::{Store, StoreBatch, StoreError, SyncReads};

    struct DefaultSyncReads(Store);

    impl SyncReads for DefaultSyncReads {
        fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
            self.0.metadata(key)
        }

        fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> {
            self.0.distinct_node_names()
        }

        fn pending_references_in_files_after(
            &self,
            files: &[String],
            after: i64,
            limit: usize,
            prerequisites: Option<bool>,
        ) -> Result<Vec<UnresolvedReference>, StoreError> {
            self.0.pending_references_in_files_after(files, after, limit, prerequisites)
        }

        fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, StoreError> {
            self.0.has_synthesized_edges_touching_file(path)
        }

        fn was_synthesis_input(&self, path: &str) -> Result<bool, StoreError> {
            self.0.was_synthesis_input(path)
        }
    }

    #[test]
    fn zit_pending_references_in_files_count() {
        let (_dir, store) = writer("pending-files-count");
        let mut import = reference("a", "import", "a.ts");
        import.reference_kind = ReferenceKind::Edge(EdgeKind::Imports);
        let references = [
            reference("a", "call", "a.ts"),
            import,
            reference("b", "call", "b.ts"),
            reference("c", "excluded", "c.ts"),
        ];
        store.write_batch(&StoreBatch { references: &references, ..Default::default() }).unwrap();
        let default = DefaultSyncReads(store);
        let cases: &[(&[&str], usize)] = &[
            (&["a.ts", "b.ts"], 3),
            (&["a.ts", "a.ts"], 2),
            (&["d.ts"], 0),
            (&["a.ts", "b.ts", "c.ts"], 4),
        ];
        for &(files, expected) in cases {
            let files: Vec<String> = files.iter().map(|file| (*file).into()).collect();
            assert_eq!(default.0.pending_references_in_files_count(&files).unwrap(), expected, "Store {files:?}");
            assert_eq!(default.pending_references_in_files_count(&files).unwrap(), expected, "default {files:?}");
        }
    }

    #[test]
    fn zit_empty_pending_references_in_files_count_does_not_read() {
        let (_dir, store) = writer("pending-files-count-empty");
        let reads = record_reads(&store);
        assert_eq!(store.pending_references_in_files_count(&[]).unwrap(), 0);
        assert!(reads.lock().unwrap().is_empty());
    }
}
