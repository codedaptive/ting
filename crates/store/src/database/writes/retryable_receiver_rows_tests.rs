// codechi:test zit
//! The independent receiver selection reads one past the bound and changes no rows.

mod integration {
    use super::super::requeue_retryable_parked_references_tests::parked;
    use super::super::retryable_receiver_rows::retryable_receiver_rows;

    #[test]
    fn zit_retryable_requeue_receiver_rows_are_all_or_none_and_ascii_guarded() {
        let (_dir, store) = parked(
            "retry-receiver-helper",
            &[
                ("x.get", "module:p"),
                ("x.set", "module:p"),
                ("é.get", "module:p"),
            ],
        );
        let revision = store.revision().unwrap();
        let rows = store.rows();
        assert!(retryable_receiver_rows(rows.as_ref(), &["x"], 1)
            .unwrap()
            .is_empty());
        assert_eq!(
            retryable_receiver_rows(rows.as_ref(), &["x", "x", "é"], 2)
                .unwrap()
                .len(),
            2
        );
        assert_eq!(store.revision().unwrap(), revision);
        assert!(store
            .pending_references_after(0, 10, None)
            .unwrap()
            .is_empty());
    }
}
