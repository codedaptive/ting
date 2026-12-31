use super::owned_chunks::owned_chunks;
use super::parallel_chunks::ChunkOut;
use super::parallel_run::ParallelRun;
use super::resolver_pool::BatchInFlight;
use ::shared::UnresolvedReference;
use std::ops::ControlFlow;

impl ParallelRun<'_, '_> {
    pub(super) fn resolve_pooled(
        &mut self,
        batch: &[UnresolvedReference],
        begun: Option<BatchInFlight>,
    ) -> Option<ControlFlow<(), ChunkOut>> {
        let pool = self.pool.as_ref()?;
        let (base, end) = (self.out.stats.total, batch.len());
        let progress = &mut *self.progress;
        let mut tick = |done: usize| {
            if done < end {
                return progress(base + done);
            }
            ControlFlow::Continue(())
        };
        let result = match begun {
            Some(begun) => pool.finish_batch(begun, &mut tick),
            None if end >= self.fan_out_from => {
                pool.resolve_batch(owned_chunks(batch, self.options.chunk), &mut tick)
            }
            None => return None,
        };
        if !matches!(result, Ok(ControlFlow::Continue(_))) {
            self.pool = None;
        }
        result.ok()
    }
}
