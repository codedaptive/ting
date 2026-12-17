//! `ResolverPool::begin_batch`: queue a batch's chunks and return without waiting.

use crate::batch_in_flight::BatchInFlight;
use crate::pool_batch::PoolBatch;
use crate::pool_failed::PoolFailed;
use crate::resolver_pool::ResolverPool;
use ::shared_model::UnresolvedReference;

impl ResolverPool<'_> {
    /// Starts `chunks` (chunk i has index i) under the next batch number: pushes them all onto the shared queue, from
    /// which every idle worker takes the front chunk on its own, and returns the batch for `finish_batch`, which
    /// receives the outputs. The workers resolve meanwhile, so the caller can write the previous batch, or read the
    /// next, while this one runs.
    ///
    /// It may be called while earlier begun batches are unfinished: their chunks are ahead of this batch's on the
    /// queue, and the workers go on to this batch's as soon as those are taken, whether or not the caller is in a
    /// `finish_batch`. Each begun batch is finished in begin order. A `forget_supertypes` reaches each worker after
    /// every chunk it takes that was queued before the forget, and before any chunk queued after it, so every chunk is
    /// resolved with exactly the forgets made before its batch was begun.
    ///
    /// Errors: `PoolFailed` once the pool has failed.
    pub fn begin_batch(
        &self,
        chunks: Vec<Vec<UnresolvedReference>>,
    ) -> Result<BatchInFlight, PoolFailed> {
        if self.failed.get() {
            return Err(PoolFailed {
                reason: "the pool failed on an earlier batch".into(),
            });
        }
        let id = self.next_batch.get();
        self.next_batch.set(id + 1);
        self.open.borrow_mut().push_back(PoolBatch {
            id,
            left: chunks.len(),
            outs: Vec::with_capacity(chunks.len()),
            ticks: Vec::new(),
        });
        self.queue.push(id, chunks);
        Ok(BatchInFlight { id })
    }
}
