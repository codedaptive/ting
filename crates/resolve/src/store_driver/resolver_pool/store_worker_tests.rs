// codechi:test rit
mod integration {
    use super::super::chunk_queue::ChunkQueue;
    use super::super::pool_message::FromWorker;
    use super::super::pool_test_support::{db, inbox, non_prerequisites, reader, write_file};
    use super::super::store_worker::store_worker;
    use super::super::ChunkOut;
    use crate::driver::ReferenceResolver;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::store_context::StoreContext;
    use ::resolve_base::test_support::TempStore;
    use ::shared::Language;
    use ::store::Store;
    use std::sync::{mpsc, Arc};

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn rit_a_missing_database_sends_open_failed_and_nothing_else() {
        let t = TempStore::new("worker-missing");
        let missing = t.root().join("missing.db");
        let expected = Store::open_reader(&missing).err().unwrap().to_string();
        let queue = Arc::new(ChunkQueue::new(4));
        let (outbox, receive) = mpsc::channel();
        store_worker(3, &reader(missing.clone()), &t.root(), inbox(&queue, 3), outbox, &Default::default());
        assert!(
            matches!(receive.recv(), Ok(FromWorker::OpenFailed { worker: 3, reason }) if reason == expected)
        );
        assert!(
            receive.recv().is_err(),
            "the worker sent nothing more and let its outbox go"
        );
    }

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn rit_a_real_store_sends_ready_then_serves_a_chunk() {
        let t = TempStore::new("worker-ready");
        write_file(
            &t,
            "B.rs",
            "fn alpha() {}\nfn caller() { alpha(); }\n",
            Language::Rust,
        );
        let refs = non_prerequisites(&t);
        assert!(!refs.is_empty());
        let root = t.root();
        let ctx = StoreContext::new(&t.store, &root);
        let imports = JsImportResolver::new();
        let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
        let result = resolver.resolve_all(&refs);
        let expected = ChunkOut {
            edges: resolver.create_edges(&result.resolved),
            type_member_edges: {
                let mut edges = resolver.unresolved_type_member_edges(&result.unresolved);
                edges.extend(resolver.type_qualified_call_edges(&result.resolved));
                edges
            },
            resolved: result.resolved,
            unresolved: result.unresolved,
            stats: result.stats,
        };
        let queue = Arc::new(ChunkQueue::new(2));
        queue.push(2, vec![refs.clone()]);
        let (outbox, receive) = mpsc::channel();
        let db = db(&t);
        std::thread::scope(|scope| {
            let worker_inbox = inbox(&queue, 1);
            scope.spawn(|| store_worker(1, &reader(db.clone()), &root, worker_inbox, outbox, &Default::default()));
            assert!(matches!(
                receive.recv(),
                Ok(FromWorker::Ready { worker: 1 })
            ));
            assert!(
                matches!(receive.recv(), Ok(FromWorker::Tick { worker: 1, batch: 2, resolved }) if resolved == refs.len())
            );
            assert!(
                matches!(receive.recv(), Ok(FromWorker::Done { batch: 2, index: 0, out }) if out == expected)
            );
            queue.close();
            assert!(receive.recv().is_err(), "the closed queue ended the worker");
        });
    }
}
