//! `PoolBatch`: what the pool holds of one begun batch until it is finished.

use resolve_store_results::ChunkOut;

/// One begun batch, from `begin_batch` until its `finish_batch` takes its outputs: the outputs received so far, how
/// many chunks are still unanswered, and the ticks that arrived while another batch was being finished, kept for its
/// own `finish_batch` to report. Its chunks are on the pool's queue.
pub(crate) struct PoolBatch {
    /// The batch's number, carried by its chunks and every answer to them.
    pub(crate) id: u64,
    /// Outputs received, tagged with their chunk index, in arrival order.
    pub(crate) outs: Vec<(usize, ChunkOut)>,
    /// Chunks not yet answered, taken by a worker or not.
    pub(crate) left: usize,
    /// The `resolved` counts of this batch's ticks received before its `finish_batch` began, in arrival order.
    pub(crate) ticks: Vec<usize>,
}
