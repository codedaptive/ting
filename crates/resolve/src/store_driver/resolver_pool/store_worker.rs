//! `store_worker`: the body of one pool worker thread over the index database.

use std::path::Path;
use std::sync::mpsc::Sender;

use super::pool_message::FromWorker;
use super::pool_worker::serve;
use super::store_chunk_runner::StoreChunkRunner;
use super::worker_inbox::WorkerInbox;
use crate::driver::ReferenceResolver;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::StoreContext;
use ::store::Store;

/// Opens its own reader on `db` and builds, on this thread, its own `StoreContext` over `root`, `JsImportResolver`
/// and `ReferenceResolver`, so none of their `Rc`/`RefCell` memos is shared with another thread; it only reads, and
/// the caller does every write (the fork's worker, resolver-worker.ts:1-15, 52-65). Then sends `Ready` and serves
/// `inbox` until the pool closes its queue. A reader that cannot open sends `OpenFailed` with the store error's text and
/// returns. Sends to a pool that has gone are ignored (`serve`).
pub(crate) fn store_worker(
    worker: usize,
    db: &Path,
    root: &Path,
    inbox: WorkerInbox,
    outbox: Sender<FromWorker>,
) {
    let store = match Store::open_reader(db) {
        Ok(store) => store,
        Err(err) => {
            let _ = outbox.send(FromWorker::OpenFailed {
                worker,
                reason: err.to_string(),
            });
            return;
        }
    };
    let _tests = match store.test_scope() {
        Ok(scope) => scope,
        Err(err) => {
            let _ = outbox.send(FromWorker::OpenFailed { worker, reason: err.to_string() });
            return;
        }
    };
    let ctx = StoreContext::new(&store, root);
    let imports = JsImportResolver::new();
    let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
    let _ = outbox.send(FromWorker::Ready { worker });
    serve(
        worker,
        &StoreChunkRunner {
            ctx: &ctx,
            resolver: &resolver,
        },
        inbox,
        &outbox,
    );
}
