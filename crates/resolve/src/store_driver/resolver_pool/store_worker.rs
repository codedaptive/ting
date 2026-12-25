use std::path::Path;
use std::sync::mpsc::Sender;

use super::pool_message::FromWorker;
use super::pool_worker::serve;
use super::store_chunk_runner::StoreChunkRunner;
use super::worker_inbox::WorkerInbox;
use crate::driver::ReferenceResolver;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::{ContextReads, MemoBounds, StoreContext};
use ::store::StoreError;

pub(crate) fn store_worker<S, O>(
    worker: usize,
    open: &O,
    root: &Path,
    inbox: WorkerInbox,
    outbox: Sender<FromWorker>,
) where
    O: Fn() -> Result<S, StoreError>,
    S: ContextReads,
{
    let store = match open() {
        Ok(store) => store,
        Err(err) => {
            let _ = outbox.send(FromWorker::OpenFailed {
                worker,
                reason: err.to_string(),
            });
            return;
        }
    };
    let _tests = match ::store::FileReads::test_scope(&store) {
        Ok(tests) => tests,
        Err(err) => {
            let _ = outbox.send(FromWorker::OpenFailed {
                worker,
                reason: err.to_string(),
            });
            return;
        }
    };
    let ctx = StoreContext::over_reads(&store, root, MemoBounds::default());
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
