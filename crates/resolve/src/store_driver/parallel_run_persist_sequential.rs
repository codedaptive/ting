use std::ops::ControlFlow;
use std::time::Instant;

use super::parallel_run::ParallelRun;
use super::persist_batch::persist_batch;
use super::should_engage_adaptively::should_engage_adaptively;
use super::workers_worth_starting::workers_worth_starting;
use ::shared::UnresolvedReference;
use ::store::StoreError;

impl ParallelRun<'_, '_> {
    pub(super) fn persist_sequential(
        &mut self,
        batch: &[UnresolvedReference],
    ) -> Result<ControlFlow<(), Vec<String>>, StoreError> {
        let started = Instant::now();
        let flow = persist_batch(
            self.store,
            self.ctx,
            self.resolver,
            batch,
            &mut self.out,
            &mut |n| (self.progress)(n),
        )?;
        if flow.is_break() || self.engage_tried || self.options.workers < 2 {
            return Ok(flow);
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
        Ok(flow)
    }
}
