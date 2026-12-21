use super::{ChunkRunner, ColdPool, ColdRun, PoolGuard};
use ::resolve_base::import_resolver::JsImportResolver;
use std::sync::{atomic::Ordering, PoisonError};
pub(super) fn worker_loop(run: &ColdRun<'_>, pool: &ColdPool<'_>, resolve: &ChunkRunner<'_>) {
    let _guard = PoolGuard::Worker(pool);
    let _tests = ::shared::DeclaredTests::enter(run.ctx.declared_test_paths().clone());
    let imports = JsImportResolver::new();
    let resolver = run.resolver(&imports);
    let mut seen = 0;
    loop {
        let state = pool
            .work
            .wait_while(pool.lock(), |s| s.round == seen && !s.done)
            .unwrap_or_else(PoisonError::into_inner);
        if state.done || state.failed {
            return;
        }
        seen = state.round;
        let work = state.work.clone();
        drop(state);
        let Some(work) = work else { continue };
        loop {
            let index = work.next.fetch_add(1, Ordering::Relaxed);
            let Some(range) = work.ranges.get(index) else {
                break;
            };
            let chunk = resolve(&resolver, &work.refs[range.clone()], &mut |size| {
                let mut state = pool.lock();
                state.ticks.push_back(size);
                pool.complete.notify_one();
            });
            let mut state = pool.lock();
            state.completed.push((index, chunk));
            pool.complete.notify_one();
        }
    }
}
