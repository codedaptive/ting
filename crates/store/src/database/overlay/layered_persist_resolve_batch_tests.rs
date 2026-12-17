// codechi:test rit
//! Longer than its code: the batch runs on the overlay handle and on a plain index built beside it and the two are
//! compared; the rollback case snapshots the overlay's tables around a refused park.

mod integration {
    use rusqlite::types::Value;
    use shared::{Edge, EdgeKind, ReferenceKind, UnresolvedReference};

    use super::super::layered_row_id_writes_fixture_tests::{assert_base_unchanged, named, pair, state};
    use crate::database::test_store::edge;
    use crate::{ResolveBatchReport, Store};

    /// A resolve batch in `store`'s ids: the new edge `a -> n` and the edge `a -> b` line 1 the stores already hold;
    /// resolved, `a`'s first `dup` (a base row with an identical sibling) and `own` (an overlay row); failed, `a`'s
    /// second `dup` (that sibling) and `solo` (an in-place row).
    fn batch(store: &Store) -> (Vec<Edge>, Vec<i64>, Vec<UnresolvedReference>) {
        let kinds = [ReferenceKind::Edge(EdgeKind::Calls)];
        let from_a = store.references_from("a", &kinds).unwrap();
        let from_n = store.references_from("n", &kinds).unwrap();
        let edges = vec![edge("a", "n", EdgeKind::Calls, Some(5)), edge("a", "b", EdgeKind::Calls, Some(1))];
        let resolved = vec![from_a[0].row_id.unwrap(), from_n[0].row_id.unwrap()];
        (edges, resolved, vec![from_a[1].clone(), from_a[2].clone()])
    }

    fn persist(store: &Store) -> Result<ResolveBatchReport, crate::StoreError> {
        let (edges, resolved, failed) = batch(store);
        store.persist_resolve_batch(&edges, &resolved, &failed)
    }

    fn snapshot(store: &Store, table: &str) -> Vec<Vec<Value>> {
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        let mut query = raw.prepare(&format!("SELECT * FROM {table} ORDER BY rowid")).unwrap();
        let columns = query.column_count();
        query
            .query_map([], |row| (0..columns).map(|i| row.get(i)).collect())
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    }

    #[test]
    fn zit_handle_persists_a_batch_as_one_index_does() {
        let pair = pair("layered-persist-resolve-batch");
        let report = persist(&pair.handle).unwrap();
        let plain = persist(&pair.plain).unwrap();
        assert_eq!((report.written.edges, report.written.duplicate_edges, report.deleted, report.parked), (1, 1, 2, 2));
        assert_eq!(report, plain);
        let (edges, pending, failed) = state(&pair.handle);
        let ends: Vec<(String, String)> = edges.into_iter().map(|(source, target, ..)| (source, target)).collect();
        assert_eq!(ends, named(&[("a", "b"), ("a", "n"), ("b", "a"), ("n", "b")]));
        assert_eq!((pending, failed), (Vec::new(), named(&[("a", "dup"), ("a", "solo")])));
        assert_eq!(state(&pair.handle), state(&pair.plain));
        assert_base_unchanged(pair, "persist");
    }

    #[test]
    fn zit_handle_rolls_back_the_copy_edges_and_deletions_on_park_failure() {
        let pair = pair("layered-persist-rollback");
        let overlay = rusqlite::Connection::open(pair.handle.path()).unwrap();
        overlay
            .execute_batch("CREATE TRIGGER refuse_parking BEFORE UPDATE ON unresolved_refs WHEN NEW.status = 'failed' BEGIN SELECT RAISE(ABORT, 'park refused'); END;")
            .unwrap();
        drop(overlay);
        let tables = ["edges", "unresolved_refs", "reference_overrides"];
        let before: Vec<_> = tables.iter().map(|table| snapshot(&pair.handle, table)).collect();
        let revision = pair.handle.revision().unwrap();
        assert!(persist(&pair.handle).is_err());
        let after: Vec<_> = tables.iter().map(|table| snapshot(&pair.handle, table)).collect();
        assert_eq!(after, before);
        assert_eq!(pair.handle.revision().unwrap(), revision);
        assert_eq!(state(&pair.handle).1, named(&[("a", "dup"), ("a", "dup"), ("n", "own")]));
        assert_base_unchanged(pair, "rollback");
    }
}
