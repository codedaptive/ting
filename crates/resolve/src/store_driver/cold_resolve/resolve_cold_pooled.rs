use super::{
    absorb_batch::absorb_batch, join_workers::join_workers, run_round::run_round,
    worker_loop::worker_loop, ChunkRunner, ColdPool, ColdResolveFailed, ColdRun, ColdTally,
    PoolGuard,
};
pub(super) fn resolve_cold_pooled(
    run: &ColdRun<'_>,
    workers: usize,
    tally: &mut ColdTally,
    progress: &mut dyn FnMut(usize),
    resolve: &ChunkRunner<'_>,
) -> Result<(), ColdResolveFailed> {
    let pool = ColdPool::default();
    std::thread::scope(|scope| {
        let guard = PoolGuard::Driver(&pool);
        let mut handles = Vec::with_capacity(workers);
        for _ in 0..workers {
            handles.push(scope.spawn(|| worker_loop(run, &pool, resolve)));
        }
        let prerequisites = run
            .prereqs
            .chunks(run.batch_size)
            .map(|batch| (batch, true));
        let dependents = (!run.dependents.is_empty()).then_some((run.dependents.as_slice(), false));
        for (batch, update) in prerequisites.chain(dependents) {
            let Some(chunk) = run_round(&pool, batch, progress) else {
                break;
            };
            absorb_batch(run.ctx, batch, chunk, update, tally);
        }
        drop(guard);
        join_workers(handles)?;
        Ok(())
    })
}
