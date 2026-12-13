//! `ResolverPool::start_with`: start a pool around any worker body.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread::Scope;

use resolve_chunk_queue::ChunkQueue;
use crate::exit_guard::ExitGuard;
use crate::from_worker::FromWorker;
use crate::worker_inbox::WorkerInbox;
use crate::resolver_pool::ResolverPool;

/// The most workers a pool starts: the fork's cap on an explicit count (`Math.min(n, 16)`, resolver-pool.ts:172-177).
/// The pool honours the count it is asked for up to this; the automatic size (cores - 1, the memory cap and
/// MAX_RESOLVE_WORKERS 4, resolver-pool.ts:93, 184-188) is the caller's (sync's) to compute and pass in.
const MAX_EXPLICIT_WORKERS: usize = 16;

impl<'scope> ResolverPool<'scope> {
    /// `None` below 2 workers, where the run stays sequential. A known difference: the fork's explicit count gives no
    /// pool only at 0 or below (resolver-pool.ts:175) and a 1-worker pool for 1 (:176). Otherwise spawns
    /// `min(workers, 16)` threads in `scope`, each running `body(worker number, its inbox on the pool's queue, the
    /// shared outbox)` under an `ExitGuard`, and reads their answers until the first that is not `Ready`: `Ready` from
    /// every one gives the pool; the first other answer (`OpenFailed`, or `Exited` from a body that ended first) stops
    /// the wait and drops the pool, which closes the queue and joins every thread spawned, and gives `None`. The guard
    /// makes every thread answer, so the wait needs no timeout.
    pub fn start_with<'env, B>(
        scope: &'scope Scope<'scope, 'env>,
        workers: usize,
        body: B,
    ) -> Option<Self>
    where
        B: Fn(usize, WorkerInbox, Sender<FromWorker>) + Send + Sync + Clone + 'scope,
    {
        if workers < 2 {
            return None;
        }
        let count = workers.min(MAX_EXPLICIT_WORKERS);
        let (outbox_sender, outbox) = mpsc::channel();
        let mut pool = ResolverPool {
            queue: Arc::new(ChunkQueue::new(count)),
            outbox,
            handles: Vec::with_capacity(count),
            failed: Cell::new(false),
            next_batch: Cell::new(0),
            open: RefCell::new(VecDeque::new()),
        };
        for worker in 0..count {
            let inbox = WorkerInbox {
                queue: Arc::clone(&pool.queue),
                worker,
            };
            let outbox = outbox_sender.clone();
            let body = body.clone();
            pool.handles.push(scope.spawn(move || {
                let _exit = ExitGuard {
                    worker,
                    outbox: outbox.clone(),
                };
                body(worker, inbox, outbox);
            }));
        }
        drop(outbox_sender);
        (0..count)
            .all(|_| matches!(pool.outbox.recv(), Ok(FromWorker::Ready { .. })))
            .then_some(pool)
    }
}
