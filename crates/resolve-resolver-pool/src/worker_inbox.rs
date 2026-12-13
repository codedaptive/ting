//! `WorkerInbox`: one worker's end of the chunk queue.

use std::sync::Arc;

use resolve_chunk_queue::ChunkQueue;

/// What a worker body receives from the pool: the shared queue and the worker's number, which picks its forgets.
pub struct WorkerInbox {
    pub(crate) queue: Arc<ChunkQueue>,
    pub(crate) worker: usize,
}
