// codechi:test zit
//! `Store::delete_references_by_row_id`: only the rows named go; siblings, unknown ids and readers are handled.

mod integration {
    use crate::database::test_store::reference;
    use crate::database::test_store::writer;
    use crate::database::Store;
    use crate::database::StoreBatch;
    use crate::database::StoreError;
    use crate::test_dir::TestDir;

    /// A writer holding three pending references from `a1` to `get` (lines 1, 2, 3) and one from `a2` to `get` (line 4).
    /// Returns their row ids in that order.
    fn three_siblings_and_a_stranger(label: &str) -> (TestDir, Store, Vec<i64>) {
        let (dir, store) = writer(label);
        let mut references = vec![
            reference("a1", "get", "a.ts"),
            reference("a1", "get", "a.ts"),
            reference("a1", "get", "a.ts"),
            reference("a2", "get", "a.ts"),
        ];
        for (line, r) in references.iter_mut().enumerate() {
            r.line = line as u32 + 1;
        }
        store
            .write_batch(&StoreBatch {
                references: &references,
                ..StoreBatch::default()
            })
            .expect("write");
        let ids = store
            .pending_references_after(0, 10, None)
            .expect("read")
            .iter()
            .map(|r| r.row_id.expect("row id"))
            .collect();
        (dir, store, ids)
    }

    fn remaining_lines(store: &Store) -> Vec<(String, u32)> {
        store
            .pending_references_after(0, 10, None)
            .expect("read")
            .into_iter()
            .map(|r| (r.from_node_id, r.line))
            .collect()
    }

    #[test]
    fn zit_deletes_only_the_ids_given_and_keeps_siblings_of_the_same_caller_and_name() {
        let (_dir, store, ids) = three_siblings_and_a_stranger("delete-refs-siblings");
        assert_eq!(
            store
                .delete_references_by_row_id(&[ids[0], ids[2]])
                .expect("delete"),
            2
        );
        assert_eq!(
            remaining_lines(&store),
            [("a1".to_string(), 2), ("a2".to_string(), 4)]
        );
    }

    #[test]
    fn zit_an_unknown_id_removes_nothing() {
        let (_dir, store, ids) = three_siblings_and_a_stranger("delete-refs-unknown");
        let unknown = ids.iter().max().expect("ids") + 1_000;
        assert_eq!(
            store
                .delete_references_by_row_id(&[unknown])
                .expect("delete"),
            0
        );
        assert_eq!(store.delete_references_by_row_id(&[]).expect("delete"), 0);
        assert_eq!(remaining_lines(&store).len(), 4);
    }

    #[test]
    fn zit_a_repeated_id_counts_once() {
        let (_dir, store, ids) = three_siblings_and_a_stranger("delete-refs-repeat");
        assert_eq!(
            store
                .delete_references_by_row_id(&[ids[1], ids[1]])
                .expect("delete"),
            1
        );
        assert_eq!(remaining_lines(&store).len(), 3);
    }

    #[test]
    fn zit_ids_past_the_first_chunks_are_deleted_in_one_call() {
        // 60,000 unknown ids fill two 30,000-id chunks; the real ids land in the third. One `IN` of all 60,004 would be
        // over SQLite's 32,766-parameter limit, so this passes only if the ids are chunked.
        let (_dir, store, ids) = three_siblings_and_a_stranger("delete-refs-chunks");
        let mut row_ids: Vec<i64> = (1_000_000..1_060_000).collect();
        row_ids.extend(&ids);
        assert_eq!(
            store.delete_references_by_row_id(&row_ids).expect("delete"),
            4
        );
        assert!(remaining_lines(&store).is_empty());
    }

    #[test]
    fn zit_a_reader_is_refused() {
        let (dir, writer, ids) = three_siblings_and_a_stranger("delete-refs-reader");
        writer.close().expect("close");
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).expect("reader");
        assert!(matches!(
            reader.delete_references_by_row_id(&ids),
            Err(StoreError::ReadOnly)
        ));
    }
}
