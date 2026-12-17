// codechi:test zit
//! `insert_edges`: the unique constraint folds repeats, coordinate-less ones included.

mod integration {
    use ::shared::EdgeKind;
    use crate::database::base::in_transaction::in_transaction;
    use crate::database::test_store::edge;
    use crate::database::test_store::writer;
    use crate::database::writes::batch_report::BatchReport;
    use crate::database::writes::insert_edges::insert_edges;

    #[test]
    fn zit_repeats_are_counted_as_duplicates() {
        let (_dir, store) = writer("insert-edges");
        let rows = store.rows();
        let rows = rows.as_ref();
        let edges = [
            edge("a", "b", EdgeKind::Calls, None),
            edge("a", "b", EdgeKind::Calls, None),
            edge("a", "b", EdgeKind::Calls, Some(1)),
            edge("a", "b", EdgeKind::Calls, Some(1)),
            edge("a", "b", EdgeKind::References, None),
        ];
        let mut report = BatchReport::default();
        let storage = store.storage();
        in_transaction(storage.as_ref(), || insert_edges(rows, &edges, &mut report), || {}).expect("insert");
        assert_eq!((report.edges, report.duplicate_edges), (3, 2));
    }
}
