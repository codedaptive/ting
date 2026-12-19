// codechi:test rit
use super::parallel_chunks::ChunkOut;
use super::parallel_resolve::ParallelResolve;
use super::parallel_run::ParallelRun;
use super::resolver_pool::failing_pool_test_support::start_failing;
use super::resolver_pool::pool_test_support::{db, reference, sequential};
use super::resolver_pool::{BatchInFlight, ResolverPool};
use super::StoreResolution;
use crate::driver::ReferenceResolver;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;
use ::shared::UnresolvedReference;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;
use std::time::Duration;

/// `resolve_pooled(batch, begun)` on a run over the test's store `t`, holding `pool`, taking batches from
/// `fan_out_from` references, that has tried `before` references so far: its answer, whether the run still holds a
/// pool after, and the progress reports. The store, context and resolver only fill the run's fields;
/// `resolve_pooled` never reads them.
fn resolve_pooled<'scope>(
    t: &TempStore,
    pool: Option<ResolverPool<'scope>>,
    fan_out_from: usize,
    before: usize,
    batch: &[UnresolvedReference],
    begun: Option<BatchInFlight>,
) -> (Option<ChunkOut>, bool, Vec<usize>) {
    let ctx = StoreContext::new(&t.store, t.root());
    let resolver = ReferenceResolver::new(&ctx);
    let mut start = |_: usize| -> Option<ResolverPool<'scope>> { None };
    let mut reports = Vec::new();
    let mut progress = |n| {
        reports.push(n);
        std::ops::ControlFlow::Continue(())
    };
    let mut out = StoreResolution::default();
    out.stats.total = before;
    let mut run = ParallelRun {
        store: &t.store,
        ctx: &ctx,
        resolver: &resolver,
        options: ParallelResolve::default(),
        fan_out_from,
        total: before + batch.len(),
        start: &mut start,
        pool,
        engage_tried: true,
        sequential_time: Duration::ZERO,
        sequential_refs: 0,
        batches_since_idle: 0,
        out,
        progress: &mut progress,
    };
    let answer = run.resolve_pooled(batch, begun);
    let kept = run.pool.is_some();
    drop(run);
    (answer, kept, reports)
}

fn three() -> Vec<UnresolvedReference> {
    vec![reference("one"), reference("two"), reference("three")]
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_without_a_pool_the_run_resolves_the_batch_itself() {
        let t = TempStore::new("pooled-no-pool");
        let (answer, kept, reports) = resolve_pooled(&t, None, 1, 0, &three(), None);
        assert_eq!(answer, None);
        assert!(!kept);
        assert!(reports.is_empty());
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_a_batch_below_fan_out_from_is_left_to_the_run_and_the_pool_kept() {
        let t = TempStore::new("pooled-below-fan-out");
        std::thread::scope(|scope| {
            let pool = ResolverPool::start(scope, &db(&t), &t.root(), 2).unwrap();
            let (answer, kept, reports) = resolve_pooled(&t, Some(pool), 4, 0, &three(), None);
            assert_eq!(answer, None);
            assert!(kept);
            assert!(reports.is_empty());
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_a_pool_failure_gives_the_batch_back_and_drops_the_pool() {
        let t = TempStore::new("pooled-failure");
        std::thread::scope(|scope| {
            let seen = Arc::new(AtomicUsize::new(0));
            let pool = start_failing(scope, &db(&t), &t.root(), 2, 1, seen).unwrap();
            let (answer, kept, _) = resolve_pooled(&t, Some(pool), 1, 0, &three(), None);
            assert_eq!(answer, None);
            assert!(!kept);
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_progress_adds_the_runs_count_and_leaves_the_batch_end_unreported() {
        let t = TempStore::new("pooled-progress");
        // 130 references at one site make one chunk, which the real runner ticks after 64, 128 and 130 references done.
        let batch: Vec<_> = (0..130).map(|i| reference(&format!("r{i}"))).collect();
        std::thread::scope(|scope| {
            let pool = ResolverPool::start(scope, &db(&t), &t.root(), 2).unwrap();
            let (answer, kept, reports) = resolve_pooled(&t, Some(pool), 1, 10, &batch, None);
            assert_eq!(answer, Some(sequential(&t, &batch)));
            assert!(kept);
            assert_eq!(reports, [74, 138]);
        });
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_a_begun_batch_is_finished_whatever_its_size() {
        let t = TempStore::new("pooled-begun");
        std::thread::scope(|scope| {
            let pool = ResolverPool::start(scope, &db(&t), &t.root(), 2).unwrap();
            let begun_refs = vec![reference("begun-a"), reference("begun-b")];
            let begun = pool.begin_batch(vec![begun_refs.clone()]).unwrap();
            let (answer, kept, _) = resolve_pooled(&t, Some(pool), 100, 0, &three(), Some(begun));
            assert_eq!(answer, Some(sequential(&t, &begun_refs)));
            assert_ne!(answer, Some(sequential(&t, &three())));
            assert!(kept);
        });
    }
}
