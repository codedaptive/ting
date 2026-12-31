// codechi:test zit
//! The bulk index window's bounded BUSY retries and error precedence over real store files.

mod integration {
    use std::cell::{Cell, RefCell};
    use std::path::Path;
    use std::time::Duration;

    use persistence_kit::StorageError;
    use rusqlite::Connection;

    use crate::database::test_store;
    use crate::database::{Store, StoreError};
    use crate::test_dir::TestDir;

    type IndexRow = (String, String, Option<String>);

    fn indexes(path: &Path) -> Vec<IndexRow> {
        let db = Connection::open(path).unwrap();
        let mut statement = db
            .prepare("SELECT name, tbl_name, sql FROM sqlite_master WHERE type = 'index' ORDER BY name")
            .unwrap();
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        rows
    }

    fn fresh_indexes(dir: &TestDir) -> Vec<IndexRow> {
        let path = dir.join("fresh.db");
        let _fresh = Store::open_writer(&path).unwrap();
        indexes(&path)
    }

    fn writer_and_holder(label: &str, timeout: Duration) -> (TestDir, Store, Connection) {
        let (dir, store) = test_store::writer(label);
        let path = store.path().to_path_buf();
        store.close().unwrap();
        let writer = Store::open_writer_with_busy_timeout(&path, timeout).unwrap();
        let holder = Connection::open(&path).unwrap();
        (dir, writer, holder)
    }

    #[test]
    fn zit_drop_busy_retries_and_restores_indexes() {
        let (dir, store, holder) = writer_and_holder("retry-drop", Duration::ZERO);
        let fresh = fresh_indexes(&dir);
        holder.execute_batch("BEGIN IMMEDIATE").unwrap();
        let holder = RefCell::new(Some(holder));
        let ran = Cell::new(0);
        let mut pauses = Vec::new();
        let result = store.with_bulk_index_window_retrying(
            |_| {
                ran.set(ran.get() + 1);
                Ok(42)
            },
            &mut |duration| {
                pauses.push(duration);
                drop(holder.borrow_mut().take());
            },
        );
        assert!(matches!(result, Ok(42)), "{result:?}");
        assert_eq!(ran.get(), 1);
        assert_eq!(pauses, [Duration::from_millis(1)]);
        assert_eq!(indexes(store.path()), fresh);
    }

    #[test]
    fn zit_recreate_busy_retries_without_rerunning_closure() {
        let (dir, store, holder) = writer_and_holder("retry-recreate", Duration::ZERO);
        let fresh = fresh_indexes(&dir);
        let holder = RefCell::new(Some(holder));
        let ran = Cell::new(0);
        let mut pauses = Vec::new();
        let result = store.with_bulk_index_window_retrying(
            |_| {
                ran.set(ran.get() + 1);
                holder.borrow().as_ref().unwrap().execute_batch("BEGIN IMMEDIATE").unwrap();
                Ok(42)
            },
            &mut |duration| {
                pauses.push(duration);
                drop(holder.borrow_mut().take());
            },
        );
        assert!(matches!(result, Ok(42)), "{result:?}");
        assert_eq!(ran.get(), 1);
        assert_eq!(pauses, [Duration::from_millis(1)]);
        assert_eq!(indexes(store.path()), fresh);
    }

    #[test]
    fn zit_closure_error_wins_over_busy_recreate() {
        let (_dir, store, holder) = writer_and_holder("retry-closure-error", Duration::ZERO);
        let mut pauses = Vec::new();
        let result: Result<(), StoreError> = store.with_bulk_index_window_retrying(
            |_| {
                holder.execute_batch("BEGIN IMMEDIATE").unwrap();
                Err(StoreError::ReadOnly)
            },
            &mut |duration| pauses.push(duration),
        );
        holder.execute_batch("ROLLBACK").unwrap();
        assert!(matches!(result, Err(StoreError::ReadOnly)), "{result:?}");
        assert!(pauses.is_empty(), "{pauses:?}");
    }

    #[test]
    fn zit_non_busy_kit_error_is_not_retried() {
        let (_dir, store, _holder) = writer_and_holder("retry-kit-error", Duration::ZERO);
        let ran = Cell::new(0);
        let mut pauses = Vec::new();
        let result = store.with_bulk_index_window_retrying(
            |_| {
                ran.set(ran.get() + 1);
                let db = Connection::open(store.path()).unwrap();
                db.execute_batch("CREATE TABLE idx_edges_kind (x)").unwrap();
                Ok(())
            },
            &mut |duration| pauses.push(duration),
        );
        assert!(
            matches!(
                &result,
                Err(StoreError::Kit(StorageError::BackendError { underlying }))
                    if underlying.contains("recreate index \"idx_edges_kind\"")
            ),
            "{result:?}"
        );
        assert!(!result.unwrap_err().is_busy());
        assert_eq!(ran.get(), 1);
        assert!(pauses.is_empty(), "{pauses:?}");
    }

    #[test]
    fn zit_nonzero_timeout_does_not_retry_busy() {
        let (_dir, store, holder) =
            writer_and_holder("retry-nonzero", Duration::from_millis(100));
        holder.execute_batch("BEGIN IMMEDIATE").unwrap();
        let ran = Cell::new(0);
        let mut pauses = Vec::new();
        let result = store.with_bulk_index_window_retrying(
            |_| {
                ran.set(ran.get() + 1);
                Ok(())
            },
            &mut |duration| pauses.push(duration),
        );
        holder.execute_batch("ROLLBACK").unwrap();
        assert!(result.unwrap_err().is_busy());
        assert_eq!(ran.get(), 0);
        assert!(pauses.is_empty(), "{pauses:?}");
    }

    #[test]
    fn zit_busy_retry_bound_returns_sixth_error() {
        let (_dir, store, holder) = writer_and_holder("retry-bound", Duration::ZERO);
        holder.execute_batch("BEGIN IMMEDIATE").unwrap();
        let ran = Cell::new(0);
        let mut pauses = Vec::new();
        let result = store.with_bulk_index_window_retrying(
            |_| {
                ran.set(ran.get() + 1);
                Ok(())
            },
            &mut |duration| pauses.push(duration),
        );
        holder.execute_batch("ROLLBACK").unwrap();
        assert!(matches!(&result, Err(StoreError::Kit(_))), "{result:?}");
        assert!(result.unwrap_err().is_busy());
        assert_eq!(ran.get(), 0);
        assert_eq!(
            pauses,
            [
                Duration::from_millis(1),
                Duration::from_millis(2),
                Duration::from_millis(4),
                Duration::from_millis(8),
                Duration::from_millis(16),
            ]
        );
    }
}
