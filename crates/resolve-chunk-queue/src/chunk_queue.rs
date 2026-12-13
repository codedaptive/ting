//! `ChunkQueue`: the chunks of every begun batch, shared by the pool and its workers.

use std::sync::{Condvar, Mutex};

use crate::queue_state::QueueState;

/// The pool pushes each begun batch's chunks and each forget here; every worker takes from it on its own
/// (`WorkerInbox::recv`), so the workers drain every begun batch while the caller does something else. Shared as an
/// `Arc` between the pool and its workers.
pub struct ChunkQueue {
    pub state: Mutex<QueueState>,
    /// Woken on every push, forget and close, so a worker waiting for work looks again.
    pub wake: Condvar,
}
