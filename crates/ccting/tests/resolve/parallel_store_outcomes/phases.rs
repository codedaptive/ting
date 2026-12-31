// codechi:test rit
use super::*;

#[test]
fn rit_run_batch_reports_its_final_progress_after_store_rows_are_written() {
    let t = calls("batch-write-progress", 1_000);
    let revision = t.store.revision().unwrap();
    let mut observations = Vec::new();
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
            observations.push((
                n,
                t.store.counts().unwrap().pending_references,
                t.store.revision().unwrap(),
            ));
            ControlFlow::Continue(())
        },
    )
    .unwrap();
    assert_eq!((out.edges, out.deleted), (1_000, 1_000));
    assert!(
        observations.len() > 1,
        "must observe both in-batch and persisted reports"
    );
    for &(n, pending, at_revision) in &observations {
        if n < 1_000 {
            assert_eq!((pending, at_revision), (1_000, revision));
        } else {
            assert_eq!((n, pending, at_revision), (1_000, 0, revision + 1));
        }
    }
    assert_eq!(observations.last().unwrap().0, 1_000);
}

#[test]
fn rit_persist_sequential_makes_supertype_writes_visible_to_later_batches() {
    let t = inheritance("sequential-unit-outcome", 1, true);
    let (out, reports) = parallel(&t, 1, 1, 0, 1);
    assert_eq!((out.stats.total, out.deleted, out.parked), (3, 2, 1));
    assert_eq!(reports, [1, 2, 3]);
    assert_inherited(&t);
    assert_eq!(out.counts.pending_references, 0);
    // No assertion about clock-dependent adaptive starts or private returned IDs.
}

#[test]
fn rit_run_phase_walks_gapped_keyset_and_an_empty_rerun_writes_nothing() {
    let t = mixed("phase-keyset");
    let original = t.store.pending_references_after(0, 100, None).unwrap();
    t.store
        .delete_references_by_row_id(&[original[1].row_id.unwrap()], &::store::HideCauses::new())
        .unwrap();
    let left = t.store.pending_references_after(0, 100, None).unwrap();
    assert_eq!(left.len(), 3);
    assert!(left[1].row_id.unwrap() - left[0].row_id.unwrap() > 1);
    let (out, reports) = parallel(&t, 2, 1, 0, 1);
    assert_eq!(
        (
            out.stats.total,
            out.edges,
            out.deleted,
            out.parked,
            out.dropped_edges
        ),
        (3, 1, 2, 1, 1)
    );
    assert_eq!(reports, [1, 2, 3]);
    assert_eq!(out.counts.pending_references, 0);
    let before = snapshot(&t);
    let revision = t.store.revision().unwrap();
    let (empty, reports) = parallel(&t, 2, 1, 0, 1);
    assert_eq!(empty.stats.total, 0);
    assert_eq!((empty.edges, empty.deleted, empty.parked), (0, 0, 0));
    assert!(reports.is_empty());
    assert_eq!(snapshot(&t), before);
    assert_eq!(t.store.revision().unwrap(), revision);
}

#[test]
fn rit_read_ahead_sized_dependents_and_short_tail_persist_without_skips() {
    let t = calls("read-ahead-outcome", 2_505);
    let mut boundaries = Vec::new();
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
            if [1_000, 2_000, 2_505].contains(&n) {
                boundaries.push((n, t.store.counts().unwrap().pending_references));
            }
            ControlFlow::Continue(())
        },
    )
    .unwrap();
    assert_eq!(boundaries, [(1_000, 1_505), (2_000, 505), (2_505, 0)]);
    assert_eq!(
        (
            out.stats.total,
            out.edges,
            out.deleted,
            out.duplicate_edges,
            out.parked
        ),
        (2_505, 2_505, 2_505, 0, 0)
    );
    let edges = t.store.edges_out("caller", &[EdgeKind::Calls]).unwrap();
    assert_eq!(edges.len(), 2_505);
    let mut lines: Vec<_> = edges
        .iter()
        .map(|e| {
            assert_eq!(e.target, "util");
            e.line.unwrap()
        })
        .collect();
    lines.sort_unstable();
    assert_eq!(lines, (1..=2_505).collect::<Vec<_>>());
    // This observes complete ordered writes, not internal begin counts or whether a read was repeated.
}

#[test]
fn rit_public_pooled_progress_is_strict_bounded_and_finishes_at_total() {
    let t = calls("pooled-progress-outcome", 2_301);
    let (out, reports) = parallel(&t, 4, 7, 0, 1_000);
    assert_eq!(
        (out.stats.total, out.deleted, out.counts.pending_references),
        (2_301, 2_301, 0)
    );
    assert_progress(&reports, 2_301);
}

#[test]
fn zit_parallel_driver_stop_inside_a_batch_keeps_only_whole_batches() {
    for (label, count, batch, threshold, total, pending) in [
        ("stop-inside-first-pooled", 2_505, 1_000, 0, 0, 2_505),
        ("stop-inside-second-pooled", 2_505, 1_000, 1_000, 1_000, 1_505),
        ("stop-inside-sequential", 450, 200, 200, 200, 250),
    ] {
        let t = calls(label, count);
        let out = resolve_store_references_parallel(
            &t.store, &t.root(),
            ParallelResolve { workers: 2, chunk: 7, min_refs: 0 },
            batch, &mut |n| {
                if n > threshold { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
            },
        ).unwrap();
        assert!(out.stopped, "{label}");
        assert_eq!(out.stats.total, total, "{label}");
        assert_eq!(out.deleted, total, "{label}");
        assert_eq!(out.counts.pending_references, pending, "{label}");
        assert_eq!(t.store.counts().unwrap().pending_references, pending, "{label}");
        assert_eq!(t.store.edges_out("caller", &[EdgeKind::Calls]).unwrap().len(), total, "{label}");
    }
}

#[test]
fn zit_parallel_driver_stops_after_the_first_batch() {
    for (label, count, batch, pending) in [
        ("stop-first-batch", 250, 120, 130),
        ("stop-read-ahead", 2_505, 1_000, 1_505),
    ] {
        let t = calls(label, count);
        let out = resolve_store_references_parallel(
            &t.store, &t.root(),
            ParallelResolve { workers: 2, chunk: 7, min_refs: 0 },
            batch, &mut |n| {
                if n >= batch { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
            },
        ).unwrap();
        assert!(out.stopped, "{label}");
        assert_eq!(out.stats.total, batch, "{label}");
        assert_eq!(out.deleted, batch, "{label}");
        assert_eq!(out.counts.pending_references, pending, "{label}");
        assert_eq!(t.store.counts().unwrap().pending_references, pending, "{label}");
        assert_eq!(t.store.edges_out("caller", &[EdgeKind::Calls]).unwrap().len(), batch, "{label}");
    }
}
