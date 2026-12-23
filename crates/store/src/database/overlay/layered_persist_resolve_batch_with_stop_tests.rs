// codechi:test zit
mod integration {
    use std::cell::Cell;

    use shared::EdgeKind;

    use super::super::layered_row_id_writes_fixture_tests::pair;
    use crate::database::test_store::edge;
    use crate::ResolveBatchReport;

    #[test]
    fn zit_stop_after_deletion_restores_rows_and_revision() {
        let pair = pair("layered-stop-after-deletion");
        for store in [&pair.handle, &pair.plain] {
            let pending = store.pending_references_after(0, 10, None).unwrap();
            let before = store.revision().unwrap();
            let calls = Cell::new(0);
            let result = store.persist_resolve_batch_with_stop(
                &[edge("a", "n", EdgeKind::Calls, Some(5))],
                &[pending[0].row_id.unwrap()],
                &pending[1..],
                &|| {
                    calls.set(calls.get() + 1);
                    calls.get() == 3
                },
            ).unwrap();
            assert!(result.stopped);
            assert_eq!(result.value, ResolveBatchReport::default());
            assert_eq!(store.revision().unwrap(), before);
            assert_eq!(store.pending_references_after(0, 10, None).unwrap(), pending);
            assert!(!store.edges_out("a", &[]).unwrap().iter().any(|edge| edge.target == "n"));
        }
    }
}
