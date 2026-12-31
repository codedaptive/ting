// codechi:test rit
//! The resolve run's index-drop window over real store files: the layout inside and after it, the same reads, an
//! error, a panic and a crash inside it, a reader, nesting with the cold-build bracket, and a Kit failure.

mod integration {
    use std::cell::Cell;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::path::Path;
    use std::time::Duration;

    use ::shared::{EdgeKind, ReferenceKind};
    use persistence_kit::StorageError;
    use rusqlite::Connection;

    use crate::database::test_store::{self, edge, node, reference};
    use crate::database::{Store, StoreBatch, StoreError};
    use crate::HideCauses;
    use crate::schema::BULK_WINDOW_INDEXES;
    use crate::test_dir::TestDir;

    type IndexRow = (String, String, Option<String>);

    fn indexes(path: &Path) -> Vec<IndexRow> {
        let db = Connection::open(path).expect("a raw connection");
        let mut statement = db
            .prepare("SELECT name, tbl_name, sql FROM sqlite_master WHERE type = 'index' ORDER BY name")
            .expect("prepare the index read");
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .expect("read the indexes")
            .map(Result::unwrap)
            .collect();
        rows
    }

    /// The indexes of a fresh writer store in `dir`, beside the test's own store.
    fn fresh_indexes(dir: &TestDir) -> Vec<IndexRow> {
        let path = dir.join("fresh.db");
        let _fresh = Store::open_writer(&path).expect("open a fresh writer");
        indexes(&path)
    }

    fn kept(fresh: &[IndexRow]) -> Vec<IndexRow> {
        fresh
            .iter()
            .filter(|row| !BULK_WINDOW_INDEXES.contains(&row.0.as_str()))
            .cloned()
            .collect()
    }

    fn answers(store: &Store) -> Result<Vec<String>, StoreError> {
        let calls = [ReferenceKind::Edge(EdgeKind::Calls)];
        Ok(vec![
            format!("{:?}", store.edges_in("b", &[])?),
            format!("{:?}", store.edges_out("a", &[])?),
            format!("{:?}", store.pending_references_after(0, 20, None)?),
            format!(
                "{:?}",
                store.pending_references_in_files_after(&["a.rs".into()], 0, 20, None)?
            ),
            format!("{:?}", store.references_from("a", &calls)?),
            format!("{:?}", store.failed_references_named(&["get", "module:store"])?),
            format!("{:?}", store.failed_references_with_full_name(&["store.get"])?),
            format!("{:?}", store.counts()?),
        ])
    }

    fn write_after(store: &Store) {
        let nodes = [node("after", "After", "after.rs", 1)];
        let batch = StoreBatch {
            nodes: &nodes,
            ..Default::default()
        };
        store.write_batch(&batch).unwrap();
        assert_eq!(store.nodes_by_file("after.rs").unwrap().len(), 1);
    }

    #[test]
    fn zit_bulk_index_window_drops_only_named_indexes_and_restores_definitions() {
        let (dir, store) = test_store::writer("bulk-window-layout");
        let path = store.path().to_path_buf();
        let fresh = fresh_indexes(&dir);
        for name in BULK_WINDOW_INDEXES {
            assert!(fresh.iter().any(|row| row.0 == name), "fresh store lacks {name}");
        }
        let kept = kept(&fresh);
        let value = store
            .with_bulk_index_window(|_| {
                assert_eq!(indexes(&path), kept);
                Ok("resolve result".to_owned())
            })
            .unwrap();
        assert_eq!(value, "resolve result");
        assert_eq!(indexes(&path), fresh);
    }

    #[test]
    fn zit_bulk_index_window_reads_match_outside() {
        let (_dir, store) = test_store::writer("bulk-window-reads");
        let nodes = [node("a", "A", "a.rs", 1), node("b", "B", "b.rs", 1)];
        let edges = [edge("a", "b", EdgeKind::Calls, Some(2))];
        let references = [
            reference("a", "pending.run", "a.rs"),
            reference("a", "store.get", "a.rs"),
            reference("a", "store.put", "a.rs"),
        ];
        let batch = StoreBatch {
            nodes: &nodes,
            edges: &edges,
            references: &references,
            ..Default::default()
        };
        store.write_batch(&batch).unwrap();
        let mut pending = store.pending_references_after(0, 20, None).unwrap();
        // This reference was parked while resolving its module, not its member name.
        pending[2].reference_name = "lazy-import:./store".into();
        assert_eq!(store.park_references(&pending[1..], &HideCauses::new()).unwrap(), 2);
        assert_eq!(store.pending_references_after(0, 20, None).unwrap().len(), 1);
        assert_eq!(store.failed_references_named(&["get"]).unwrap().len(), 1);
        assert_eq!(store.failed_references_named(&["module:store"]).unwrap().len(), 1);
        assert_eq!(store.failed_references_with_full_name(&["store.get"]).unwrap().len(), 1);
        let outside = answers(&store).unwrap();
        store
            .with_bulk_index_window(|s| {
                assert_eq!(answers(s)?, outside);
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn zit_bulk_index_window_error_restores_indexes_and_writes() {
        let (dir, store) = test_store::writer("bulk-window-error");
        let fresh = fresh_indexes(&dir);
        let result: Result<(), StoreError> =
            store.with_bulk_index_window(|_| Err(StoreError::ReadOnly));
        assert!(matches!(result, Err(StoreError::ReadOnly)));
        assert_eq!(indexes(store.path()), fresh);
        write_after(&store);
    }

    #[test]
    fn zit_bulk_index_window_panic_restores_indexes_and_writes() {
        let (dir, store) = test_store::writer("bulk-window-panic");
        let fresh = fresh_indexes(&dir);
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _: Result<(), StoreError> =
                store.with_bulk_index_window(|_| panic!("resolve panic"));
        }));
        let panic = result.unwrap_err();
        assert_eq!(panic.downcast_ref::<&str>(), Some(&"resolve panic"));
        assert_eq!(indexes(store.path()), fresh);
        write_after(&store);
    }

    #[test]
    fn zit_bulk_index_window_crash_is_healed_by_writer_open() {
        let (dir, store) = test_store::writer("bulk-window-crash");
        let path = store.path().to_path_buf();
        let fresh = fresh_indexes(&dir);
        store.close().unwrap();
        let db = Connection::open(&path).unwrap();
        for name in BULK_WINDOW_INDEXES {
            db.execute_batch(&format!("DROP INDEX {name}")).unwrap();
        }
        assert_eq!(indexes(&path).len() + BULK_WINDOW_INDEXES.len(), fresh.len());
        drop(db);
        let _writer = Store::open_writer(&path).unwrap();
        assert_eq!(indexes(&path), fresh);
    }

    #[test]
    fn zit_bulk_index_window_reader_rejects_without_running_closure() {
        let (_dir, writer) = test_store::writer("bulk-window-reader");
        let reader = Store::open_reader(writer.path()).unwrap();
        let called = Cell::new(false);
        let result = reader.with_bulk_index_window(|_| {
            called.set(true);
            Ok(())
        });
        assert!(matches!(result, Err(StoreError::ReadOnly)));
        assert!(!called.get());
    }

    #[test]
    fn zit_bulk_index_window_nests_with_cold_build_in_both_orders() {
        let (dir, store) = test_store::writer("bulk-window-nesting");
        let path = store.path().to_path_buf();
        let fresh = fresh_indexes(&dir);
        let kept = kept(&fresh);
        for bulk_inside in [true, false] {
            let check = |_: &Store| {
                assert_eq!(indexes(&path), kept, "bulk_inside={bulk_inside}");
                Ok(42)
            };
            let value = if bulk_inside {
                store.with_cold_build(|s| s.with_bulk_index_window(check))
            } else {
                store.with_bulk_index_window(|s| s.with_cold_build(check))
            }
            .unwrap();
            assert_eq!(value, 42, "bulk_inside={bulk_inside}");
            assert_eq!(indexes(&path), fresh, "bulk_inside={bulk_inside}");
        }
        let value = store
            .with_bulk_index_window(|s| {
                let value = s.with_bulk_index_window(|_| {
                    assert_eq!(indexes(&path), kept, "inner window");
                    Ok(42)
                })?;
                assert_eq!(indexes(&path), kept, "outer window after inner closes");
                Ok(value)
            })
            .unwrap();
        assert_eq!(value, 42);
        assert_eq!(indexes(&path), fresh);
    }

    #[test]
    fn zit_bulk_index_window_kit_failure_is_kit_error() {
        // The Kit arms of `with_bulk_index_window_retrying` return both a failed drop and a failed recreate as
        // `StoreError::Kit`; a table that takes a dropped index's name (tables and indexes share one namespace)
        // stands in for a failed recreate.
        let (dir, store) = test_store::writer("bulk-window-kit-failure");
        let path = store.path().to_path_buf();
        let fresh = fresh_indexes(&dir);
        let ran = Cell::new(false);
        let result = store.with_bulk_index_window(|_| {
            ran.set(true);
            let db = Connection::open(&path).unwrap();
            db.busy_timeout(Duration::from_secs(5)).unwrap();
            db.execute_batch("CREATE TABLE idx_edges_kind (x)").unwrap();
            Ok(())
        });
        assert!(ran.get());
        assert!(
            matches!(
                &result,
                Err(StoreError::Kit(StorageError::BackendError { underlying }))
                    if underlying.contains("recreate index \"idx_edges_kind\"")
            ),
            "{result:?}"
        );
        let back: Vec<_> = fresh
            .into_iter()
            .filter(|row| row.0 != "idx_edges_kind")
            .collect();
        assert_eq!(indexes(&path), back);
    }
}
