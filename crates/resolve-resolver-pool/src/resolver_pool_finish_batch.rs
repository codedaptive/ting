//! `ResolverPool::finish_batch`: receive a begun batch's outputs and merge them in chunk order.

use std::collections::VecDeque;

use resolve_merge_chunks::merge_chunks;
use crate::batch_in_flight::BatchInFlight;
use crate::pool_batch::PoolBatch;
use crate::from_worker::FromWorker;
use resolve_store_results::ChunkOut;
use crate::pool_failed::PoolFailed;
use crate::resolver_pool::ResolverPool;

impl ResolverPool<'_> {
    /// Receives until every chunk of `batch` is done and returns its outputs concatenated in chunk-index order, never
    /// arrival order (`merge_chunks`; the fork's in-order merge, resolver-pool.ts:331-367). The workers take the
    /// queued chunks on their own; this call only collects answers. Answers for a later begun batch are kept for its
    /// own call: its outputs, and its ticks, which that call reports first. `tick(done)` runs on this thread with the
    /// references of this batch resolved so far, in the order the workers reported them, ticks that arrived before
    /// this call included; never for an empty batch. Batches are finished in begin order.
    ///
    /// Errors: `PoolFailed` once the pool has failed, before or during this call: a worker's `Failed` (its store
    /// error) or its `Exited` (it ended or panicked) fails the pool for good, so this call, a later begun batch's and
    /// every later batch is `PoolFailed`, the queued chunks are dropped, and `forget_supertypes` does nothing
    /// (resolver-pool.ts:335; the fork drops a failed pool, resolution/index.ts:2881-2882). Outputs of chunks still
    /// being resolved are dropped unread.
    pub fn finish_batch(
        &self,
        batch: BatchInFlight,
        tick: &mut dyn FnMut(usize),
    ) -> Result<ChunkOut, PoolFailed> {
        if self.failed.get() {
            return Err(PoolFailed {
                reason: "the pool failed on an earlier batch".into(),
            });
        }
        let mut done = 0;
        let kept =
            open_batch(&mut self.open.borrow_mut(), batch.id).map(|b| std::mem::take(&mut b.ticks));
        for resolved in kept.unwrap_or_default() {
            done += resolved;
            tick(done);
        }
        loop {
            if let Some(outs) = self.take_finished(batch.id) {
                return Ok(merge_chunks(outs));
            }
            let message = self
                .outbox
                .recv()
                .map_err(|_| self.fail("every worker has ended".into()))?;
            self.take(message, batch.id, &mut done, tick)?;
        }
    }

    /// The outputs of batch `id`, removed from the pool, once every chunk of it is done.
    fn take_finished(&self, id: u64) -> Option<Vec<(usize, ChunkOut)>> {
        let mut open = self.open.borrow_mut();
        let at = open.iter().position(|b| b.id == id && b.left == 0)?;
        open.remove(at).map(|b| b.outs)
    }

    /// Applies one worker message while batch `id` is finished: a `Tick` of `id` adds to `done` and reports it, a
    /// later batch's is kept for that batch; a `Done` stores the output with its batch; a `Failed` or `Exited` fails
    /// the pool.
    fn take(
        &self,
        message: FromWorker,
        id: u64,
        done: &mut usize,
        tick: &mut dyn FnMut(usize),
    ) -> Result<(), PoolFailed> {
        match message {
            FromWorker::Tick {
                batch, resolved, ..
            } if batch == id => {
                *done += resolved;
                tick(*done);
            }
            FromWorker::Tick {
                batch, resolved, ..
            } => {
                if let Some(later) = open_batch(&mut self.open.borrow_mut(), batch) {
                    later.ticks.push(resolved);
                }
            }
            FromWorker::Done { batch, index, out } => {
                if let Some(answered) = open_batch(&mut self.open.borrow_mut(), batch) {
                    answered.outs.push((index, out));
                    answered.left -= 1;
                }
            }
            FromWorker::Failed {
                worker,
                batch,
                index,
                reason,
            } => {
                return Err(self.fail(format!(
                    "worker {worker} failed chunk {index} of batch {batch}: {reason}"
                )));
            }
            FromWorker::Exited { worker } => {
                return Err(self.fail(format!("worker {worker} ended with chunks out")));
            }
            FromWorker::Ready { .. } | FromWorker::OpenFailed { .. } => {}
        }
        Ok(())
    }
}

/// The begun batch numbered `id`, if it is not yet finished.
fn open_batch(open: &mut VecDeque<PoolBatch>, id: u64) -> Option<&mut PoolBatch> {
    open.iter_mut().find(|b| b.id == id)
}
