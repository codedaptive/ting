// codechi:test rit
//! `Store::pending_references_after`: keyset batches, prerequisite split.

mod integration {
    use ::shared::EdgeKind;
    use ::shared::ReferenceKind;
    use crate::database::test_store::reference;
    use crate::database::test_store::writer;
    use crate::database::StoreBatch;

    #[test]
    fn zit_pages_by_row_id_and_splits_prerequisites() {
        let (_dir, store) = writer("pending-after");
        let mut import = reference("a", "./b", "a.ts");
        import.reference_kind = ReferenceKind::Edge(EdgeKind::Imports);
        let references = [
            reference("a", "x", "a.ts"),
            import,
            reference("a", "y", "a.ts"),
        ];
        store
            .write_batch(&StoreBatch {
                references: &references,
                ..StoreBatch::default()
            })
            .expect("write");
        let first = store.pending_references_after(0, 2, None).expect("read");
        assert_eq!(first.len(), 2);
        let after = first[1].row_id.expect("row id");
        let rest = store
            .pending_references_after(after, 10, None)
            .expect("read");
        assert_eq!(
            rest.iter()
                .map(|r| r.reference_name.as_str())
                .collect::<Vec<_>>(),
            ["y"]
        );
        assert_eq!(
            store
                .pending_references_after(0, 10, Some(true))
                .expect("read")
                .len(),
            1
        );
        assert_eq!(
            store
                .pending_references_after(0, 10, Some(false))
                .expect("read")
                .len(),
            2
        );
    }
}
