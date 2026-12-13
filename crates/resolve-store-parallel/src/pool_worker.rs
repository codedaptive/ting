//! `serve`: a worker's message loop.

use std::sync::mpsc::Sender;

use crate::chunk_runner::ChunkRunner;
use resolve_resolver_pool::FromWorker;
use resolve_chunk_queue::ToWorker;
use resolve_resolver_pool::WorkerInbox;

/// Runs each message `inbox` hands this worker against `runner` until the pool closes its queue: a chunk sends a
/// `Tick` per `runner` tick, then `Done` with its output or `Failed` with the runner's error, each naming the chunk's
/// batch; `ForgetSupertypes` goes to the runner. A send fails only once the pool has gone, when nobody is left to
/// tell, so its error is ignored.
pub(crate) fn serve(
    worker: usize,
    runner: &dyn ChunkRunner,
    inbox: WorkerInbox,
    outbox: &Sender<FromWorker>,
) {
    while let Ok(message) = inbox.recv() {
        match message {
            ToWorker::ForgetSupertypes(ids) => runner.forget_supertypes(&ids),
            ToWorker::Chunk { batch, index, refs } => {
                let mut tick = |resolved| {
                    let _ = outbox.send(FromWorker::Tick {
                        worker,
                        batch,
                        resolved,
                    });
                };
                let reply = match runner.run(&refs, &mut tick) {
                    Ok(out) => FromWorker::Done { batch, index, out },
                    Err(reason) => FromWorker::Failed {
                        worker,
                        batch,
                        index,
                        reason,
                    },
                };
                let _ = outbox.send(reply);
            }
        }
    }
}
