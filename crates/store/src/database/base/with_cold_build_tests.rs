// codechi:test zit
//! Cold builds bracket writer commits with bulk WAL settings and a final checkpoint, after setting the incomplete
//! mark that only a build finishing with `finish_index_job` clears.

mod integration {
    use std::cell::Cell;
    use std::time::Duration;

    use rusqlite::Connection;

    use crate::database::test_store;
    use crate::database::{IndexCompletion, Store, StoreBatch, StoreError};
    use crate::test_dir::TestDir;

    fn write_many_commits(store: &Store) -> Result<(), StoreError> {
        let a = "a".repeat(131_072);
        let b = "b".repeat(131_072);
        for i in 0..100 {
            store.set_metadata("cold-build-payload", if i % 2 == 0 { &a } else { &b }, i)?;
        }
        Ok(())
    }

    #[test]
    fn zit_cold_build_keeps_wal_growing_then_truncates_on_success() {
        let (_dir, store) = test_store::writer("cold-build-success");
        let value = store
            .with_cold_build(|store| {
                assert_eq!(store.storage().wal_autocheckpoint_pages().unwrap(), 32768);
                write_many_commits(store)?;
                store.set_metadata("cold-success", "committed", 1)?;
                assert!(store.wal_size_bytes() > 8_192_000);
                assert_eq!(store.completion()?, IndexCompletion::Incomplete);
                store.finish_index_job(&StoreBatch::default(), &[], 2)?;
                Ok(73)
            })
            .unwrap();
        assert_eq!(value, 73);
        assert_eq!(store.wal_size_bytes(), 0);
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.write_count().unwrap(), 1);
        assert_eq!(store.storage().wal_autocheckpoint_pages().unwrap(), 1000);
        let reader = Store::open_reader(store.path()).unwrap();
        assert_eq!(
            reader.metadata("cold-success").unwrap().as_deref(),
            Some("committed")
        );
        write_many_commits(&store).unwrap();
        assert!(store.wal_size_bytes() > 0);
        assert!(store.wal_size_bytes() < 4_505_600);
    }

    #[test]
    fn zit_cold_build_preserves_error_truncates_and_restores_auto_checkpoint() {
        let (_dir, store) = test_store::writer("cold-build-error");
        let result: Result<(), StoreError> = store.with_cold_build(|store| {
            assert_eq!(store.storage().wal_autocheckpoint_pages().unwrap(), 32768);
            write_many_commits(store)?;
            store.set_metadata("cold-error", "committed", 1)?;
            assert!(store.wal_size_bytes() > 8_192_000);
            Err(StoreError::SchemaVersion {
                found: 17,
                expected: 29,
            })
        });
        assert!(matches!(
            result,
            Err(StoreError::SchemaVersion {
                found: 17,
                expected: 29
            })
        ));
        assert_eq!(store.wal_size_bytes(), 0);
        assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
        assert_eq!(store.write_count().unwrap(), 0);
        assert_eq!(store.storage().wal_autocheckpoint_pages().unwrap(), 1000);
        let reader = Store::open_reader(store.path()).unwrap();
        assert_eq!(
            reader.metadata("cold-error").unwrap().as_deref(),
            Some("committed")
        );
        write_many_commits(&store).unwrap();
        assert!(store.wal_size_bytes() > 0);
        assert!(store.wal_size_bytes() < 4_505_600);
    }

    #[test]
    fn zit_cold_build_closes_bracket_when_a_panic_unwinds() {
        let (_dir, store) = test_store::writer("cold-build-panic");
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            store.with_cold_build(|s| -> Result<(), StoreError> {
                assert_eq!(s.storage().wal_autocheckpoint_pages().unwrap(), 32768);
                write_many_commits(s).unwrap();
                s.set_metadata("cold-panic", "committed", 1).unwrap();
                panic!("cold build panic")
            })
        }));
        let panic = result.unwrap_err();
        assert_eq!(panic.downcast_ref::<&str>(), Some(&"cold build panic"));
        assert_eq!(store.wal_size_bytes(), 0);
        assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
        assert_eq!(store.storage().wal_autocheckpoint_pages().unwrap(), 1000);
        let reader = Store::open_reader(store.path()).unwrap();
        assert_eq!(
            reader.metadata("cold-panic").unwrap().as_deref(),
            Some("committed")
        );
    }

    #[test]
    fn zit_cold_build_with_pinned_reader_leaves_wal_until_fold() {
        let dir = TestDir::new("cold-build-pinned-reader");
        let path = dir.join("index.db");
        let store =
            Store::open_writer_with_busy_timeout(&path, Duration::from_millis(100)).unwrap();
        let reader = Connection::open(&path).unwrap();
        reader.execute_batch("BEGIN").unwrap();
        let _: i64 = reader
            .query_row("SELECT COUNT(*) FROM sqlite_master", [], |row| row.get(0))
            .unwrap();

        assert!(store.with_cold_build(write_many_commits).is_ok());
        assert!(store.wal_size_bytes() > 0);
        drop(reader);
        store.fold_wal().unwrap();
        assert_eq!(store.wal_size_bytes(), 0);
    }

    #[test]
    fn zit_cold_build_refuses_reader_without_calling_build() {
        let (dir, writer) = test_store::writer("cold-build-reader");
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        let called = Cell::new(false);
        let result = reader.with_cold_build(|_| {
            called.set(true);
            Ok(())
        });
        assert!(matches!(result, Err(StoreError::ReadOnly)));
        assert!(!called.get());
        assert_eq!(writer.completion().unwrap(), IndexCompletion::Unrecorded);
    }
}
