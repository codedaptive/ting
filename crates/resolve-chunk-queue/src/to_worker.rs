//! `ToWorker`: what the pool sends a worker.

use shared_model::UnresolvedReference;

/// What a worker takes from the pool's queue (`WorkerInbox::recv`): a `ForgetSupertypes` reaches the worker after
/// every chunk it takes that was queued before it, and before any chunk queued after it, whichever batch that chunk
/// belongs to.
#[derive(Debug)]
pub enum ToWorker {
    /// Resolve `refs`, chunk `index` of the begun batch numbered `batch`; the worker's answers repeat `batch`.
    Chunk {
        batch: u64,
        index: usize,
        refs: Vec<UnresolvedReference>,
    },
    /// Drop the remembered supertype answers of these node ids (`StoreContext::forget_supertypes`).
    ForgetSupertypes(Vec<String>),
}
