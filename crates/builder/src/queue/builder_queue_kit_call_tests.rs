// codechi:test zit
mod integration {
    use std::sync::Arc;

    use persistence_kit::{IsolationLevel, StorageError};
    use queuekit::{PersistenceKitBackend, QueueError, QueueKit};

    use super::super::connect_queue_file::connect_queue_file;
    use super::super::queue_test_support::open_queue;
    use super::super::{BuilderQueueError, JobKind, BUILDER_QUEUE_FILENAME};

    #[test]
    fn zit_a_call_that_succeeds_returns_its_value() {
        let (_dir, _clock, mut queue) = open_queue("kit-call-ok");
        assert_eq!(queue.kit_call(|_| Ok::<_, QueueError>(7)), Ok(7));
    }

    #[test]
    fn zit_a_failed_call_lets_go_of_a_connection_inside_a_transaction() {
        let (dir, _clock, mut queue) = open_queue("kit-call");
        let path = dir.join(BUILDER_QUEUE_FILENAME);

        let stuck = connect_queue_file(&path).unwrap();
        queue.kit = QueueKit::new(PersistenceKitBackend::new(stuck.clone()));
        let mut call_error = None;
        let result = stuck.transaction(IsolationLevel::Serializable, &mut |_| {
            call_error = Some(queue.kit_call(|_| Err::<(), _>(QueueError::WriteFailed("commit".into()))).unwrap_err());
            assert_eq!(Arc::strong_count(&stuck), 1);
            Err(StorageError::TransactionConflict { detail: "rollback sentinel".into() })
        });
        assert_eq!(result, Err(StorageError::TransactionConflict { detail: "rollback sentinel".into() }));
        assert_eq!(call_error, Some(BuilderQueueError::Kit("WriteFailed(\"commit\")".into())));
        drop(stuck);

        let id = queue.enqueue(JobKind::Sync, "/r", None, &[]).unwrap();
        assert_eq!(queue.lease(crate::Runner::Second).map(|job| job.id), Some(id));
    }
}
