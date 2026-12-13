//! `ChunkQueue::close`.

use std::collections::VecDeque;
use std::sync::PoisonError;

use crate::chunk_queue::ChunkQueue;

impl ChunkQueue {
    /// Closes the queue for good: drops the waiting chunks and forgets, and wakes every worker, whose `recv` then
    /// returns an error. A worker resolving a chunk finishes it first.
    pub fn close(&self) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.closed = true;
        state.chunks.clear();
        state.forgets.iter_mut().for_each(VecDeque::clear);
        self.wake.notify_all();
    }
}
