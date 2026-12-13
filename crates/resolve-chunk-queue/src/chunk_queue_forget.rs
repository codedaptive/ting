//! `ChunkQueue::forget`.

use std::sync::PoisonError;

use crate::chunk_queue::ChunkQueue;

impl ChunkQueue {
    /// Queues a `ForgetSupertypes(ids)` for every worker under one sequence number, and wakes the waiting workers.
    /// Does nothing once the queue is closed.
    pub fn forget(&self, ids: &[String]) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.closed {
            return;
        }
        let seq = state.next_seq;
        state.next_seq += 1;
        for pending in &mut state.forgets {
            pending.push_back((seq, ids.to_vec()));
        }
        self.wake.notify_all();
    }
}
