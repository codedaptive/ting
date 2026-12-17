//! Resolve/store integration tests for in-batch progress: both public store drivers report
//! cumulative attempts inside batches and after persistence. Real Store rows and StoreContext join resolve to
//! store; pending-row snapshots distinguish in-batch pulses from reports after the batch's writes. No clock.

use ::resolve_store_driver::{resolve_store_references_in_files_with_progress, resolve_store_references_with_progress};
use ::resolve_base_store::StoreContext;
use crate::support::TempStore;
use ::shared_model::{EdgeKind, Language, UnresolvedReference};
use ::graph_data::StoreBatch;

/// Calls only: no prerequisite phase, no declared target; all 250 rows must be tried and then parked.
fn project() -> TempStore {
    let t = crate::support::temp_store("in-batch-progress");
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

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_resolve_store_driver_and_store_report_cumulative_in_batch_progress", || {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let mut reports = Vec::new();
        let mut pending = Vec::new();
        let out = resolve_store_references_with_progress(&resolve_store_parallel::store_writer(&t.store), &ctx, None, 120, &mut |n| {
            reports.push(n);
            pending.push(
                t.store
                    .counts()
                    .expect("counts at callback")
                    .pending_references,
            );
        })
        .expect("resolve all pending calls");

        assert_eq!(reports, [100, 120, 220, 240, 250]);
        // Pulses at 100 and 220 precede their batch's parking; 120, 240 and 250 follow it.
        assert_eq!(pending, [250, 130, 130, 10, 0]);
        assert_eq!(
            (out.stats.total, out.stats.unresolved, out.parked),
            (250, 250, 250)
        );
        assert_eq!(
            (out.edges, out.deleted, out.counts.pending_references),
            (0, 0, 0)
        );
    }),
    ("rit_resolve_in_files_driver_and_store_report_cumulative_in_batch_progress", || {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let mut reports = Vec::new();
        let mut pending = Vec::new();
        let out = resolve_store_references_in_files_with_progress(
            &resolve_store_parallel::store_writer(&t.store),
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
    }),
];
