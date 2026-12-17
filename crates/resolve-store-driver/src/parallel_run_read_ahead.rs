//! `ParallelRun::read_ahead`: the next dependents batch read, and begun on the pool, before this one is finished.

use crate::idle_every_batches::IDLE_EVERY_BATCHES;
use crate::owned_chunks::owned_chunks;
use crate::parallel_run::ParallelRun;
use resolve_resolver_pool::BatchInFlight;
use ::shared_model::UnresolvedReference;
use graph_data::GraphError;

impl ParallelRun<'_, '_> {
    /// The dependents phase's next batch, at most `limit` rows above row id `after`, and, when it is one `run_phase`
    /// delivers (its last row has a row id) and holds at least `fan_out_from` references, its `owned_chunks` begun
    /// on the pool behind the batch before, which is begun and not yet finished, so the workers take this one's
    /// chunks from the queue once they have taken the earlier one's last chunks and keep resolving while this thread
    /// writes the earlier batch (index.ts:2960-2990). Read now, it is the batch `run_phase` would read after the
    /// writes: those touch rows at or below `after` only. It is returned not begun when the batch before is the one in every
    /// `IDLE_EVERY_BATCHES` that must end with the pool idle (index.ts:2982). A pool that fails to begin it is
    /// dropped for good; the batch is then returned not begun.
    ///
    /// Errors: the store error of the read.
    pub(crate) fn read_ahead(
        &mut self,
        after: i64,
        limit: usize,
    ) -> Result<(Vec<UnresolvedReference>, Option<BatchInFlight>), GraphError> {
        let batch = self.store.graph.pending_references_after(after, limit, Some(false))?;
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
