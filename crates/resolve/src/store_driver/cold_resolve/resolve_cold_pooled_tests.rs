use super::{
    cold_run_tests::{context, reference, run},
    resolve_cold_pooled::resolve_cold_pooled,
    ColdTally,
};
use ::shared::EdgeKind;
#[test]
fn panic_during_prerequisites_fails_without_issuing_more_rounds() {
    let ctx = context(&[]);
    let mut run = run(&ctx);
    run.prereqs = vec![
        reference(1, "Base", EdgeKind::Extends),
        reference(2, "Base", EdgeKind::Extends),
    ];
    run.dependents.push(reference(3, "helper", EdgeKind::Calls));
    let calls = std::sync::atomic::AtomicUsize::new(0);
    let failure = resolve_cold_pooled(
        &run,
        4,
        &mut ColdTally::default(),
        &mut |_| {},
        &|_, _, _| {
            calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            panic!("chunk panic")
        },
    )
    .unwrap_err();
    assert_eq!(failure.reason, "chunk panic");
    assert_eq!(calls.into_inner(), 1);
}

#[test]
fn zut_progress_reports_each_finished_chunk_across_rounds() {
    let cases = [(1, 2, 0, 1), (250, 3, 0, 3), (1050, 4, 2, 13)];
    for (total, workers, prerequisites, reports) in cases {
        let ctx = context(&[]);
        let mut run = run(&ctx);
        run.prereqs = (1..=prerequisites)
            .map(|id| reference(id, "Base", EdgeKind::Extends))
            .collect();
        run.dependents = (prerequisites + 1..=i64::try_from(total).unwrap())
            .map(|id| reference(id, "helper", EdgeKind::Calls))
            .collect();
        let mut progress = Vec::new();
        resolve_cold_pooled(
            &run,
            workers,
            &mut ColdTally::default(),
            &mut |n| progress.push(n),
            &crate::store_driver::parallel_chunks::resolve_chunk,
        )
        .unwrap();
        assert_eq!(progress.len(), reports, "refs={total}, workers={workers}");
        let mut previous = 0;
        for &n in &progress {
            assert!(previous < n && n - previous <= 100, "{progress:?}");
            previous = n;
        }
        assert_eq!(previous, total, "refs={total}, workers={workers}");
    }
}
