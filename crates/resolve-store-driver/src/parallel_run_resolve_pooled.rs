//! `ParallelRun::resolve_pooled`: one batch resolved on the pool, if the pool takes it.

use crate::owned_chunks::owned_chunks;
use resolve_store_results::ChunkOut;
use crate::parallel_run::ParallelRun;
use resolve_resolver_pool::BatchInFlight;
use ::shared_model::UnresolvedReference;

impl ParallelRun<'_, '_> {
    /// `batch` resolved on the pool: `begun`, its batch already begun there, finished; else, for a batch of at least
    /// `fan_out_from` references (resolver-pool.ts:322-324 `worthParallel`), its `owned_chunks` resolved. `None`
    /// when there is no pool, the batch is too small, or the pool fails on it: the pool is then dropped for good and
    /// the caller resolves the batch itself (index.ts:2883-2909).
    ///
    /// While the workers resolve, `progress` gets the run's count before the batch plus the batch's references
    /// resolved so far, only while that is below the batch's end, so the reports rise strictly and the batch's end
    /// is reported once, after its writes.
    pub(crate) fn resolve_pooled(
        &mut self,
        batch: &[UnresolvedReference],
        begun: Option<BatchInFlight>,
    ) -> Option<ChunkOut> {
        let pool = self.pool.as_ref()?;
        let (base, end) = (self.out.stats.total, batch.len());
        let progress = &mut *self.progress;
        let mut tick = |done: usize| {
            if done < end {
                progress(base + done);
            }
        };
        let result = match begun {
            Some(begun) => pool.finish_batch(begun, &mut tick),
            None if end >= self.fan_out_from => {
                pool.resolve_batch(owned_chunks(batch, self.options.chunk), &mut tick)
            }
            None => return None,
        };
        match result {
            Ok(resolved) => Some(resolved),
            Err(_) => {
                self.pool = None;
                None
            }
        }
    }
}
