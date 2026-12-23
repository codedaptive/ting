// codechi:test rit
//! The writer folds the WAL at the pool-idle boundary, but not with a kept ahead run.

use super::*;

#[test]
fn zit_fold_wal_after_sequential_and_pooled_batches() {
    let mut failures = Vec::new();
    for (label, count, workers, batch) in [
        ("sequential", 4, 0, 2),
        ("pooled", 1_000, 2, 1_000),
    ] {
        let result = std::panic::catch_unwind(|| {
            let t = calls(label, count);
            assert!(t.store.wal_size_bytes() > 0, "{label}: seed WAL");
            let (out, _) = parallel(&t, workers, 7, 0, batch);
            assert_eq!(out.counts.pending_references, 0, "{label}");
            assert!(out.edges > 0, "{label}: resolved edges");
            assert_eq!(t.store.wal_size_bytes(), 0, "{label}: folded WAL");
        });
        if result.is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn zit_fold_wal_skips_kept_ahead_run() {
    let t = calls("kept-ahead", 3_000);
    let mut reports = Vec::new();
    let mut sizes = Vec::new();
    let out = resolve_store_references_parallel(
        &t.store,
        &t.root(),
        ParallelResolve {
            workers: 2,
            chunk: 7,
            min_refs: 0,
        },
        1_000,
        &mut |n| {
            reports.push(n);
            if 1_000 < n && n < 2_000 {
                sizes.push((n, t.store.wal_size_bytes()));
            }
            ControlFlow::Continue(())
        },
    )
    .unwrap();
    assert!(!sizes.is_empty(), "no second-batch reports: {reports:?}");
    assert!(sizes.iter().all(|(_, size)| *size > 0), "{sizes:?}");
    assert_eq!(out.counts.pending_references, 0);
    assert_eq!(t.store.wal_size_bytes(), 0);
}
