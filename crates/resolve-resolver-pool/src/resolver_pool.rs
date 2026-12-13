//! `ResolverPool`: read-only resolver workers that resolve a batch's chunks side by side.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::thread::ScopedJoinHandle;

use resolve_chunk_queue::ChunkQueue;
use crate::pool_batch::PoolBatch;
use crate::from_worker::FromWorker;

/// Two to sixteen worker threads, each with its own store reader and resolver (`store_worker`), living inside the
/// caller's thread scope. `resolve_batch` (or `begin_batch`, then `finish_batch`) fans a batch's chunks out and
/// merges their outputs in chunk order, so the caller writes exactly what one resolver would have given; workers only
/// read. A batch may be begun while an earlier one is unfinished (the driver keeps at most two begun): its chunks go
/// on the shared queue behind the earlier batch's, and the workers take every one of them on their own, without
/// waiting for the caller. Each batch is finished in begin order with only its own outputs and ticks. Used from the
/// one thread that owns it. Dropping it closes the queue and joins every worker, so no worker outlives the pool.
pub struct ResolverPool<'scope> {
    /// The queue every worker takes its chunks and forgets from.
    pub(crate) queue: Arc<ChunkQueue>,
    /// The outbox every worker sends to. The pool holds no sender of it, so it reports disconnected once every
    /// worker has ended.
    pub(crate) outbox: Receiver<FromWorker>,
    /// The worker threads, joined on drop.
    pub(crate) handles: Vec<ScopedJoinHandle<'scope, ()>>,
    /// Set by the first failure; from then on the pool refuses every batch.
    pub(crate) failed: Cell<bool>,
    /// The number the next begun batch gets.
    pub(crate) next_batch: Cell<u64>,
    /// The begun batches not yet finished, in begin order.
    pub(crate) open: RefCell<VecDeque<PoolBatch>>,
}
