//! `WorkerInbox::recv`.

use std::sync::mpsc::RecvError;
use std::sync::PoisonError;

use resolve_chunk_queue::ToWorker;
use resolve_chunk_queue::QueueState;
use crate::worker_inbox::WorkerInbox;

impl WorkerInbox {
    /// The next message for this worker, waiting until there is one; `Err` once the queue is closed, as
    /// `Receiver::recv` errs once its senders are gone. This worker's oldest pending forget comes first when it was
    /// pushed before the front waiting chunk, or when no chunk waits; else the front chunk is taken. So a worker gets
    /// a forget after every chunk it took that was pushed before it and before any chunk pushed after it: every chunk
    /// is resolved with exactly the forgets pushed before its batch was begun.
    pub fn recv(&self) -> Result<ToWorker, RecvError> {
        let mut state = self
            .queue
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        loop {
            if state.closed {
                return Err(RecvError);
            }
            if let Some(message) = next_for(&mut state, self.worker) {
                return Ok(message);
            }
            state = self
                .queue
                .wake
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// Takes `worker`'s next message out of `state`, if it has one.
fn next_for(state: &mut QueueState, worker: usize) -> Option<ToWorker> {
    let forget_first = match (state.forgets[worker].front(), state.chunks.front()) {
        (Some((forget, _)), Some((chunk, _))) => forget < chunk,
        (Some(_), None) => true,
        (None, _) => false,
    };
    if forget_first {
        return state.forgets[worker]
            .pop_front()
            .map(|(_, ids)| ToWorker::ForgetSupertypes(ids));
    }
    state.chunks.pop_front().map(|(_, chunk)| chunk)
}
