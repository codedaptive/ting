//! `ChunkQueue::push`.

use std::sync::PoisonError;

use crate::chunk_queue::ChunkQueue;
use crate::to_worker::ToWorker;
use shared_model::UnresolvedReference;

impl ChunkQueue {
    /// Appends `chunks` as batch `batch`'s: chunk i becomes `ToWorker::Chunk { batch, index: i, .. }` with the next
    /// sequence number, and wakes the waiting workers. Does nothing once the queue is closed.
    pub fn push(&self, batch: u64, chunks: Vec<Vec<UnresolvedReference>>) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.closed {
            return;
        }
        for (index, refs) in chunks.into_iter().enumerate() {
            let seq = state.next_seq;
            state.next_seq += 1;
            state
                .chunks
                .push_back((seq, ToWorker::Chunk { batch, index, refs }));
        }
        self.wake.notify_all();
    }
}
