// codechi:test rit
mod integration {
    use super::super::chunk_queue::ChunkQueue;
    use super::super::pool_message::FromWorker;
    use super::super::pool_test_support::{chunks, db, inbox};
    use super::super::pool_worker::serve;
    use super::super::store_chunk_runner::StoreChunkRunner;
    use crate::driver::ReferenceResolver;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::store_context::StoreContext;
    use ::resolve_base::test_support::TempStore;
    use ::store::{Store, StoreError};
    use std::sync::{mpsc, Arc};

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_serve_reports_the_runner_error_with_worker_and_chunk() {
        let t = TempStore::new("pool-worker-error");
        let (db, root) = (db(&t), t.root());
        let queue = Arc::new(ChunkQueue::new(3));
        queue.push(8, chunks(&["alpha"]));
        let (outbox, receive) = mpsc::channel();
        let answers: Vec<FromWorker> = std::thread::scope(|scope| {
            let inbox = inbox(&queue, 2);
            let serving = scope.spawn(move || {
                let store = Store::open_reader(&db).unwrap();
                let ctx = StoreContext::new(&store, &root);
                let imports = JsImportResolver::new();
                let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
                let _: Vec<String> = ctx.keep(Err(StoreError::ReadOnly));
                serve(
                    2,
                    &StoreChunkRunner {
                        ctx: &ctx,
                        resolver: &resolver,
                    },
                    inbox,
                    &outbox,
                );
            });
            let answers = (0..2).map(|_| receive.recv().unwrap()).collect();
            queue.close();
            serving.join().unwrap();
            answers
        });
        assert!(matches!(
            answers[0],
            FromWorker::Tick {
                worker: 2,
                batch: 8,
                resolved: 1
            }
        ));
        assert!(matches!(
            &answers[1],
            FromWorker::Failed { worker: 2, batch: 8, index: 0, reason } if *reason == StoreError::ReadOnly.to_string()
        ));
        let extra = receive.try_recv();
        assert!(
            extra.is_err(),
            "serve sent more than two answers: {extra:?}"
        );
    }
}
