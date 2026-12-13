//! `BatchInFlight`: a batch begun on the pool and not yet finished.

/// What `begin_batch` hands `finish_batch`: the number the pool gave the batch. The batch's chunks wait on the pool's
/// queue, and its outputs and the ticks kept for it live in the pool (`PoolBatch`), so the workers resolve it while
/// another batch finishes. Only the pool that began it may finish it.
pub struct BatchInFlight {
    pub(crate) id: u64,
}
