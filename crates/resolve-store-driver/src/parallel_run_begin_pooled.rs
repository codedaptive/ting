//! `ParallelRun::begin_pooled`: one dependents batch begun on the pool, if the pool takes it.

use crate::owned_chunks::owned_chunks;
use crate::parallel_run::ParallelRun;
use resolve_resolver_pool::BatchInFlight;
use ::shared_model::UnresolvedReference;

impl ParallelRun<'_, '_> {
    /// `batch` begun on the pool, so the workers resolve it while this thread reads the batch after it: `begun`, its
    /// batch already begun there, as it is; else, for a batch of at least `fan_out_from` references
    /// (resolver-pool.ts:322-324 `worthParallel`), its `owned_chunks` begun. `None` when there is no pool, the batch
    /// is too small, or the pool fails to begin it: the pool is then dropped for good (index.ts:2883-2909), and
    /// `resolve_pooled` leaves the batch to the caller.
    pub(crate) fn begin_pooled(
        &mut self,
        batch: &[UnresolvedReference],
        begun: Option<BatchInFlight>,
    ) -> Option<BatchInFlight> {
        let pool = self.pool.as_ref()?;
        if begun.is_some() {
            return begun;
        }
        if batch.len() < self.fan_out_from {
            return None;
        }
        let started = pool.begin_batch(owned_chunks(batch, self.options.chunk));
        if started.is_err() {
            self.pool = None;
        }
        started.ok()
    }
}
