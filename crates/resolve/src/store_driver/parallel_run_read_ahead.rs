use super::idle_every_batches::IDLE_EVERY_BATCHES;
use super::owned_chunks::owned_chunks;
use super::parallel_run::ParallelRun;
use super::resolver_pool::BatchInFlight;
use ::shared::UnresolvedReference;
use ::store::StoreError;

impl ParallelRun<'_, '_> {
    pub(super) fn read_ahead(
        &mut self,
        after: i64,
        limit: usize,
    ) -> Result<(Vec<UnresolvedReference>, Option<BatchInFlight>), StoreError> {
        let batch = self.pending_after(after, limit, Some(false))?;
        let delivered = batch.last().is_some_and(|r| r.row_id.is_some());
        let idle_due = self.batches_since_idle + 1 >= IDLE_EVERY_BATCHES;
        let begun = match &self.pool {
            Some(pool) if delivered && batch.len() >= self.fan_out_from && !idle_due => {
                pool.begin_batch(owned_chunks(&batch, self.options.chunk))
            }
            _ => return Ok((batch, None)),
        };
        if begun.is_err() {
            self.pool = None;
        }
        Ok((batch, begun.ok()))
    }
}
