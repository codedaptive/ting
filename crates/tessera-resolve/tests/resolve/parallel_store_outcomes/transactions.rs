use super::*;

#[test]
fn rit_refused_parking_rolls_back_the_entire_public_driver_batch() {
    let t = mixed("driver-atomic-park-refused");
    let raw = Connection::open(t.store.path()).unwrap();
    raw.execute_batch("CREATE TRIGGER refuse_parking BEFORE UPDATE ON unresolved_refs WHEN NEW.status = 'failed' BEGIN SELECT RAISE(ABORT, 'park refused'); END;").unwrap();
    let before = snapshot(&t);
    let revision = t.store.revision().unwrap();
    let mut reports = Vec::new();
    let error = resolve_store_references_parallel(
        &t.store,
        &t.root(),
        ParallelResolve {
            workers: 2,
            chunk: 7,
            min_refs: 0,
        },
        100,
        &mut |n| reports.push(n),
    )
    .unwrap_err();
    assert!(error.to_string().contains("park refused"), "{error}");
    assert_eq!(
        snapshot(&t),
        before,
        "edges and resolved/failed rows all roll back"
    );
    assert_eq!(t.store.counts().unwrap().edges, 0);
    let pending = t.store.pending_references_after(0, 100, None).unwrap();
    assert_eq!(pending.len(), 4);
    assert_eq!(
        pending
            .iter()
            .map(|r| r.from_node_id.as_str())
            .collect::<Vec<_>>(),
        ["caller", "caller", "caller", "nobody"]
    );
    assert_eq!(t.store.revision().unwrap(), revision);
    assert!(
        reports.is_empty(),
        "a refused batch has no final success report"
    );
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_resolve_batch_moves_store_revision_exactly_once", || {
        let t = mixed("driver-one-revision");
        let before = t.store.revision().unwrap();
        let (out, reports) = parallel(&t, 2, 7, 0, 100);
        assert_mixed(&t, &out);
        assert_eq!(reports, [4]);
        assert_eq!(t.store.revision().unwrap(), before + 1);
    }),
    ("rit_resolve_batch_matches_legacy_three_write_rows_and_counts", || {
        let old = mixed("legacy-three-writes");
        let refs = old.store.pending_references_after(0, 100, None).unwrap();
        assert_eq!(refs.len(), 4);
        let ctx = StoreContext::new(&old.store, old.root());
        let resolver = ::resolve_driver::ReferenceResolver::new(&ctx);
        let resolved = resolver.resolve_all(&refs);
        assert_eq!(
            (
                resolved.stats.total,
                resolved.resolved.len(),
                resolved.unresolved.len()
            ),
            (4, 3, 1)
        );
        // Exercise the actual old store sequence; the independent literal outcome below prevents a vacuous comparison.
        let edges: Vec<_> = resolver
            .create_edges(&resolved.resolved)
            .into_iter()
            .filter(|e| e.source != "nobody")
            .collect();
        assert_eq!(edges.len(), 2);
        let revision = old.store.revision().unwrap();
        let written = old
            .store
            .write_batch(&StoreBatch {
                edges: &edges,
                ..StoreBatch::default()
            })
            .unwrap();
        let ids = [
            refs[0].row_id.unwrap(),
            refs[1].row_id.unwrap(),
            refs[3].row_id.unwrap(),
        ];
        let deleted = old.store.delete_references_by_row_id(&ids).unwrap();
        let parked = old.store.park_references(&refs[2..3]).unwrap();
        assert_eq!(
            (written.edges, written.duplicate_edges, deleted, parked),
            (1, 1, 3, 1)
        );
        assert_eq!(old.store.revision().unwrap(), revision + 3);

        let t = mixed("atomic-three-write-equivalence");
        let (actual, _) = parallel(&t, 2, 7, 0, 100);
        assert_mixed(&t, &actual);
        assert_eq!(snapshot(&t), snapshot(&old));
        assert_eq!(t.store.counts().unwrap(), old.store.counts().unwrap());
        let raw = Connection::open(t.store.path()).unwrap();
        let states: Vec<(String, String, Option<String>, i64)> = raw.prepare(
            "SELECT reference_name, status, name_tail, module_parked FROM unresolved_refs ORDER BY id"
        ).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap().collect::<Result<_, _>>().unwrap();
        assert_eq!(
            states,
            [("ghost".into(), "failed".into(), Some("ghost".into()), 0)]
        );
    }),
];
