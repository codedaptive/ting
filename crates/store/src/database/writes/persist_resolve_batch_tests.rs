// codechi:test rit

mod integration {
    use ::shared::{Edge, EdgeKind, ReferenceKind, UnresolvedReference};
    use rusqlite::types::Value;

    use crate::database::test_store::{edge, reference, seeded};
    use crate::database::{Store, StoreBatch, StoreError};
    use crate::test_dir::TestDir;
    use crate::HideCauses;

    fn fixture(label: &str) -> (TestDir, Store, Vec<UnresolvedReference>) {
        let (dir, store) = seeded(label);
        let mut module = reference("a1", "lazy-import:./pages/Team", "a.ts");
        module.reference_kind = ReferenceKind::Edge(EdgeKind::References);
        let refs = [module, reference("a1", "util.greet", "a.ts"), reference("a1", "untouched", "a.ts")];
        store.write_batch(&StoreBatch { references: &refs, ..StoreBatch::default() }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(pending.len(), 4);
        (dir, store, pending)
    }

    fn edges() -> Vec<Edge> {
        vec![
            edge("b1", "a2", EdgeKind::Calls, None),
            edge("b1", "a2", EdgeKind::Calls, Some(9)),
            edge("b1", "a2", EdgeKind::Calls, Some(9)),
        ]
    }

    fn snapshot(store: &Store, table: &str) -> Vec<Vec<Value>> {
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        let mut query = raw.prepare(&format!("SELECT * FROM {table} ORDER BY id")).unwrap();
        let columns = query.column_count();
        query.query_map([], |row| (0..columns).map(|i| row.get(i)).collect())
            .unwrap().collect::<Result<Vec<_>, _>>().unwrap()
    }

    fn reference_states(store: &Store) -> Vec<(String, String, Option<String>, i64)> {
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        let mut query = raw.prepare("SELECT reference_name, status, name_tail, module_parked FROM unresolved_refs ORDER BY id").unwrap();
        query.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap().collect::<Result<Vec<_>, _>>().unwrap()
    }

    #[test]
    fn zit_resolve_batch_matches_three_existing_operations() {
        let (_dir_a, sequential, a) = fixture("resolve-sequential");
        let (_dir_b, combined, b) = fixture("resolve-combined");
        let id_a = a[0].row_id.unwrap();
        let id_b = b[0].row_id.unwrap();
        let mut failed_a = vec![a[1].clone(), a[2].clone()];
        failed_a.push(reference("a1", "untouched", "a.ts"));
        let mut failed_b = vec![b[1].clone(), b[2].clone()];
        failed_b.push(reference("a1", "untouched", "a.ts"));
        let batch_edges = edges();
        let written = sequential.write_batch(&StoreBatch { edges: &batch_edges, ..StoreBatch::default() }).unwrap();
        let deleted = sequential.delete_references_by_row_id(&[id_a, id_a, 999_999], &HideCauses::new()).unwrap();
        let parked = sequential.park_references(&failed_a, &HideCauses::new()).unwrap();
        let report = combined.persist_resolve_batch(&batch_edges, &[id_b, id_b, 999_999], &failed_b, &HideCauses::new()).unwrap();
        assert_eq!((written.edges, written.duplicate_edges, deleted, parked), (1, 2, 1, 2));
        assert_eq!((report.written.edges, report.written.duplicate_edges, report.deleted, report.parked), (1, 2, 1, 2));
        assert_eq!(report.written, written);
        assert_eq!(snapshot(&combined, "edges"), snapshot(&sequential, "edges"));
        assert_eq!(snapshot(&combined, "unresolved_refs"), snapshot(&sequential, "unresolved_refs"));
        assert_eq!(reference_states(&combined), vec![
            ("lazy-import:./pages/Team".into(), "failed".into(), Some("module:Team".into()), 1),
            ("util.greet".into(), "failed".into(), Some("greet".into()), 0),
            ("untouched".into(), "pending".into(), Some("".into()), 0),
        ]);
        assert_eq!(combined.counts().unwrap().edges, 5);
    }

    #[test]
    fn zit_resolve_batch_moves_revision_once_instead_of_three_times() {
        let (_dir_a, sequential, a) = fixture("resolve-revision-sequential");
        let (_dir_b, combined, b) = fixture("resolve-revision-combined");
        let before_a = sequential.revision().unwrap();
        let before_b = combined.revision().unwrap();
        sequential.write_batch(&StoreBatch { edges: &edges(), ..StoreBatch::default() }).unwrap();
        sequential.delete_references_by_row_id(&[a[0].row_id.unwrap()], &HideCauses::new()).unwrap();
        sequential.park_references(&a[1..3], &HideCauses::new()).unwrap();
        combined.persist_resolve_batch(&edges(), &[b[0].row_id.unwrap()], &b[1..3], &HideCauses::new()).unwrap();
        assert_eq!(sequential.revision().unwrap(), before_a + 3);
        assert_eq!(combined.revision().unwrap(), before_b + 1);
    }

    #[test]
    fn zit_resolve_batch_rolls_back_edges_deletions_and_revision_on_park_failure() {
        let (_dir, store, pending) = fixture("resolve-rollback");
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        raw.execute_batch("CREATE TRIGGER refuse_parking BEFORE UPDATE ON unresolved_refs WHEN NEW.status = 'failed' BEGIN SELECT RAISE(ABORT, 'park refused'); END;").unwrap();
        let before_revision = store.revision().unwrap();
        let before_edges = snapshot(&store, "edges");
        let before_refs = snapshot(&store, "unresolved_refs");
        assert!(store.persist_resolve_batch(&edges(), &[pending[0].row_id.unwrap()], &pending[1..2], &HideCauses::new()).is_err());
        assert_eq!(snapshot(&store, "edges"), before_edges);
        assert_eq!(snapshot(&store, "unresolved_refs"), before_refs);
        assert_eq!(store.pending_references_after(0, 10, None).unwrap().len(), 4);
        assert_eq!(store.revision().unwrap(), before_revision);
    }

    #[test]
    fn zit_resolve_batch_rejects_reader() {
        let (dir, store, pending) = fixture("resolve-reader");
        store.close().unwrap();
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        assert!(matches!(reader.persist_resolve_batch(&edges(), &[pending[0].row_id.unwrap()], &pending[1..2], &HideCauses::new()), Err(StoreError::ReadOnly)));
    }
}
