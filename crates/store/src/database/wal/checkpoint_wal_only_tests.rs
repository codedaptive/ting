// codechi:test zit
//! `checkpoint_wal_only`: an idle SQLite store returns cancellation at the Vacuum boundary; with a transaction
//! open, the result is not cancellation at that boundary.

mod integration {
    use persistence_kit::maintenance::{MaintenanceError, MaintenancePhase};
    use persistence_kit::{
        BackendConfiguration, EstateConfiguration, IsolationLevel, RowKey, SqliteStorage, Storage,
        StorageError,
    };

    use super::super::checkpoint_wal_only::checkpoint_wal_only;
    use crate::test_dir::TestDir;

    fn storage(dir: &TestDir) -> SqliteStorage {
        let backend = BackendConfiguration::Sqlite {
            path: dir.join("base.db").to_str().unwrap().to_string(),
            busy_timeout_secs: 2.0,
        };
        SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend)).unwrap()
    }

    #[test]
    fn zit_an_idle_store_is_checkpointed_and_stopped_before_vacuum() {
        let dir = TestDir::new("checkpoint-wal-only-idle");
        let storage = storage(&dir);
        match checkpoint_wal_only(&storage) {
            Err(MaintenanceError::Cancelled {
                at_phase: MaintenancePhase::Vacuum,
            }) => {}
            other => panic!("expected cancellation at Vacuum, got {other:?}"),
        }
    }

    #[test]
    fn zit_an_open_transaction_is_refused_before_the_checkpoint() {
        let dir = TestDir::new("checkpoint-wal-only-busy");
        let storage = storage(&dir);
        let mut result = None;
        // The pass runs inside the open transaction; the block's error rolls it back.
        let _ = storage.transaction(IsolationLevel::Serializable, &mut |_| {
            result = Some(checkpoint_wal_only(&storage));
            Err(StorageError::BackendError {
                underlying: "roll back".into(),
            })
        });
        let result = result.expect("the transaction block ran");
        assert!(
            !matches!(
                result,
                Err(MaintenanceError::Cancelled {
                    at_phase: MaintenancePhase::Vacuum
                })
            ),
            "a refused pass must not look like a checkpoint: {result:?}"
        );
    }
}
