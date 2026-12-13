//! `FromWorker`: what a worker sends the pool.

use resolve_store_results::ChunkOut;

/// Every worker shares one outbox; each message but `Done` names its worker, and each answer to a chunk names the
/// batch the chunk came with, so the pool gives it to that batch even while a later batch is begun. The pool acts on
/// `Ready` and `OpenFailed` by their variant alone, and on `Tick` by its batch and count; their other fields are there
/// for whoever reads the message in a test or a `{:?}`, hence the `dead_code` allowances on them.
#[derive(Debug)]
pub enum FromWorker {
    /// The worker opened its reader and built its resolver.
    Ready {
        #[allow(dead_code)]
        worker: usize,
    },
    /// The worker could not open its reader; it has stopped.
    OpenFailed {
        #[allow(dead_code)]
        worker: usize,
        #[allow(dead_code)]
        reason: String,
    },
    /// `resolved` more references of the worker's current chunk, of batch `batch`, are done.
    Tick {
        #[allow(dead_code)]
        worker: usize,
        batch: u64,
        resolved: usize,
    },
    /// Chunk `index` of batch `batch` is resolved.
    Done {
        batch: u64,
        index: usize,
        out: ChunkOut,
    },
    /// Chunk `index` of batch `batch` met a store error.
    Failed {
        worker: usize,
        batch: u64,
        index: usize,
        reason: String,
    },
    /// The worker's thread is ending, normally or by a panic.
    Exited { worker: usize },
}
