// codechi:test rit
//! Resolve/store integration tests for in-batch progress: both public store drivers report
//! cumulative attempts inside batches and after persistence. Real Store rows and StoreContext join resolve to
//! store; pending-row snapshots distinguish in-batch pulses from reports after the batch's writes. No clock.

use ::resolve::store_driver::{
    resolve_store_references_in_files_with_progress, resolve_store_references_with_progress,
};
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;
use ::shared::{EdgeKind, Language, UnresolvedReference};
use ::store::StoreBatch;
use std::ops::ControlFlow;

/// Calls only: no prerequisite phase, no declared target; all 250 rows must be tried and then parked.
fn project() -> TempStore {
    let t = TempStore::new("in-batch-progress");
    let references: Vec<_> = (1..=250)
        .map(|line| UnresolvedReference {
            from_node_id: "caller".into(),
            reference_name: format!("missing_{line}"),
            reference_kind: EdgeKind::Calls.into(),
            line,
            column: 0,
            file_path: Some("a.ts".into()),
            language: Some(Language::Typescript),
            candidates: None,
            row_id: None,
            ..Default::default()
        })
        .collect();
    t.store
        .write_batch(&StoreBatch {
            references: &references,
            ..StoreBatch::default()
        })
        .expect("write 250 pending calls");
    assert_eq!(
        t.store.counts().expect("initial counts").pending_references,
        250
    );
    t
}

#[test]
fn rit_resolve_store_driver_and_store_report_cumulative_in_batch_progress() {
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    let mut reports = Vec::new();
    let mut pending = Vec::new();
    let out = resolve_store_references_with_progress(&t.store, &ctx, None, 120, &mut |n| {
        reports.push(n);
        pending.push(
            t.store
                .counts()
                .expect("counts at callback")
                .pending_references,
        );
        ControlFlow::Continue(())
    })
    .expect("resolve all pending calls");

    assert_eq!(reports, [100, 120, 220, 240, 250]);
    assert_eq!(pending, [250, 130, 130, 10, 0]);
    assert_eq!(
        (out.stats.total, out.stats.unresolved, out.parked),
        (250, 250, 250)
    );
    assert_eq!(
        (out.edges, out.deleted, out.counts.pending_references),
        (0, 0, 0)
    );
}

#[test]
fn rit_resolve_in_files_driver_and_store_report_cumulative_in_batch_progress() {
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    let mut reports = Vec::new();
    let mut pending = Vec::new();
    let out = resolve_store_references_in_files_with_progress(
        &t.store,
        &ctx,
        None,
        &["a.ts".into()],
        120,
        &mut |n| {
            reports.push(n);
            pending.push(
                t.store
                    .counts()
                    .expect("counts at callback")
                    .pending_references,
            );
            ControlFlow::Continue(())
        },
    )
    .expect("resolve selected file's pending calls");

    assert_eq!(reports, [100, 120, 220, 240, 250]);
    assert_eq!(pending, [250, 130, 130, 10, 0]);
    assert_eq!(
        (out.stats.total, out.stats.unresolved, out.parked),
        (250, 250, 250)
    );
    assert_eq!(
        (out.edges, out.deleted, out.counts.pending_references),
        (0, 0, 0)
    );
}

#[test]
fn zit_plain_driver_stop_inside_a_batch_keeps_only_whole_batches() {
    for (label, batch, threshold, expected_reports, total, parked, pending, stopped) in [
        ("between batches", 120, Some(120), vec![100, 120], 120, 120, 130, true),
        ("inside first", 250, Some(100), vec![100], 0, 0, 250, true),
        ("inside second", 120, Some(220), vec![100, 120, 220], 120, 120, 130, true),
        ("continue", 250, None, vec![100, 200, 250], 250, 250, 0, false),
    ] {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let mut reports = Vec::new();
        let out = resolve_store_references_with_progress(&t.store, &ctx, None, batch, &mut |n| {
            reports.push(n);
            if threshold.is_some_and(|k| n >= k) { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
        }).unwrap();
        assert_eq!(reports, expected_reports, "{label}");
        assert_eq!(out.stats.total, total, "{label}");
        assert_eq!(out.parked, parked, "{label}");
        assert_eq!(out.stopped, stopped, "{label}");
        assert_eq!(out.counts.pending_references, pending, "{label}");
        assert_eq!(t.store.counts().unwrap().pending_references, pending, "{label}");
    }
}

#[test]
fn zit_in_files_driver_stop_inside_a_batch_keeps_only_whole_batches() {
    for (label, batch, threshold, expected_reports, total, parked, pending, stopped) in [
        ("between batches", 120, Some(120), vec![100, 120], 120, 120, 130, true),
        ("inside first", 250, Some(100), vec![100], 0, 0, 250, true),
        ("inside second", 120, Some(220), vec![100, 120, 220], 120, 120, 130, true),
        ("continue", 250, None, vec![100, 200, 250], 250, 250, 0, false),
    ] {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let mut reports = Vec::new();
        let out = resolve_store_references_in_files_with_progress(
            &t.store, &ctx, None, &["a.ts".into()], batch, &mut |n| {
                reports.push(n);
                if threshold.is_some_and(|k| n >= k) { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
            },
        ).unwrap();
        assert_eq!(reports, expected_reports, "{label}");
        assert_eq!(out.stats.total, total, "{label}");
        assert_eq!(out.parked, parked, "{label}");
        assert_eq!(out.stopped, stopped, "{label}");
        assert_eq!(out.counts.pending_references, pending, "{label}");
        assert_eq!(t.store.counts().unwrap().pending_references, pending, "{label}");
    }
}
