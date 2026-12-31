use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread::Scope;

use super::chunk_queue::ChunkQueue;
use super::exit_guard::ExitGuard;
use super::pool_message::FromWorker;
use super::worker_inbox::WorkerInbox;
use super::ResolverPool;

const MAX_EXPLICIT_WORKERS: usize = 16;

impl<'scope> ResolverPool<'scope> {
    pub(crate) fn start_with<'env, B>(
        scope: &'scope Scope<'scope, 'env>,
        workers: usize,
        body: B,
    ) -> Result<Self, String>
    where
        B: Fn(usize, WorkerInbox, Sender<FromWorker>) + Send + Sync + Clone + 'scope,
    {
        if workers < 2 {
            return Err("resolver pool requires at least 2 workers".into());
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
        for _ in 0..count {
            match pool.outbox.recv() {
                Ok(FromWorker::Ready { .. }) => {}
                Ok(FromWorker::OpenFailed { reason, .. }) => return Err(reason),
                Ok(FromWorker::Exited { worker }) => return Err(format!("worker {worker} exited before ready")),
                Err(_) => return Err("resolver pool startup channel closed".into()),
                Ok(_) => return Err("worker sent an invalid startup response".into()),
            }
        }
        Ok(pool)
    }
}
