// codechi:test zit
//! `delete_reference_rows`: by row id inside a transaction; an unknown id counts nothing, a repeated id once, an empty list deletes nothing.

mod integration {
    use crate::database::test_store::{reference, writer};
    use crate::database::writes::delete_reference_rows::delete_reference_rows;
    use crate::database::StoreBatch;

    #[test]
    fn zit_resolve_batch_delete_rows_counts_only_distinct_existing_ids() {
        let (_dir, store) = writer("resolve-delete-helper");
        let refs = [reference("a", "first", "a.ts"), reference("a", "second", "a.ts"), reference("a", "third", "a.ts")];
        store.write_batch(&StoreBatch { references: &refs, ..StoreBatch::default() }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        let id = pending[1].row_id.unwrap();
        let deleted = store.write_transaction(|rows| delete_reference_rows(rows, &[id, id, 999_999])).unwrap();
        assert_eq!(deleted, 1);
        let remaining = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(remaining.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["first", "third"]);
    }

    #[test]
    fn zit_resolve_batch_delete_rows_empty_input_leaves_rows() {
        let (_dir, store) = writer("resolve-delete-empty");
        store.write_batch(&StoreBatch { references: &[reference("a", "first", "a.ts")], ..StoreBatch::default() }).unwrap();
        assert_eq!(store.write_transaction(|rows| delete_reference_rows(rows, &[])).unwrap(), 0);
        assert_eq!(store.pending_references_after(0, 10, None).unwrap().len(), 1);
    }
}
