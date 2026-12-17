// codechi:test zit
//! Selection freezes populations before updates and deduplicates row identifiers without mutating the store.

mod integration {
    use super::super::requeue_retryable_parked_references_tests::parked;
    use super::super::retryable_parked_ids::retryable_parked_ids;

    #[test]
    fn zit_retryable_requeue_id_selection_is_read_only_and_deduplicated() {
        let (_dir, store) = parked(
            "retry-ids-helper",
            &[("x.get", "module:x"), ("y.get", "get")],
        );
        let revision = store.revision().unwrap();
        let rows = store.rows();
        let ids = retryable_parked_ids(rows.as_ref(), &["get", "x", "module:x", "get"], 2, 1).unwrap();
        assert_eq!(ids.len(), 2);
        assert!(ids.iter().all(|id| *id > 0));
        assert_eq!(store.revision().unwrap(), revision);
        assert!(store
            .pending_references_after(0, 10, None)
            .unwrap()
            .is_empty());
    }
}
