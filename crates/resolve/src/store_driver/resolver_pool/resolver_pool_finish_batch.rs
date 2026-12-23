use std::collections::VecDeque;
use std::ops::ControlFlow;

use super::super::parallel_chunks::merge_chunks;
use super::batch_in_flight::BatchInFlight;
use super::pool_batch::PoolBatch;
use super::pool_message::FromWorker;
use super::{ChunkOut, PoolFailed, ResolverPool};

impl ResolverPool<'_> {
    pub(crate) fn finish_batch(
        &self,
        batch: BatchInFlight,
        tick: &mut dyn FnMut(usize) -> ControlFlow<()>,
    ) -> Result<ControlFlow<(), ChunkOut>, PoolFailed> {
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
            if tick(done).is_break() {
                return Ok(ControlFlow::Break(()));
            }
        }
        loop {
            if let Some(outs) = self.take_finished(batch.id) {
                return Ok(ControlFlow::Continue(merge_chunks(outs)));
            }
            let message = self
                .outbox
                .recv()
                .map_err(|_| self.fail("every worker has ended".into()))?;
            if self.take(message, batch.id, &mut done, tick)?.is_break() {
                return Ok(ControlFlow::Break(()));
            }
        }
    }

    fn take_finished(&self, id: u64) -> Option<Vec<(usize, ChunkOut)>> {
        let mut open = self.open.borrow_mut();
        let at = open.iter().position(|b| b.id == id && b.left == 0)?;
        open.remove(at).map(|b| b.outs)
    }

    fn take(
        &self,
        message: FromWorker,
        id: u64,
        done: &mut usize,
        tick: &mut dyn FnMut(usize) -> ControlFlow<()>,
    ) -> Result<ControlFlow<()>, PoolFailed> {
        match message {
            FromWorker::Tick {
                batch, resolved, ..
            } if batch == id => {
                *done += resolved;
                return Ok(tick(*done));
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
        Ok(ControlFlow::Continue(()))
    }
}

/// The begun batch numbered `id`, if it is not yet finished.
fn open_batch(open: &mut VecDeque<PoolBatch>, id: u64) -> Option<&mut PoolBatch> {
    open.iter_mut().find(|b| b.id == id)
}
