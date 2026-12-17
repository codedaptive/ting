//! `ParallelRun::persist_sequential`: one batch resolved and written on this thread.

use std::time::Instant;

use crate::parallel_run::ParallelRun;
use crate::persist_batch::persist_batch;
use crate::should_engage_adaptively::should_engage_adaptively;
use crate::should_engage_adaptively::workers_worth_starting;
use ::shared_model::UnresolvedReference;
use graph_data::GraphError;

impl ParallelRun<'_, '_> {
    /// `persist_batch` on the writer's context, giving the node ids whose supertype answers its writes changed.
    ///
    /// Until a pool start has been tried (and with `options.workers` at least 2), each such batch's wall time and
    /// size project the time the references still pending would take here; when `should_engage_adaptively` says so,
    /// the pool starts once, with `options.workers` capped at what that time is worth and at least 2
    /// (index.ts:3001-3013). The fork caps only its automatic size by that worth (index.ts:3010 into
    /// resolver-pool.ts:188) and honours an explicit count mid-run (:172-177); `ParallelResolve` does not say whether
    /// `workers` was explicit, so here a mid-run start always caps by worth. This changes how long the run takes,
    /// never what it writes.
    ///
    /// Errors: `persist_batch`'s.
    pub(crate) fn persist_sequential(
        &mut self,
        batch: &[UnresolvedReference],
    ) -> Result<Vec<String>, GraphError> {
        let started = Instant::now();
        let ids = persist_batch(self.store, self.ctx, self.resolver, batch, &mut self.out, &mut *self.progress)?;
        if self.engage_tried || self.options.workers < 2 {
            return Ok(ids);
        }
        self.sequential_time += started.elapsed();
        self.sequential_refs += batch.len();
        let remaining = self.total.saturating_sub(self.out.stats.total);
        let projected_ms =
            self.sequential_time.as_micros() * remaining as u128 / self.sequential_refs as u128 / 1_000;
        if should_engage_adaptively(projected_ms, remaining) {
            self.engage_tried = true;
            self.pool = (self.start)(self.options.workers.min(workers_worth_starting(projected_ms).max(2)));
        }
        Ok(ids)
    }
}
