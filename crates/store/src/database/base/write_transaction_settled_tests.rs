mod integration {
    use persistence_kit::StoragePredicate;

    use crate::database::test_store::{file, writer};
    use crate::{StoreBatch, StoreError};

    #[test]
    fn settle_observes_bumped_content_and_can_abort_the_write() {
        let (_dir, store) = writer("settled");
        store.write_batch(&StoreBatch {
            files: &[file("a.ts", "old")],
            ..Default::default()
        }).unwrap();
        let content = store.content_revision().unwrap();
        let revision = store.revision().unwrap();
        let result = store.write_transaction_settled(
            None,
            |rows| {
                rows.delete("files", &StoragePredicate::IsTrue).map_err(StoreError::Kit)?;
                Ok("done")
            },
            |_, value, bumped| {
                assert_eq!(*value, "done");
                assert_eq!(bumped, content + 1);
                assert_eq!(store.content_revision()?, bumped);
                Err(StoreError::ReadOnly)
            },
        );
        assert!(matches!(result, Err(StoreError::ReadOnly)));
        assert_eq!(store.content_revision().unwrap(), content);
        assert_eq!(store.revision().unwrap(), revision);
        assert!(store.file_by_path("a.ts").unwrap().is_some());
    }
}
